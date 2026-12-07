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
    let manager = AuthSessionManager::with_paths(data_dir, None, cred_dyn);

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
