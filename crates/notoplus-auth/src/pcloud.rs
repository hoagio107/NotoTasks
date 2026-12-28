use crate::error::{AuthError, AuthResult};
use crate::pkce::generate_oauth_state;
use chrono::Utc;
use notoplus_platform::{CredentialStore, open_external_url};
use notoplus_storage::atomic_write_bytes;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use url::Url;

pub const PCLOUD_LOOPBACK_PORT: u16 = 43_821;
pub const PCLOUD_DESKTOP_REDIRECT_URI: &str = "http://127.0.0.1:43821/pcloud/callback";
pub const PCLOUD_AUTHORIZE_URL: &str = "https://my.pcloud.com/oauth2/authorize";
pub const PCLOUD_US_HOST: &str = "api.pcloud.com";
pub const PCLOUD_EU_HOST: &str = "eapi.pcloud.com";
pub const PCLOUD_CRED_SERVICE: &str = "NotoPlus.pCloud";
pub const PCLOUD_CRED_ACCOUNT: &str = "default";
const PCLOUD_META_FILE: &str = "pcloud_account.json";
const PCLOUD_CLIENT_ID_FILE: &str = "pcloud_client_id.txt";
const PCLOUD_LEGACY_SLOT_MIGRATED_FILE: &str = "pcloud_legacy_slot_migrated.txt";
const PCLOUD_CALLBACK_TIMEOUT_SECS: u64 = 180;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PCloudAccountMeta {
    pub client_id: String,
    pub uid: u64,
    pub email: String,
    pub location_id: u8,
    pub api_hostname: String,
    pub connected_at_ms: i64,
}

#[derive(Clone, PartialEq, Eq)]
pub struct PCloudCallbackPayload {
    pub bearer_token: String,
    pub location_id: u8,
    pub api_hostname: String,
    pub uid_hint: Option<u64>,
}

impl fmt::Debug for PCloudCallbackPayload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PCloudCallbackPayload")
            .field("bearer_token", &"[REDACTED]")
            .field("location_id", &self.location_id)
            .field("api_hostname", &self.api_hostname)
            .field("uid_hint", &self.uid_hint)
            .finish()
    }
}

#[derive(Deserialize)]
struct PCloudUserInfoResponse {
    #[serde(default)]
    result: i64,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    userid: Option<u64>,
    #[serde(default)]
    email: Option<String>,
}

#[derive(Deserialize)]
struct LoopbackTokenRelayBody {
    fragment: String,
}

/// Validates and normalizes pCloud regional API host (`api.pcloud.com` or `eapi.pcloud.com`) to prevent host spoofing.
///
/// # Errors
/// Returns `AuthError::OAuthRejected` if the reported host is outside the official US/EU allowlist.
pub fn normalize_pcloud_hostname(
    raw_host: Option<&str>,
    location_id: Option<u8>,
) -> AuthResult<(u8, String)> {
    if let Some(host) = raw_host.map(str::trim).filter(|s| !s.is_empty()) {
        if host.eq_ignore_ascii_case(PCLOUD_US_HOST) {
            return Ok((1, PCLOUD_US_HOST.to_string()));
        }
        if host.eq_ignore_ascii_case(PCLOUD_EU_HOST) {
            return Ok((2, PCLOUD_EU_HOST.to_string()));
        }
        return Err(AuthError::OAuthRejected(format!(
            "Unsupported pCloud API hostname: {host}"
        )));
    }
    match location_id.unwrap_or(1) {
        2 => Ok((2, PCLOUD_EU_HOST.to_string())),
        _ => Ok((1, PCLOUD_US_HOST.to_string())),
    }
}

/// Builds the pCloud `OAuth2` Token Flow authorization URL (`response_type=token`, Client ID only).
///
/// # Errors
/// Returns `AuthError::MissingClientId` or `AuthError::Url` if inputs are invalid.
pub fn build_pcloud_auth_url(
    client_id: &str,
    redirect_uri: &str,
    state: &str,
) -> AuthResult<String> {
    let trimmed_id = client_id.trim();
    if trimmed_id.is_empty() {
        return Err(AuthError::MissingClientId);
    }
    let mut url = Url::parse(PCLOUD_AUTHORIZE_URL)?;
    url.query_pairs_mut()
        .append_pair("client_id", trimmed_id)
        .append_pair("response_type", "token")
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("state", state);
    Ok(url.into())
}

/// Parses a pCloud `OAuth2` Token Flow callback URL or `#fragment` and optionally validates CSRF `state`.
///
/// # Errors
/// Returns `AuthError::OAuthRejected` or `AuthError::InvalidState` on missing token, error param, or state mismatch.
pub fn parse_pcloud_callback_fragment(
    raw_input: &str,
    expected_state: Option<&str>,
) -> AuthResult<PCloudCallbackPayload> {
    let trimmed = raw_input.trim();
    let fragment = if let Some((_, frag)) = trimmed.split_once('#') {
        frag
    } else if let Some((_, query)) = trimmed.split_once('?') {
        query
    } else {
        trimmed.trim_start_matches('#')
    };

    let params: HashMap<String, String> = url::form_urlencoded::parse(fragment.as_bytes())
        .into_owned()
        .collect();

    if let Some(err) = params.get("error").filter(|s| !s.trim().is_empty()) {
        return Err(AuthError::OAuthRejected(err.clone()));
    }
    if let Some(expected) = expected_state {
        let actual = params.get("state").map_or("", String::as_str);
        if actual != expected {
            return Err(AuthError::InvalidState);
        }
    }
    let token = params
        .get("access_token")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or(AuthError::InvalidState)?;
    let location_id = params
        .get("locationid")
        .and_then(|v| v.trim().parse::<u8>().ok());
    let (resolved_loc, api_hostname) =
        normalize_pcloud_hostname(params.get("hostname").map(String::as_str), location_id)?;
    let uid_hint = params
        .get("userid")
        .and_then(|v| v.trim().parse::<u64>().ok());

    Ok(PCloudCallbackPayload {
        bearer_token: token,
        location_id: resolved_loc,
        api_hostname,
        uid_hint,
    })
}

/// Queries pCloud `/userinfo` using a bearer token to verify the session and retrieve `(uid, email)`.
///
/// # Errors
/// Returns `AuthError` if HTTP fails or pCloud returns a non-zero API `result`.
pub async fn fetch_pcloud_userinfo_async(
    http: &reqwest::Client,
    api_base: &str,
    bearer_token: &str,
) -> AuthResult<(u64, String)> {
    let url = format!("{}/userinfo", api_base.trim_end_matches('/'));
    let res = http
        .get(&url)
        .bearer_auth(bearer_token)
        .send()
        .await?
        .error_for_status()?;
    let body: PCloudUserInfoResponse = res.json().await?;
    if body.result != 0 {
        let msg = body
            .error
            .unwrap_or_else(|| format!("pCloud error code {}", body.result));
        return Err(AuthError::OAuthRejected(msg));
    }
    let uid = body.userid.filter(|&id| id > 0).ok_or_else(|| {
        AuthError::OAuthRejected("pCloud /userinfo returned missing or zero userid".to_string())
    })?;
    let email = body
        .email
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("pcloud-{uid}"));
    Ok((uid, email))
}

#[must_use]
pub fn pcloud_meta_path(data_dir: &Path) -> PathBuf {
    data_dir.join(PCLOUD_META_FILE)
}

/// Returns the isolated OS keyring account identifier for a pCloud numeric UID.
#[must_use]
pub fn pcloud_cred_account_for_uid(uid: u64) -> String {
    if uid > 0 {
        format!("uid:{uid}")
    } else {
        PCLOUD_CRED_ACCOUNT.to_string()
    }
}

/// Saves public pCloud metadata to JSON and stores the bearer token in a UID-isolated OS Credential Store slot.
///
/// # Errors
/// Returns `AuthError` if OS keyring write or atomic JSON write fails.
pub fn save_pcloud_session(
    data_dir: &Path,
    creds: &dyn CredentialStore,
    meta: &PCloudAccountMeta,
    bearer_token: &str,
) -> AuthResult<()> {
    if meta.uid == 0 {
        return Err(AuthError::OAuthRejected(
            "pCloud session requires a non-zero numeric userid".to_string(),
        ));
    }
    let prev_uid = load_pcloud_account_meta(data_dir).map(|m| m.uid);
    let slot = pcloud_cred_account_for_uid(meta.uid);
    creds
        .save_secret(PCLOUD_CRED_SERVICE, &slot, bearer_token)
        .map_err(AuthError::Platform)?;
    if let Some(old_uid) = prev_uid
        && old_uid > 0
        && old_uid != meta.uid
    {
        let old_slot = pcloud_cred_account_for_uid(old_uid);
        let _ = creds.delete_secret(PCLOUD_CRED_SERVICE, &old_slot);
    }
    let _ = creds.delete_secret(PCLOUD_CRED_SERVICE, PCLOUD_CRED_ACCOUNT);
    let _ = atomic_write_bytes(
        &data_dir.join(PCLOUD_LEGACY_SLOT_MIGRATED_FILE),
        format!("uid:{}", meta.uid).as_bytes(),
    );
    let json = serde_json::to_vec_pretty(meta).map_err(|source| AuthError::Json {
        context: "serialize pcloud_account.json",
        source,
    })?;
    atomic_write_bytes(&pcloud_meta_path(data_dir), &json)?;
    let _ = save_pcloud_client_id(data_dir, &meta.client_id);
    Ok(())
}

/// Loads saved public pCloud account metadata if present.
#[must_use]
pub fn load_pcloud_account_meta(data_dir: &Path) -> Option<PCloudAccountMeta> {
    let raw = std::fs::read_to_string(pcloud_meta_path(data_dir)).ok()?;
    serde_json::from_str(&raw).ok()
}

/// Loads the saved pCloud bearer token from the legacy default OS Credential Store slot.
///
/// # Errors
/// Returns `AuthError::Platform` if reading OS keyring fails.
pub fn load_pcloud_bearer(creds: &dyn CredentialStore) -> AuthResult<Option<String>> {
    creds
        .load_secret(PCLOUD_CRED_SERVICE, PCLOUD_CRED_ACCOUNT)
        .map_err(AuthError::Platform)
}

/// Loads the saved pCloud bearer token strictly for `uid` (zero cross-account fallback).
///
/// # Errors
/// Returns `AuthError::Platform` if reading OS keyring fails.
pub fn load_pcloud_bearer_for_uid(
    creds: &dyn CredentialStore,
    uid: u64,
) -> AuthResult<Option<String>> {
    let slot = pcloud_cred_account_for_uid(uid);
    creds
        .load_secret(PCLOUD_CRED_SERVICE, &slot)
        .map_err(AuthError::Platform)
}

/// Loads the bearer token for the currently active pCloud account in `data_dir`, migrating
/// a pre-isolation legacy `"default"` keyring slot into `uid:<uid>` once if present.
///
/// # Errors
/// Returns `AuthError::Platform` if OS keyring access fails.
pub fn load_active_pcloud_bearer(
    data_dir: &Path,
    creds: &dyn CredentialStore,
) -> AuthResult<Option<String>> {
    let Some(meta) = load_pcloud_account_meta(data_dir) else {
        return Ok(None);
    };
    if meta.uid == 0 {
        return Ok(None);
    }
    if let Some(tok) = load_pcloud_bearer_for_uid(creds, meta.uid)? {
        return Ok(Some(tok));
    }
    let migrated_sentinel = data_dir.join(PCLOUD_LEGACY_SLOT_MIGRATED_FILE);
    if !migrated_sentinel.is_file()
        && let Some(legacy_tok) = load_pcloud_bearer(creds)?
    {
        let slot = pcloud_cred_account_for_uid(meta.uid);
        creds
            .save_secret(PCLOUD_CRED_SERVICE, &slot, &legacy_tok)
            .map_err(AuthError::Platform)?;
        let _ = creds.delete_secret(PCLOUD_CRED_SERVICE, PCLOUD_CRED_ACCOUNT);
        let _ = atomic_write_bytes(&migrated_sentinel, format!("uid:{}", meta.uid).as_bytes());
        return Ok(Some(legacy_tok));
    }
    Ok(None)
}

/// Persists the user's configured pCloud Client ID locally (public identifier, never a secret).
///
/// # Errors
/// Returns `AuthError::Storage` if writing fails.
pub fn save_pcloud_client_id(data_dir: &Path, client_id: &str) -> AuthResult<()> {
    let trimmed = client_id.trim();
    let path = data_dir.join(PCLOUD_CLIENT_ID_FILE);
    if trimmed.is_empty() {
        let _ = std::fs::remove_file(path);
        return Ok(());
    }
    atomic_write_bytes(&path, trimmed.as_bytes())?;
    Ok(())
}

/// Returns the build-time or runtime-env configured public pCloud Client ID (never a secret).
#[must_use]
pub fn load_embedded_pcloud_client_id() -> Option<String> {
    if let Ok(env_val) = std::env::var("NOTOPLUS_PCLOUD_CLIENT_ID") {
        let trimmed = env_val.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    option_env!("NOTOPLUS_EMBEDDED_PCLOUD_CLIENT_ID")
        .or(option_env!("NOTOPLUS_PCLOUD_CLIENT_ID"))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
}

/// Reports whether a pCloud Client ID is already provided via env or build-time `.env.local`.
#[must_use]
pub fn has_embedded_pcloud_client_id() -> bool {
    load_embedded_pcloud_client_id().is_some()
}

/// Reads the effective pCloud Client ID:
/// 1) runtime env `NOTOPLUS_PCLOUD_CLIENT_ID`,
/// 2) saved `pcloud_client_id.txt` / `pcloud_account.json`,
/// 3) build-time embedded `NOTOPLUS_EMBEDDED_PCLOUD_CLIENT_ID` (from `.env.local`).
#[must_use]
pub fn load_pcloud_client_id(data_dir: &Path) -> Option<String> {
    if let Ok(env_val) = std::env::var("NOTOPLUS_PCLOUD_CLIENT_ID") {
        let trimmed = env_val.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    if let Ok(raw) = std::fs::read_to_string(data_dir.join(PCLOUD_CLIENT_ID_FILE)) {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    load_pcloud_account_meta(data_dir)
        .map(|m| m.client_id)
        .filter(|s| !s.trim().is_empty())
        .or_else(load_embedded_pcloud_client_id)
}

/// Removes active pCloud bearer credentials from OS keyring and deletes `pcloud_account.json`.
///
/// # Errors
/// Returns `AuthError::Platform` if OS keyring deletion fails.
pub fn disconnect_pcloud(data_dir: &Path, creds: &dyn CredentialStore) -> AuthResult<()> {
    let prev_uid = load_pcloud_account_meta(data_dir).map(|m| m.uid);
    if let Some(uid) = prev_uid
        && uid > 0
    {
        let slot = pcloud_cred_account_for_uid(uid);
        creds
            .delete_secret(PCLOUD_CRED_SERVICE, &slot)
            .map_err(AuthError::Platform)?;
    }
    creds
        .delete_secret(PCLOUD_CRED_SERVICE, PCLOUD_CRED_ACCOUNT)
        .map_err(AuthError::Platform)?;
    let _ = std::fs::remove_file(pcloud_meta_path(data_dir));
    Ok(())
}

/// Connects pCloud using a redirect URL or fragment with optional CSRF `expected_state` verification.
///
/// # Errors
/// Returns `AuthError` if parsing fails, `expected_state` mismatches, `/userinfo` fails, or saving credentials fails.
pub async fn connect_pcloud_from_redirect_url_verified_async(
    data_dir: &Path,
    creds: &dyn CredentialStore,
    client_id: &str,
    pasted_url: &str,
    expected_state: Option<&str>,
    api_base_override: Option<&str>,
) -> AuthResult<PCloudAccountMeta> {
    let trimmed_id = client_id.trim();
    if trimmed_id.is_empty() {
        return Err(AuthError::MissingClientId);
    }
    let payload = parse_pcloud_callback_fragment(pasted_url, expected_state)?;
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()?;
    let api_base = api_base_override.map_or_else(
        || format!("https://{}", payload.api_hostname),
        str::to_string,
    );
    let (uid, email) = fetch_pcloud_userinfo_async(&http, &api_base, &payload.bearer_token).await?;
    let meta = PCloudAccountMeta {
        client_id: trimmed_id.to_string(),
        uid: if uid > 0 {
            uid
        } else {
            payload.uid_hint.unwrap_or(0)
        },
        email,
        location_id: payload.location_id,
        api_hostname: payload.api_hostname,
        connected_at_ms: Utc::now().timestamp_millis(),
    };
    save_pcloud_session(data_dir, creds, &meta, &payload.bearer_token)?;
    Ok(meta)
}

/// Connects pCloud using a pasted redirect URL or fragment (fallback when loopback port is busy or in tests).
///
/// # Errors
/// Returns `AuthError` if parsing fails, `/userinfo` fails, or saving credentials fails.
pub async fn connect_pcloud_from_redirect_url_async(
    data_dir: &Path,
    creds: &dyn CredentialStore,
    client_id: &str,
    pasted_url: &str,
    api_base_override: Option<&str>,
) -> AuthResult<PCloudAccountMeta> {
    connect_pcloud_from_redirect_url_verified_async(
        data_dir,
        creds,
        client_id,
        pasted_url,
        None,
        api_base_override,
    )
    .await
}

const CALLBACK_BRIDGE_HTML: &str = r#"<!doctype html><html><head><meta charset="utf-8"><title>NotoPlus pCloud</title>
<style>body{font-family:system-ui,sans-serif;background:#0f1115;color:#f3f4f6;display:flex;align-items:center;justify-content:center;height:100vh;margin:0}
.box{background:#181b22;border:1px solid #2b303b;border-radius:12px;padding:24px 28px;max-width:420px;text-align:center}</style></head>
<body><div class="box"><h3 id="t">Completing pCloud sign-in...</h3><p id="s">Please wait a moment.</p></div>
<script>(async()=>{try{const h=window.location.hash||window.location.search||'';
const r=await fetch('/pcloud/token',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({fragment:h})});
if(r.ok){document.getElementById('t').textContent='pCloud connected!';document.getElementById('s').textContent='You can close this tab and return to NotoPlus.';}
else{document.getElementById('t').textContent='Connection failed';document.getElementById('s').textContent=await r.text();}}
catch(e){document.getElementById('t').textContent='Connection error';document.getElementById('s').textContent=String(e);}})();</script></body></html>"#;

async fn write_http_response(
    stream: &mut tokio::net::TcpStream,
    status: &str,
    content_type: &str,
    body: &str,
) {
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes()).await;
    let _ = stream.shutdown().await;
}

fn parse_content_length(headers_raw: &str) -> usize {
    for line in headers_raw.lines() {
        if let Some((name, val)) = line.split_once(':')
            && name.trim().eq_ignore_ascii_case("content-length")
            && let Ok(len) = val.trim().parse::<usize>()
        {
            return len.min(65_536);
        }
    }
    0
}

async fn read_full_http_request(stream: &mut tokio::net::TcpStream) -> Option<String> {
    let mut buf = Vec::with_capacity(4096);
    let mut chunk = [0_u8; 2048];
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    let mut expected_total: Option<usize> = None;

    loop {
        if buf.len() >= 65_536 {
            break;
        }
        let now = tokio::time::Instant::now();
        if now >= deadline {
            break;
        }
        let read_res = tokio::time::timeout(deadline - now, stream.read(&mut chunk)).await;
        let Ok(Ok(n)) = read_res else {
            break;
        };
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);

        if expected_total.is_none()
            && let Some(hdr_end) = buf.windows(4).position(|w| w == b"\r\n\r\n")
        {
            let headers_str = String::from_utf8_lossy(&buf[..hdr_end]);
            let content_len = parse_content_length(&headers_str);
            expected_total = Some(hdr_end + 4 + content_len);
        }
        if let Some(total) = expected_total
            && buf.len() >= total
        {
            break;
        }
    }

    if buf.is_empty() {
        return None;
    }
    Some(String::from_utf8_lossy(&buf).into_owned())
}

async fn handle_pcloud_loopback_conn(
    stream: &mut tokio::net::TcpStream,
    expected_state: &str,
) -> Option<AuthResult<PCloudCallbackPayload>> {
    let req = read_full_http_request(stream).await?;
    let first_line = req.lines().next().unwrap_or("");
    if first_line.starts_with("GET /pcloud/callback") {
        write_http_response(
            stream,
            "200 OK",
            "text/html; charset=utf-8",
            CALLBACK_BRIDGE_HTML,
        )
        .await;
        return None;
    }
    if first_line.starts_with("POST /pcloud/token") {
        let body = req.split_once("\r\n\r\n").map_or("", |(_, b)| b.trim());
        let parsed_body: Result<LoopbackTokenRelayBody, _> = serde_json::from_str(body);
        match parsed_body {
            Ok(relay) => {
                let outcome = parse_pcloud_callback_fragment(&relay.fragment, Some(expected_state));
                match &outcome {
                    Ok(_) => {
                        write_http_response(stream, "200 OK", "text/plain; charset=utf-8", "OK")
                            .await;
                    }
                    Err(err) => {
                        write_http_response(
                            stream,
                            "400 Bad Request",
                            "text/plain; charset=utf-8",
                            &err.to_string(),
                        )
                        .await;
                    }
                }
                return Some(outcome);
            }
            Err(err) => {
                write_http_response(
                    stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    &err.to_string(),
                )
                .await;
                return Some(Err(AuthError::InvalidState));
            }
        }
    }
    write_http_response(
        stream,
        "404 Not Found",
        "text/plain; charset=utf-8",
        "Not Found",
    )
    .await;
    None
}

/// Parameters for running the pCloud `OAuth2` loopback flow with an injected listener & launcher.
pub struct PCloudLoopbackParams<'a> {
    pub data_dir: &'a Path,
    pub creds: &'a dyn CredentialStore,
    pub client_id: &'a str,
    pub redirect_uri: &'a str,
    pub api_base_override: Option<&'a str>,
    pub cancel_flag: Arc<AtomicBool>,
}

/// Executes the pCloud `OAuth2` Token Flow on a provided loopback `TcpListener` and browser launcher.
///
/// # Errors
/// Returns `AuthError` if client ID is empty, browser launch fails, user cancels, timeout expires, CSRF state fails, or `/userinfo` fails.
pub async fn run_pcloud_token_sign_in_with_listener_async<F>(
    listener: TcpListener,
    params: PCloudLoopbackParams<'_>,
    launch_browser: F,
) -> AuthResult<PCloudAccountMeta>
where
    F: FnOnce(&str) -> AuthResult<()>,
{
    let trimmed_id = params.client_id.trim();
    if trimmed_id.is_empty() {
        return Err(AuthError::MissingClientId);
    }
    let state = generate_oauth_state();
    let auth_url = build_pcloud_auth_url(trimmed_id, params.redirect_uri, &state)?;
    launch_browser(&auth_url)?;

    let deadline = tokio::time::Instant::now() + Duration::from_secs(PCLOUD_CALLBACK_TIMEOUT_SECS);
    let payload = loop {
        if params.cancel_flag.load(Ordering::Relaxed) {
            return Err(AuthError::Cancelled);
        }
        let now = tokio::time::Instant::now();
        if now >= deadline {
            return Err(AuthError::Timeout);
        }
        let remaining = (deadline - now).min(Duration::from_millis(300));
        match tokio::time::timeout(remaining, listener.accept()).await {
            Ok(Ok((mut stream, _))) => {
                if let Some(res) = handle_pcloud_loopback_conn(&mut stream, &state).await {
                    break res?;
                }
            }
            Ok(Err(err)) => return Err(AuthError::Io(err)),
            Err(_) => {}
        }
    };

    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()?;
    let api_base = params.api_base_override.map_or_else(
        || format!("https://{}", payload.api_hostname),
        str::to_string,
    );
    let (uid, email) = fetch_pcloud_userinfo_async(&http, &api_base, &payload.bearer_token).await?;
    let meta = PCloudAccountMeta {
        client_id: trimmed_id.to_string(),
        uid: if uid > 0 {
            uid
        } else {
            payload.uid_hint.unwrap_or(0)
        },
        email,
        location_id: payload.location_id,
        api_hostname: payload.api_hostname,
        connected_at_ms: Utc::now().timestamp_millis(),
    };
    save_pcloud_session(params.data_dir, params.creds, &meta, &payload.bearer_token)?;
    Ok(meta)
}

/// Executes the interactive browser `OAuth2` Token Flow for pCloud on Desktop (`127.0.0.1:43821`).
///
/// # Errors
/// Returns `AuthError` if port binding fails, browser launch fails, user cancels, timeout expires, or `/userinfo` fails.
pub async fn run_pcloud_token_sign_in_async(
    data_dir: &Path,
    creds: &dyn CredentialStore,
    client_id: &str,
    cancel_flag: Arc<AtomicBool>,
) -> AuthResult<PCloudAccountMeta> {
    if client_id.trim().is_empty() {
        return Err(AuthError::MissingClientId);
    }
    let listener = TcpListener::bind(("127.0.0.1", PCLOUD_LOOPBACK_PORT)).await?;
    run_pcloud_token_sign_in_with_listener_async(
        listener,
        PCloudLoopbackParams {
            data_dir,
            creds,
            client_id,
            redirect_uri: PCLOUD_DESKTOP_REDIRECT_URI,
            api_base_override: None,
            cancel_flag,
        },
        |url| open_external_url(url).map_err(AuthError::Platform),
    )
    .await
}
