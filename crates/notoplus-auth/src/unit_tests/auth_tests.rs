use crate::client_config::{GoogleOAuthClientConfig, load_client_config, save_client_config};
use crate::error::AuthError;
use crate::oauth::{
    GoogleOAuthEndpoints, GoogleUserInfo, StoredOAuthTokens, await_loopback_callback_async,
    build_google_auth_url, exchange_code_for_tokens_async, start_loopback_listener,
};
use crate::pkce::{compute_s256_challenge, generate_oauth_state, generate_pkce_pair};
use crate::session::AuthSessionManager;
use chrono::Utc;
use notoplus_domain::models::{LocaleMode, ThemeMode};
use notoplus_platform::{CredentialStore, PlatformResult};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;
use tempfile::tempdir;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};

#[derive(Default)]
struct MemoryCredentialStore {
    entries: Mutex<HashMap<String, String>>,
}

impl MemoryCredentialStore {
    fn key(service: &str, account: &str) -> String {
        format!("{service}:{account}")
    }
}

impl CredentialStore for MemoryCredentialStore {
    fn save_secret(&self, service: &str, account: &str, secret: &str) -> PlatformResult<()> {
        self.entries
            .lock()
            .insert(Self::key(service, account), secret.to_string());
        Ok(())
    }

    fn load_secret(&self, service: &str, account: &str) -> PlatformResult<Option<String>> {
        Ok(self
            .entries
            .lock()
            .get(&Self::key(service, account))
            .cloned())
    }

    fn delete_secret(&self, service: &str, account: &str) -> PlatformResult<()> {
        self.entries.lock().remove(&Self::key(service, account));
        Ok(())
    }
}

#[test]
fn pkce_pair_and_state_satisfy_rfc7636_s256() {
    let pair = generate_pkce_pair();
    assert!(pair.verifier.len() >= 43);
    assert!(!pair.challenge.contains('='));
    assert!(!pair.challenge.contains('+'));
    assert!(!pair.challenge.contains('/'));
    assert_eq!(pair.challenge, compute_s256_challenge(&pair.verifier));

    let state = generate_oauth_state();
    assert!(state.len() >= 32);

    let url = build_google_auth_url(
        "test-client-id.apps.googleusercontent.com",
        "http://127.0.0.1:4567/oauth2callback",
        &state,
        &pair.challenge,
        &GoogleOAuthEndpoints::default(),
    )
    .ok();
    let rendered = url.unwrap_or_default();
    assert!(rendered.contains("code_challenge_method=S256"));
    assert!(rendered.contains("drive.file"));
    assert!(rendered.contains("auth%2Ftasks"));
}

#[test]
fn loopback_callback_rejects_mismatched_state_and_accepts_valid_code() {
    let Ok(rt) = tokio::runtime::Runtime::new() else {
        return;
    };
    rt.block_on(async {
        let Ok((listener, port)) = start_loopback_listener().await else {
            return;
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_clone = Arc::clone(&cancel);

        let sender = tokio::spawn(async move {
            if let Ok(mut stream) = TcpStream::connect(format!("127.0.0.1:{port}")).await {
                let req = b"GET /oauth2callback?code=abc&state=wrong-state HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n";
                let _ = stream.write_all(req).await;
            }
        });

        let res = await_loopback_callback_async(
            listener,
            "expected-state",
            Duration::from_secs(3),
            &cancel_clone,
            LocaleMode::Vi,
        )
        .await;
        let _ = sender.await;
        assert!(matches!(res, Err(AuthError::InvalidState)));

        let Ok((listener2, port2)) = start_loopback_listener().await else {
            return;
        };
        let sender2 = tokio::spawn(async move {
            if let Ok(mut stream) = TcpStream::connect(format!("127.0.0.1:{port2}")).await {
                let req = b"GET /oauth2callback?code=auth-code-99&state=good-state HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n";
                let _ = stream.write_all(req).await;
            }
        });
        let ok_res = await_loopback_callback_async(
            listener2,
            "good-state",
            Duration::from_secs(3),
            &cancel,
            LocaleMode::En,
        )
        .await;
        let _ = sender2.await;
        assert_eq!(ok_res.ok().as_deref(), Some("auth-code-99"));
    });
}

async fn spawn_mock_oauth_server() -> Option<(String, tokio::task::JoinHandle<()>)> {
    let listener = TcpListener::bind("127.0.0.1:0").await.ok()?;
    let addr = listener.local_addr().ok()?;
    let base = format!("http://{addr}");
    let handle = tokio::spawn(async move {
        for _ in 0..3 {
            let Ok((mut stream, _)) = listener.accept().await else {
                break;
            };
            let mut buf = [0_u8; 4096];
            let n = stream.read(&mut buf).await.unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            let first_line = req.lines().next().unwrap_or("");
            let json = if first_line.starts_with("POST /token") {
                if req.contains("grant_type=refresh_token") {
                    r#"{"access_token":"fresh-tok-2","expires_in":3600}"#
                } else {
                    r#"{"access_token":"init-tok-1","refresh_token":"ref-secret-xyz","expires_in":120}"#
                }
            } else {
                r#"{"sub":"sub-42","email":"user@example.com","name":"Noto User"}"#
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                json.len(),
                json
            );
            let _ = stream.write_all(resp.as_bytes()).await;
        }
    });
    Some((base, handle))
}

#[test]
fn mock_oauth_exchange_refresh_and_offline_session_keep_tokens_out_of_json() {
    let Ok(tmp) = tempdir() else {
        return;
    };
    let data_dir = tmp.path().join("NotoPlus");
    let widget_root = tmp.path().join("Widget");
    let store = Arc::new(MemoryCredentialStore::default());
    let cred_dyn: Arc<dyn CredentialStore> = Arc::clone(&store) as Arc<dyn CredentialStore>;
    let manager = AuthSessionManager::with_paths(data_dir.clone(), Some(widget_root), cred_dyn);

    let cfg_res = save_client_config(
        &data_dir,
        manager.credential_store(),
        "cid-1",
        Some("sec-1"),
    );
    assert!(cfg_res.is_ok());
    let loaded_cfg = load_client_config(&data_dir, manager.credential_store())
        .ok()
        .flatten();
    assert_eq!(
        loaded_cfg.as_ref().map(|c| c.client_id.as_str()),
        Some("cid-1")
    );
    let client_json =
        std::fs::read_to_string(data_dir.join("oauth_client.json")).unwrap_or_default();
    assert!(!client_json.contains("sec-1"));

    let Ok(rt) = tokio::runtime::Runtime::new() else {
        return;
    };
    rt.block_on(async {
        let Some((base, server)) = spawn_mock_oauth_server().await else {
            return;
        };

        let endpoints = GoogleOAuthEndpoints {
            auth_url: format!("{base}/auth"),
            token_url: format!("{base}/token"),
            userinfo_url: format!("{base}/userinfo"),
        };
        let cfg = GoogleOAuthClientConfig {
            client_id: "cid-1".to_string(),
            client_secret: Some("sec-1".to_string()),
        };
        let http = reqwest::Client::new();
        let exchanged = exchange_code_for_tokens_async(
            &http,
            &cfg,
            "code-abc",
            "verifier-123",
            "http://127.0.0.1:9999/oauth2callback",
            &endpoints,
        )
        .await;
        assert!(exchanged.is_ok());
        let Ok((mut tokens, userinfo)) = exchanged else {
            return;
        };
        // Force expiry within skew window so ensure_fresh refreshes automatically.
        tokens.expires_at_ms = Utc::now().timestamp_millis() + 1_000;

        let vault = tmp.path().join("MySandboxVault");
        let acct = manager
            .complete_login(
                &userinfo,
                &tokens,
                Some(&vault),
                ThemeMode::Dark,
                LocaleMode::Vi,
            )
            .ok();
        assert!(acct.is_some());

        // Offline reload works cleanly with zero HTTP calls.
        let offline = manager.load_offline_active_session().ok().flatten();
        assert_eq!(
            offline.as_ref().map(|a| a.email.as_str()),
            Some("user@example.com")
        );

        let accounts_json =
            std::fs::read_to_string(data_dir.join("accounts.json")).unwrap_or_default();
        assert!(!accounts_json.contains("init-tok-1"));
        assert!(!accounts_json.contains("ref-secret-xyz"));
        assert!(!accounts_json.contains("fresh-tok-2"));

        let fresh = manager
            .ensure_fresh_access_token_async(&http, &cfg, &endpoints)
            .await
            .ok();
        assert_eq!(fresh.as_deref(), Some("fresh-tok-2"));

        // Sign out clears keyring secrets while keeping local Vault intact.
        assert!(manager.sign_out_active().is_ok());
        assert!(
            manager
                .load_offline_active_session()
                .ok()
                .flatten()
                .is_none()
        );
        assert!(vault.is_dir());

        server.abort();
    });
}

#[test]
fn debug_formatting_redacts_oauth_tokens_and_client_secret() {
    let tokens = StoredOAuthTokens {
        access_token: "super-secret-access".to_string(),
        refresh_token: Some("super-secret-refresh".to_string()),
        expires_at_ms: 999,
    };
    let dbg_tokens = format!("{tokens:?}");
    assert!(!dbg_tokens.contains("super-secret"));

    let cfg = GoogleOAuthClientConfig {
        client_id: "cid".to_string(),
        client_secret: Some("top-secret-client".to_string()),
    };
    let dbg_cfg = format!("{cfg:?}");
    assert!(!dbg_cfg.contains("top-secret"));

    let u = GoogleUserInfo {
        sub: "1".to_string(),
        email: "a@b.c".to_string(),
        name: "A".to_string(),
        picture_url: None,
    };
    assert_eq!(u.email, "a@b.c");
}

#[test]
fn loopback_ignores_empty_preconnect_and_favicon_before_real_callback() {
    let Ok(rt) = tokio::runtime::Runtime::new() else {
        return;
    };
    rt.block_on(async {
        let Ok((listener, port)) = start_loopback_listener().await else {
            return;
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let sender = tokio::spawn(async move {
            // 1. Empty pre-connect socket closed immediately (0 bytes).
            if let Ok(s0) = TcpStream::connect(format!("127.0.0.1:{port}")).await {
                drop(s0);
            }
            tokio::time::sleep(Duration::from_millis(30)).await;
            // 2. Browser favicon probe.
            if let Ok(mut s1) = TcpStream::connect(format!("127.0.0.1:{port}")).await {
                let _ = s1
                    .write_all(b"GET /favicon.ico HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n")
                    .await;
            }
            tokio::time::sleep(Duration::from_millis(30)).await;
            // 3. Real OAuth callback.
            if let Ok(mut s2) = TcpStream::connect(format!("127.0.0.1:{port}")).await {
                let _ = s2
                    .write_all(
                        b"GET /oauth2callback?code=real-code-77&state=state-ok HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
                    )
                    .await;
            }
        });

        let res = await_loopback_callback_async(
            listener,
            "state-ok",
            Duration::from_secs(3),
            &cancel,
            LocaleMode::Vi,
        )
        .await;
        let _ = sender.await;
        assert_eq!(res.ok().as_deref(), Some("real-code-77"));
    });
}

#[test]
fn relogin_preserves_existing_refresh_token_and_vault_dir() {
    let Ok(tmp) = tempdir() else {
        return;
    };
    let data_dir = tmp.path().join("NotoPlus");
    let custom_vault = tmp.path().join("CustomUserVault");
    let store = Arc::new(MemoryCredentialStore::default());
    let cred_dyn: Arc<dyn CredentialStore> = Arc::clone(&store) as Arc<dyn CredentialStore>;
    let manager =
        AuthSessionManager::with_paths(data_dir, Some(tmp.path().join("WidgetData")), cred_dyn);

    let user = GoogleUserInfo {
        sub: "sub-preserve".to_string(),
        email: "keep@example.com".to_string(),
        name: "Keep User".to_string(),
        picture_url: None,
    };
    let first_tokens = StoredOAuthTokens {
        access_token: "acc-1".to_string(),
        refresh_token: Some("refresh-keep-me".to_string()),
        expires_at_ms: 100,
    };
    let first = manager.complete_login(
        &user,
        &first_tokens,
        Some(&custom_vault),
        ThemeMode::Dark,
        LocaleMode::Vi,
    );
    assert!(first.is_ok());

    // Re-login returns no refresh_token and passes preferred_vault_dir = None.
    let second_tokens = StoredOAuthTokens {
        access_token: "acc-2".to_string(),
        refresh_token: None,
        expires_at_ms: 200,
    };
    let second = manager
        .complete_login(&user, &second_tokens, None, ThemeMode::Dark, LocaleMode::Vi)
        .ok();
    assert_eq!(
        second.as_ref().map(|a| a.vault_dir.as_str()),
        Some(custom_vault.to_string_lossy().as_ref())
    );
    let stored_raw = store
        .load_secret("notoplus-google", "sub-preserve")
        .ok()
        .flatten()
        .unwrap_or_default();
    assert!(stored_raw.contains("refresh-keep-me"));
}

#[test]
fn load_client_config_uses_embedded_backend_fallback_unless_profile_overrides() {
    let Ok(tmp) = tempfile::tempdir() else {
        return;
    };
    let data_dir = tmp.path().join("NotoPlus");
    let store = MemoryCredentialStore::default();

    let embedded_or_none = load_client_config(&data_dir, &store).ok().flatten();
    if option_env!("NOTOPLUS_EMBEDDED_GOOGLE_CLIENT_ID").is_some()
        || option_env!("NOTOPLUS_GOOGLE_CLIENT_ID").is_some()
    {
        let cfg = embedded_or_none.as_ref();
        assert!(cfg.is_some_and(|c| !c.client_id.trim().is_empty()));
    }

    assert!(save_client_config(&data_dir, &store, "override-cid", Some("override-sec")).is_ok());
    let overridden = load_client_config(&data_dir, &store).ok().flatten();
    assert_eq!(
        overridden.as_ref().map(|c| c.client_id.as_str()),
        Some("override-cid")
    );
    assert_eq!(
        overridden.as_ref().and_then(|c| c.client_secret.as_deref()),
        Some("override-sec")
    );
}

#[test]
fn per_account_workspace_creation_listing_and_selection_isolate_owners() {
    let Ok(tmp) = tempdir() else {
        return;
    };
    let data_dir = tmp.path().join("NotoPlus");
    let store: Arc<dyn CredentialStore> = Arc::new(MemoryCredentialStore::default());
    let manager =
        AuthSessionManager::with_paths(data_dir, Some(tmp.path().join("WidgetData")), store);

    let tokens = StoredOAuthTokens {
        access_token: "acc-tok".to_string(),
        refresh_token: Some("ref-tok".to_string()),
        expires_at_ms: Utc::now().timestamp_millis() + 3_600_000,
    };
    let user_a = GoogleUserInfo {
        sub: "user-a".to_string(),
        email: "a@example.com".to_string(),
        name: "User A".to_string(),
        picture_url: None,
    };
    assert!(
        manager
            .complete_login(&user_a, &tokens, None, ThemeMode::Dark, LocaleMode::Vi)
            .is_ok()
    );
    assert!(
        manager
            .list_workspaces_for_user("user-a")
            .is_ok_and(|list| list.is_empty())
    );

    let created = manager.create_workspace_for_active(
        "Product Design",
        "#F97316",
        None,
        ThemeMode::Dark,
        LocaleMode::Vi,
    );
    assert!(created.is_ok());
    let Ok((acc_after, ws_first)) = created else {
        return;
    };
    assert_eq!(
        acc_after.active_workspace_id.as_deref(),
        Some(ws_first.id.as_str())
    );
    assert_eq!(ws_first.badge_initial(), "P");
    assert_eq!(ws_first.badge_monogram(), "PD");

    let custom_dir = tmp.path().join("ExistingVault");
    let second = manager.create_workspace_with_icon_for_active(
        "Personal",
        "#6366F1",
        Some("book"),
        Some(&custom_dir),
        ThemeMode::Light,
        LocaleMode::En,
    );
    assert!(second.is_ok());
    let Ok((_, ws_second)) = second else {
        return;
    };
    assert_eq!(ws_second.icon_asset_path(), Some("icons/book.svg"));
    assert!(
        manager
            .list_workspaces_for_user("user-a")
            .is_ok_and(|l| l.len() == 2)
    );
    assert!(
        manager
            .list_workspaces_for_user("user-b")
            .is_ok_and(|list| list.is_empty())
    );

    let switched =
        manager.select_workspace_for_active(&ws_first.id, ThemeMode::Dark, LocaleMode::Vi);
    assert!(switched.is_ok());
    let Ok((acc_switched, _)) = switched else {
        return;
    };
    assert_eq!(
        acc_switched.active_workspace_id.as_deref(),
        Some(ws_first.id.as_str())
    );
    assert_ne!(ws_first.id, ws_second.id);
}

#[test]
fn local_offline_profile_works_without_oauth_tokens_and_syncs_manifest() {
    let Ok(tmp) = tempfile::tempdir() else {
        return;
    };
    let data_dir = tmp.path().join("AppData");
    let widget_dir = tmp.path().join("WidgetData");
    let cred_store = Arc::new(MemoryCredentialStore::default());
    let manager = AuthSessionManager::with_paths(data_dir, Some(widget_dir.clone()), cred_store);

    let signed = manager.sign_in_local_offline(ThemeMode::Dark, LocaleMode::Vi);
    assert!(signed.is_ok());
    let Ok(acc) = signed else {
        return;
    };
    assert_eq!(acc.google_sub, crate::LOCAL_PROFILE_SUB);

    let restored = manager.load_offline_active_session().ok().flatten();
    assert_eq!(
        restored.as_ref().map(|a| a.google_sub.as_str()),
        Some(crate::LOCAL_PROFILE_SUB)
    );

    assert!(
        manager
            .sync_widget_manifest_for_active(ThemeMode::Light, LocaleMode::En)
            .is_ok()
    );
    let manifest =
        std::fs::read_to_string(widget_dir.join("active_workspace.json")).unwrap_or_default();
    assert!(manifest.contains("\"theme\": \"light\""));
    assert!(manifest.contains("\"locale\": \"en\""));
}

#[test]
fn workspace_update_delete_and_vault_sync_preserve_files() -> Result<(), Box<dyn std::error::Error>>
{
    let tmp = tempdir()?;
    let store = Arc::new(MemoryCredentialStore::default());
    let cred_dyn: Arc<dyn CredentialStore> = Arc::clone(&store) as Arc<dyn CredentialStore>;
    let manager = AuthSessionManager::with_paths(
        tmp.path().join("NotoPlus"),
        Some(tmp.path().join("WidgetData")),
        cred_dyn,
    );

    let tokens_a = StoredOAuthTokens {
        access_token: "acc-a".to_string(),
        refresh_token: Some("ref-a".to_string()),
        expires_at_ms: Utc::now().timestamp_millis() + 3_600_000,
    };
    let user_a = GoogleUserInfo {
        sub: "sub-a".to_string(),
        email: "alpha@example.com".to_string(),
        name: "Alpha".to_string(),
        picture_url: None,
    };
    manager.complete_login(&user_a, &tokens_a, None, ThemeMode::Dark, LocaleMode::Vi)?;
    let (_, ws1) = manager.create_workspace_for_active(
        "Work",
        "#3B82F6",
        None,
        ThemeMode::Dark,
        LocaleMode::Vi,
    )?;
    let sentinel = std::path::PathBuf::from(&ws1.vault_dir).join("keep-me.txt");
    std::fs::write(&sentinel, "do not delete")?;

    let (_, ws1_upd) = manager.update_workspace_for_active(
        &ws1.id,
        "Work Renamed",
        "#10B981",
        Some("briefcase"),
        ThemeMode::Dark,
        LocaleMode::Vi,
    )?;
    assert_eq!(ws1_upd.name, "Work Renamed");
    assert_eq!(ws1_upd.color_hex, "#10B981");
    assert_eq!(ws1_upd.icon_name.as_deref(), Some("briefcase"));

    let moved_vault = tmp.path().join("MovedVault");
    manager.set_active_vault_dir(&moved_vault, ThemeMode::Dark, LocaleMode::Vi)?;
    let ws_after_move = manager.list_workspaces_for_user("sub-a")?;
    assert_eq!(
        ws_after_move.first().map(|w| w.vault_dir.as_str()),
        Some(moved_vault.to_string_lossy().as_ref())
    );

    let (_, ws2) = manager.create_workspace_for_active(
        "Personal",
        "#F97316",
        None,
        ThemeMode::Dark,
        LocaleMode::Vi,
    )?;
    let (acc_after_del, fallback) =
        manager.delete_workspace_for_active(&ws2.id, ThemeMode::Dark, LocaleMode::Vi)?;
    assert_eq!(
        acc_after_del.active_workspace_id.as_deref(),
        Some(ws1.id.as_str())
    );
    assert_eq!(
        fallback.as_ref().map(|w| w.id.as_str()),
        Some(ws1.id.as_str())
    );
    assert!(sentinel.is_file());
    Ok(())
}

#[test]
fn multi_account_switching_and_byo_oauth_facade_preserve_tokens()
-> Result<(), Box<dyn std::error::Error>> {
    let tmp = tempdir()?;
    let store = Arc::new(MemoryCredentialStore::default());
    let cred_dyn: Arc<dyn CredentialStore> = Arc::clone(&store) as Arc<dyn CredentialStore>;
    let manager = AuthSessionManager::with_paths(
        tmp.path().join("NotoPlus"),
        Some(tmp.path().join("WidgetData")),
        cred_dyn,
    );

    let tokens_a = StoredOAuthTokens {
        access_token: "acc-a".to_string(),
        refresh_token: Some("ref-a".to_string()),
        expires_at_ms: Utc::now().timestamp_millis() + 3_600_000,
    };
    let user_a = GoogleUserInfo {
        sub: "sub-a".to_string(),
        email: "alpha@example.com".to_string(),
        name: "Alpha".to_string(),
        picture_url: None,
    };
    manager.complete_login(&user_a, &tokens_a, None, ThemeMode::Dark, LocaleMode::Vi)?;

    let tokens_b = StoredOAuthTokens {
        access_token: "acc-b".to_string(),
        refresh_token: Some("ref-b".to_string()),
        expires_at_ms: Utc::now().timestamp_millis() + 3_600_000,
    };
    let user_b = GoogleUserInfo {
        sub: "sub-b".to_string(),
        email: "beta@example.com".to_string(),
        name: "Beta".to_string(),
        picture_url: None,
    };
    manager.complete_login(&user_b, &tokens_b, None, ThemeMode::Dark, LocaleMode::Vi)?;

    let list = manager.list_accounts()?;
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].account.google_sub, "sub-b");
    assert!(list[0].is_active);
    assert!(list[1].has_credentials);

    manager.switch_account("sub-a", ThemeMode::Dark, LocaleMode::Vi)?;
    assert!(store.load_secret("notoplus-google", "sub-b")?.is_some());
    let next = manager.remove_account("sub-a", ThemeMode::Dark, LocaleMode::Vi)?;
    assert_eq!(next.as_ref().map(|a| a.google_sub.as_str()), Some("sub-b"));

    manager.configure_oauth_client("byo-client-id", Some("byo-sec"))?;
    assert_eq!(
        manager.client_config_source()?,
        crate::ClientConfigSource::UserStored
    );
    manager.clear_oauth_client()?;
    Ok(())
}

#[test]
fn pcloud_token_flow_parses_regions_enforces_state_and_allowlist() {
    let url = crate::build_pcloud_auth_url(
        "my-pcloud-client",
        crate::PCLOUD_DESKTOP_REDIRECT_URI,
        "csrf-state-1",
    )
    .ok()
    .unwrap_or_default();
    assert!(url.contains("response_type=token"));
    assert!(url.contains("client_id=my-pcloud-client"));
    assert!(url.contains("state=csrf-state-1"));

    let eu = crate::parse_pcloud_callback_fragment(
        "http://127.0.0.1:43821/pcloud/callback#access_token=pc-tok-eu&locationid=2&hostname=eapi.pcloud.com&userid=42&state=csrf-state-1",
        Some("csrf-state-1"),
    );
    assert!(eu.is_ok());
    if let Ok(payload) = eu {
        assert_eq!(payload.location_id, 2);
        assert_eq!(payload.api_hostname, crate::PCLOUD_EU_HOST);
        assert_eq!(payload.uid_hint, Some(42));
        let dbg = format!("{payload:?}");
        assert!(!dbg.contains("pc-tok-eu"));
        assert!(dbg.contains("[REDACTED]"));
    }

    let bad_state = crate::parse_pcloud_callback_fragment(
        "#access_token=pc-tok&locationid=1&state=wrong",
        Some("expected"),
    );
    assert!(matches!(bad_state, Err(AuthError::InvalidState)));

    let ssrf = crate::parse_pcloud_callback_fragment(
        "#access_token=pc-tok&hostname=evil.example.com&state=ok",
        Some("ok"),
    );
    assert!(matches!(ssrf, Err(AuthError::OAuthRejected(_))));
}

#[test]
fn pcloud_connect_from_redirect_stores_token_in_keyring_not_json()
-> Result<(), Box<dyn std::error::Error>> {
    let tmp = tempdir()?;
    let data_dir = tmp.path().join("NotoPlus");
    let store = MemoryCredentialStore::default();
    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(async {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let server = tokio::spawn(async move {
            if let Ok((mut stream, _)) = listener.accept().await {
                let mut buf = [0_u8; 2048];
                let _ = stream.read(&mut buf).await;
                let json = r#"{"result":0,"userid":7788,"email":"kb@pcloud.test"}"#;
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{json}",
                    json.len()
                );
                let _ = stream.write_all(resp.as_bytes()).await;
            }
        });

        let meta = crate::connect_pcloud_from_redirect_url_async(
            &data_dir,
            &store,
            "pcloud-cid-9",
            "http://127.0.0.1:43821/pcloud/callback#access_token=super-secret-pc-token&locationid=1&hostname=api.pcloud.com",
            Some(&format!("http://{addr}")),
        )
        .await?;
        let _ = server.await;
        assert_eq!(meta.uid, 7788);
        assert_eq!(meta.email, "kb@pcloud.test");
        assert_eq!(meta.api_hostname, crate::PCLOUD_US_HOST);

        let raw_json = std::fs::read_to_string(crate::pcloud_meta_path(&data_dir))?;
        assert!(!raw_json.contains("super-secret-pc-token"));
        assert!(raw_json.contains("kb@pcloud.test"));
        assert_eq!(
            crate::load_pcloud_bearer_for_uid(&store, 7788)?.as_deref(),
            Some("super-secret-pc-token")
        );
        assert_eq!(
            crate::load_active_pcloud_bearer(&data_dir, &store)?.as_deref(),
            Some("super-secret-pc-token")
        );
        assert!(
            crate::load_pcloud_bearer_for_uid(&store, 9999)?.is_none(),
            "Another pCloud UID must never read UID 7788's token"
        );
        assert_eq!(
            crate::load_pcloud_client_id(&data_dir).as_deref(),
            Some("pcloud-cid-9")
        );

        crate::disconnect_pcloud(&data_dir, &store)?;
        assert!(crate::load_pcloud_account_meta(&data_dir).is_none());
        assert!(crate::load_pcloud_bearer_for_uid(&store, 7788)?.is_none());
        assert!(crate::load_active_pcloud_bearer(&data_dir, &store)?.is_none());
        Ok::<(), Box<dyn std::error::Error>>(())
    })?;
    Ok(())
}

#[test]
fn google_pkce_loopback_full_e2e_and_cancel_flow_work() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = tempdir()?;
    let data_dir = tmp.path().join("NotoPlus");
    let store = Arc::new(MemoryCredentialStore::default());
    let manager = AuthSessionManager::with_paths(
        data_dir,
        Some(tmp.path().join("WidgetData")),
        Arc::clone(&store) as Arc<dyn CredentialStore>,
    );
    let cfg = GoogleOAuthClientConfig {
        client_id: "google-cid-e2e".to_string(),
        client_secret: None,
    };
    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(async {
        let mock_listener = TcpListener::bind("127.0.0.1:0").await?;
        let mock_addr = mock_listener.local_addr()?;
        let server = tokio::spawn(async move {
            for _ in 0..2 {
                if let Ok((mut s, _)) = mock_listener.accept().await {
                    let mut buf = [0_u8; 4096];
                    let n = s.read(&mut buf).await.unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let body = if req.starts_with("POST /token") {
                        assert!(req.contains("code_verifier="));
                        r#"{"access_token":"tok-e2e-1","refresh_token":"ref-e2e-1","expires_in":3600}"#
                    } else {
                        r#"{"sub":"sub-e2e","email":"e2e@google.test","name":"E2E User"}"#
                    };
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = s.write_all(resp.as_bytes()).await;
                }
            }
        });

        let endpoints = GoogleOAuthEndpoints {
            auth_url: "https://accounts.google.com/o/oauth2/v2/auth".to_string(),
            token_url: format!("http://{mock_addr}/token"),
            userinfo_url: format!("http://{mock_addr}/userinfo"),
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let account = crate::run_google_pkce_sign_in_with_launcher_async(
            crate::GoogleSignInParams {
                manager: &manager,
                cfg: &cfg,
                endpoints: &endpoints,
                preferred_vault_dir: None,
                locale: LocaleMode::Vi,
                theme: ThemeMode::Dark,
                cancel_flag: cancel,
            },
            |auth_url| {
                let parsed = url::Url::parse(auth_url).map_err(AuthError::Url)?;
                let mut redirect_uri = String::new();
                let mut state = String::new();
                for (k, v) in parsed.query_pairs() {
                    if k == "redirect_uri" {
                        redirect_uri = v.into_owned();
                    } else if k == "state" {
                        state = v.into_owned();
                    }
                }
                tokio::spawn(async move {
                    let cb_url = format!("{redirect_uri}?code=auth-code-ok&state={state}");
                    let _ = reqwest::get(&cb_url).await;
                });
                Ok(())
            },
        )
        .await?;
        let _ = server.await;
        assert_eq!(account.email, "e2e@google.test");
        assert!(manager.load_offline_active_session()?.is_some());

        // Cancel path returns AuthError::Cancelled promptly
        let pre_cancel = Arc::new(AtomicBool::new(true));
        let cancelled = crate::run_google_pkce_sign_in_with_launcher_async(
            crate::GoogleSignInParams {
                manager: &manager,
                cfg: &cfg,
                endpoints: &endpoints,
                preferred_vault_dir: None,
                locale: LocaleMode::En,
                theme: ThemeMode::Dark,
                cancel_flag: pre_cancel,
            },
            |_| Ok(()),
        )
        .await;
        assert!(matches!(cancelled, Err(AuthError::Cancelled)));
        Ok::<(), Box<dyn std::error::Error>>(())
    })?;
    Ok(())
}

#[test]
fn pcloud_loopback_bridge_full_e2e_csrf_and_cancel_work() -> Result<(), Box<dyn std::error::Error>>
{
    let tmp = tempdir()?;
    let data_dir = tmp.path().join("NotoPlus");
    let store = MemoryCredentialStore::default();
    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(async {
        let userinfo_listener = TcpListener::bind("127.0.0.1:0").await?;
        let userinfo_addr = userinfo_listener.local_addr()?;
        let api_server = tokio::spawn(async move {
            if let Ok((mut s, _)) = userinfo_listener.accept().await {
                let mut buf = [0_u8; 2048];
                let _ = s.read(&mut buf).await;
                let json = r#"{"result":0,"userid":9001,"email":"loop@pcloud.test"}"#;
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{json}",
                    json.len()
                );
                let _ = s.write_all(resp.as_bytes()).await;
            }
        });

        let cb_listener = TcpListener::bind("127.0.0.1:0").await?;
        let cb_port = cb_listener.local_addr()?.port();
        let redirect_uri = format!("http://127.0.0.1:{cb_port}/pcloud/callback");
        let api_base = format!("http://{userinfo_addr}");

        let meta = crate::run_pcloud_token_sign_in_with_listener_async(
            cb_listener,
            crate::PCloudLoopbackParams {
                data_dir: &data_dir,
                creds: &store,
                client_id: "pc-loop-cid",
                redirect_uri: &redirect_uri,
                api_base_override: Some(&api_base),
                cancel_flag: Arc::new(AtomicBool::new(false)),
            },
            move |auth_url| {
                let parsed = url::Url::parse(auth_url).map_err(AuthError::Url)?;
                let state = parsed
                    .query_pairs()
                    .find(|(k, _)| k == "state")
                    .map_or_else(String::new, |(_, v)| v.into_owned());
                tokio::spawn(async move {
                    let client = reqwest::Client::new();
                    let html_res = client
                        .get(format!("http://127.0.0.1:{cb_port}/pcloud/callback"))
                        .send()
                        .await;
                    if let Ok(r) = html_res {
                        let body = r.text().await.unwrap_or_default();
                        assert!(body.contains("/pcloud/token"));
                    }
                    let frag = format!(
                        "#access_token=pc-loop-secret&locationid=1&hostname=api.pcloud.com&state={state}"
                    );
                    let _ = client
                        .post(format!("http://127.0.0.1:{cb_port}/pcloud/token"))
                        .json(&serde_json::json!({ "fragment": frag }))
                        .send()
                        .await;
                });
                Ok(())
            },
        )
        .await?;
        let _ = api_server.await;
        assert_eq!(meta.uid, 9001);
        assert_eq!(meta.email, "loop@pcloud.test");
        assert_eq!(
            crate::load_active_pcloud_bearer(&data_dir, &store)?.as_deref(),
            Some("pc-loop-secret")
        );

        // Wrong CSRF state over loopback bridge is rejected with 400 + InvalidState
        let bad_listener = TcpListener::bind("127.0.0.1:0").await?;
        let bad_port = bad_listener.local_addr()?.port();
        let bad_res = crate::run_pcloud_token_sign_in_with_listener_async(
            bad_listener,
            crate::PCloudLoopbackParams {
                data_dir: &data_dir,
                creds: &store,
                client_id: "pc-loop-cid",
                redirect_uri: &format!("http://127.0.0.1:{bad_port}/pcloud/callback"),
                api_base_override: Some(&api_base),
                cancel_flag: Arc::new(AtomicBool::new(false)),
            },
            move |_| {
                tokio::spawn(async move {
                    let client = reqwest::Client::new();
                    let resp = client
                        .post(format!("http://127.0.0.1:{bad_port}/pcloud/token"))
                        .json(&serde_json::json!({
                            "fragment": "#access_token=evil&locationid=1&hostname=api.pcloud.com&state=forged"
                        }))
                        .send()
                        .await;
                    if let Ok(r) = resp {
                        assert_eq!(r.status().as_u16(), 400);
                    }
                });
                Ok(())
            },
        )
        .await;
        assert!(matches!(bad_res, Err(AuthError::InvalidState)));

        // Cancel path returns AuthError::Cancelled cleanly
        let cancel_listener = TcpListener::bind("127.0.0.1:0").await?;
        let cancel_res = crate::run_pcloud_token_sign_in_with_listener_async(
            cancel_listener,
            crate::PCloudLoopbackParams {
                data_dir: &data_dir,
                creds: &store,
                client_id: "pc-loop-cid",
                redirect_uri: &redirect_uri,
                api_base_override: Some(&api_base),
                cancel_flag: Arc::new(AtomicBool::new(true)),
            },
            |_| Ok(()),
        )
        .await;
        assert!(matches!(cancel_res, Err(AuthError::Cancelled)));
        Ok::<(), Box<dyn std::error::Error>>(())
    })?;
    Ok(())
}

#[test]
fn pcloud_rejects_zero_uid_preserves_meta_on_keyring_delete_error_and_blocks_cross_owner_workspace_idor()
-> Result<(), Box<dyn std::error::Error>> {
    use notoplus_platform::{CredentialStore, PlatformError};
    use std::sync::atomic::AtomicBool;

    struct FailingDeleteStore {
        inner: MemoryCredentialStore,
        fail_delete: AtomicBool,
    }
    impl CredentialStore for FailingDeleteStore {
        fn save_secret(
            &self,
            service: &str,
            account: &str,
            secret: &str,
        ) -> Result<(), PlatformError> {
            self.inner.save_secret(service, account, secret)
        }
        fn load_secret(
            &self,
            service: &str,
            account: &str,
        ) -> Result<Option<String>, PlatformError> {
            self.inner.load_secret(service, account)
        }
        fn delete_secret(&self, service: &str, account: &str) -> Result<(), PlatformError> {
            if self.fail_delete.load(std::sync::atomic::Ordering::SeqCst) {
                return Err(PlatformError::Operation {
                    operation: "delete_secret",
                    detail: "simulated keyring busy".to_string(),
                });
            }
            self.inner.delete_secret(service, account)
        }
    }

    let tmp = tempfile::tempdir()?;
    let data_dir = tmp.path().join("data");
    let store = FailingDeleteStore {
        inner: MemoryCredentialStore::default(),
        fail_delete: AtomicBool::new(false),
    };

    // 1. uid == 0 must be rejected by save_pcloud_session (never collapses to shared "default" slot).
    let zero_meta = crate::PCloudAccountMeta {
        client_id: "cid".to_string(),
        uid: 0,
        email: "zero@pcloud.test".to_string(),
        location_id: 1,
        api_hostname: "api.pcloud.com".to_string(),
        connected_at_ms: 1,
    };
    assert!(crate::save_pcloud_session(&data_dir, &store, &zero_meta, "tok0").is_err());

    // 2. Switching pCloud account cleans up User A's uid slot, and failing disconnect keeps meta so retry succeeds.
    let meta_a = crate::PCloudAccountMeta {
        uid: 1001,
        email: "a@pcloud.test".to_string(),
        ..zero_meta.clone()
    };
    let meta_b = crate::PCloudAccountMeta {
        uid: 2002,
        email: "b@pcloud.test".to_string(),
        ..zero_meta
    };
    crate::save_pcloud_session(&data_dir, &store, &meta_a, "tok-a")?;
    assert_eq!(
        crate::load_pcloud_bearer_for_uid(&store, 1001)?.as_deref(),
        Some("tok-a")
    );
    crate::save_pcloud_session(&data_dir, &store, &meta_b, "tok-b")?;
    assert_eq!(crate::load_pcloud_bearer_for_uid(&store, 1001)?, None);
    assert_eq!(
        crate::load_active_pcloud_bearer(&data_dir, &store)?.as_deref(),
        Some("tok-b")
    );

    store
        .fail_delete
        .store(true, std::sync::atomic::Ordering::SeqCst);
    assert!(crate::disconnect_pcloud(&data_dir, &store).is_err());
    assert!(
        crate::load_pcloud_account_meta(&data_dir).is_some(),
        "Metadata must remain on disk when keyring deletion fails so retry can purge uid:2002"
    );
    store
        .fail_delete
        .store(false, std::sync::atomic::Ordering::SeqCst);
    crate::disconnect_pcloud(&data_dir, &store)?;
    assert_eq!(crate::load_pcloud_bearer_for_uid(&store, 2002)?, None);
    assert!(crate::load_pcloud_account_meta(&data_dir).is_none());
    Ok(())
}

#[test]
fn cross_owner_workspace_idor_is_explicitly_denied() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = tempfile::tempdir()?;
    let creds = Arc::new(MemoryCredentialStore::default());
    let mgr = AuthSessionManager::with_paths(
        tmp.path().join("auth"),
        Some(tmp.path().join("widget")),
        creds,
    );
    let avatar_a = tmp.path().join("avatar_a.png");
    std::fs::write(&avatar_a, b"png")?;
    mgr.complete_login(
        &GoogleUserInfo {
            sub: "sub-alice".to_string(),
            email: "alice@test.com".to_string(),
            name: "Alice".to_string(),
            picture_url: None,
        },
        &StoredOAuthTokens {
            access_token: "a-tok".to_string(),
            refresh_token: Some("a-ref".to_string()),
            expires_at_ms: 9_999_999_999_000,
        },
        None,
        ThemeMode::Dark,
        LocaleMode::Vi,
    )?;
    let (_, ws_a) = mgr.create_workspace_for_active(
        "Alice Secret WS",
        "#4772FA",
        Some(tmp.path().join("ws_a").as_path()),
        ThemeMode::Dark,
        LocaleMode::Vi,
    )?;

    mgr.complete_login(
        &GoogleUserInfo {
            sub: "sub-bob".to_string(),
            email: "bob@test.com".to_string(),
            name: "Bob".to_string(),
            picture_url: None,
        },
        &StoredOAuthTokens {
            access_token: "b-tok".to_string(),
            refresh_token: Some("b-ref".to_string()),
            expires_at_ms: 9_999_999_999_000,
        },
        None,
        ThemeMode::Dark,
        LocaleMode::Vi,
    )?;
    assert!(matches!(
        mgr.select_workspace_for_active(&ws_a.id, ThemeMode::Dark, LocaleMode::Vi),
        Err(AuthError::WorkspaceNotFound(_))
    ));
    assert!(matches!(
        mgr.update_workspace_for_active(
            &ws_a.id,
            "Hijacked",
            "#EF4444",
            None,
            ThemeMode::Dark,
            LocaleMode::Vi
        ),
        Err(AuthError::WorkspaceNotFound(_))
    ));
    assert!(matches!(
        mgr.delete_workspace_for_active(&ws_a.id, ThemeMode::Dark, LocaleMode::Vi),
        Err(AuthError::WorkspaceNotFound(_))
    ));
    Ok(())
}
