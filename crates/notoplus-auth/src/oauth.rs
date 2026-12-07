use crate::client_config::{GOOGLE_OAUTH_SCOPES, GoogleOAuthClientConfig};
use crate::error::{AuthError, AuthResult};
use chrono::Utc;
use notoplus_domain::models::LocaleMode;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpListener;
use url::Url;

pub const DEFAULT_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
pub const DEFAULT_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
pub const DEFAULT_USERINFO_URL: &str = "https://www.googleapis.com/oauth2/v3/userinfo";

#[derive(Debug, Clone)]
pub struct GoogleOAuthEndpoints {
    pub auth_url: String,
    pub token_url: String,
    pub userinfo_url: String,
}

impl Default for GoogleOAuthEndpoints {
    fn default() -> Self {
        Self {
            auth_url: DEFAULT_AUTH_URL.to_string(),
            token_url: DEFAULT_TOKEN_URL.to_string(),
            userinfo_url: DEFAULT_USERINFO_URL.to_string(),
        }
    }
}

/// OAuth secrets kept exclusively in memory / Windows Credential Manager (never logged in full).
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredOAuthTokens {
    pub access_token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    pub expires_at_ms: i64,
}

impl std::fmt::Debug for StoredOAuthTokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoredOAuthTokens")
            .field("access_token", &"[REDACTED]")
            .field(
                "refresh_token",
                &self.refresh_token.as_ref().map(|_| "[REDACTED]"),
            )
            .field("expires_at_ms", &self.expires_at_ms)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoogleUserInfo {
    pub sub: String,
    pub email: String,
    pub name: String,
    pub picture_url: Option<String>,
}

#[derive(Deserialize)]
struct TokenEndpointResponse {
    access_token: Option<String>,
    refresh_token: Option<String>,
    expires_in: Option<i64>,
}

#[derive(Deserialize)]
struct UserInfoResponse {
    sub: Option<String>,
    email: Option<String>,
    name: Option<String>,
    picture: Option<String>,
}

#[derive(Deserialize)]
struct OAuthErrorBody {
    error: Option<String>,
    error_description: Option<String>,
}

fn sanitize_oauth_error_detail(raw: &str) -> String {
    if let Ok(parsed) = serde_json::from_str::<OAuthErrorBody>(raw) {
        let code = parsed.error.unwrap_or_default();
        let desc = parsed.error_description.unwrap_or_default();
        if !code.is_empty() || !desc.is_empty() {
            return if desc.is_empty() {
                code
            } else {
                format!("{code}: {desc}")
            };
        }
    }
    let clean = raw.trim();
    let mut chars = clean.chars();
    let head: String = chars.by_ref().take(180).collect();
    if chars.next().is_some() {
        format!("{head}...")
    } else {
        head
    }
}

/// Builds the Google `OAuth2` Authorization Code + PKCE (S256) URL.
///
/// # Errors
/// Returns `AuthError::MissingClientId` if `client_id` is empty or `AuthError::Url` if the endpoint fails URL parsing.
pub fn build_google_auth_url(
    client_id: &str,
    redirect_uri: &str,
    state: &str,
    code_challenge: &str,
    endpoints: &GoogleOAuthEndpoints,
) -> AuthResult<String> {
    let trimmed = client_id.trim();
    if trimmed.is_empty() {
        return Err(AuthError::MissingClientId);
    }
    let mut url = Url::parse(&endpoints.auth_url)?;
    url.query_pairs_mut()
        .append_pair("client_id", trimmed)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("scope", GOOGLE_OAUTH_SCOPES)
        .append_pair("code_challenge", code_challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("access_type", "offline")
        .append_pair("prompt", "consent")
        .append_pair("state", state);
    Ok(url.to_string())
}

/// Binds an ephemeral `127.0.0.1` TCP listener for the OAuth loopback redirect.
///
/// # Errors
/// Returns `AuthError::Io` if binding or reading the local port fails.
pub async fn start_loopback_listener() -> AuthResult<(TcpListener, u16)> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let port = listener.local_addr()?.port();
    Ok((listener, port))
}

fn callback_html(success: bool, locale: LocaleMode) -> &'static str {
    match (success, locale) {
        (true, LocaleMode::Vi) => {
            "<!doctype html><html><head><meta charset=\"utf-8\"><title>NotoPlus Sync</title>\
            <style>body{font-family:Segoe UI,sans-serif;display:flex;align-items:center;justify-content:center;height:100vh;margin:0;background:#0a0a0a;color:#fafafa}.box{padding:28px 32px;border:1px solid #262626;border-radius:12px;text-align:center;max-width:420px}</style></head>\
            <body><div class=\"box\"><h2>Đăng nhập Google thành công</h2><p>Bạn có thể đóng tab trình duyệt này và quay lại NotoPlus.</p></div></body></html>"
        }
        (true, LocaleMode::En) => {
            "<!doctype html><html><head><meta charset=\"utf-8\"><title>NotoPlus Sync</title>\
            <style>body{font-family:Segoe UI,sans-serif;display:flex;align-items:center;justify-content:center;height:100vh;margin:0;background:#0a0a0a;color:#fafafa}.box{padding:28px 32px;border:1px solid #262626;border-radius:12px;text-align:center;max-width:420px}</style></head>\
            <body><div class=\"box\"><h2>Google Sign-In Complete</h2><p>You can close this browser tab and return to NotoPlus.</p></div></body></html>"
        }
        (false, LocaleMode::Vi) => {
            "<!doctype html><html><head><meta charset=\"utf-8\"><title>NotoPlus Sync</title>\
            <style>body{font-family:Segoe UI,sans-serif;display:flex;align-items:center;justify-content:center;height:100vh;margin:0;background:#0a0a0a;color:#fafafa}.box{padding:28px 32px;border:1px solid #262626;border-radius:12px;text-align:center;max-width:420px}</style></head>\
            <body><div class=\"box\"><h2>Đăng nhập Google không thành công</h2><p>Vui lòng quay lại NotoPlus và thử lại.</p></div></body></html>"
        }
        (false, LocaleMode::En) => {
            "<!doctype html><html><head><meta charset=\"utf-8\"><title>NotoPlus Sync</title>\
            <style>body{font-family:Segoe UI,sans-serif;display:flex;align-items:center;justify-content:center;height:100vh;margin:0;background:#0a0a0a;color:#fafafa}.box{padding:28px 32px;border:1px solid #262626;border-radius:12px;text-align:center;max-width:420px}</style></head>\
            <body><div class=\"box\"><h2>Google Sign-In Failed</h2><p>Please return to NotoPlus and try again.</p></div></body></html>"
        }
    }
}

fn parse_callback_query(request: &str) -> Option<HashMap<String, String>> {
    let first_line = request.lines().next()?;
    let target = first_line.split_whitespace().nth(1)?;
    if !target.starts_with("/oauth2callback") {
        return None;
    }
    let dummy = Url::parse(&format!("http://127.0.0.1{target}")).ok()?;
    let mut map = HashMap::new();
    for (k, v) in dummy.query_pairs() {
        map.insert(k.into_owned(), v.into_owned());
    }
    Some(map)
}

async fn write_http_response(stream: &mut tokio::net::TcpStream, status: &str, body_html: &str) {
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body_html.len(),
        body_html
    );
    let _ = stream.write_all(response.as_bytes()).await;
    let _ = stream.flush().await;
}

/// Waits for the loopback OAuth callback matching `expected_state` with cancellation and timeout support.
///
/// # Errors
/// Returns `AuthError::Cancelled`, `AuthError::Timeout`, `AuthError::InvalidState`, or `AuthError::OAuthRejected`.
pub async fn await_loopback_callback_async(
    listener: TcpListener,
    expected_state: &str,
    timeout: Duration,
    cancel_flag: &Arc<AtomicBool>,
    locale: LocaleMode,
) -> AuthResult<String> {
    let deadline = Instant::now() + timeout;
    loop {
        if cancel_flag.load(Ordering::Relaxed) {
            return Err(AuthError::Cancelled);
        }
        let now = Instant::now();
        if now >= deadline {
            return Err(AuthError::Timeout);
        }
        let step = (deadline - now).min(Duration::from_millis(200));
        let Ok(accept_res) = tokio::time::timeout(step, listener.accept()).await else {
            continue;
        };
        let (mut stream, _) = accept_res?;
        let mut buf = [0_u8; 4096];
        // Ignore speculative browser pre-connect sockets that time out or close without sending bytes.
        let Ok(read_res) =
            tokio::time::timeout(Duration::from_secs(3), stream.read(&mut buf)).await
        else {
            continue;
        };
        let n = match read_res {
            Ok(bytes) if bytes > 0 => bytes,
            Ok(_) | Err(_) => continue,
        };
        let req_str = String::from_utf8_lossy(&buf[..n]);
        let Some(params) = parse_callback_query(&req_str) else {
            write_http_response(&mut stream, "404 Not Found", "").await;
            continue;
        };

        let recv_state = params.get("state").map_or("", String::as_str);
        if recv_state != expected_state {
            write_http_response(&mut stream, "400 Bad Request", callback_html(false, locale)).await;
            return Err(AuthError::InvalidState);
        }
        if let Some(err_code) = params.get("error").filter(|e| !e.trim().is_empty()) {
            write_http_response(&mut stream, "400 Bad Request", callback_html(false, locale)).await;
            return Err(AuthError::OAuthRejected(err_code.clone()));
        }
        let Some(code) = params.get("code").filter(|c| !c.trim().is_empty()) else {
            write_http_response(&mut stream, "400 Bad Request", callback_html(false, locale)).await;
            return Err(AuthError::InvalidState);
        };
        write_http_response(&mut stream, "200 OK", callback_html(true, locale)).await;
        return Ok(code.clone());
    }
}

/// Exchanges an authorization `code` + PKCE `verifier` for tokens and fetches the Google user profile.
///
/// # Errors
/// Returns `AuthError` if token exchange fails, JSON parsing fails, or `UserInfo` lookup fails.
pub async fn exchange_code_for_tokens_async(
    http: &reqwest::Client,
    cfg: &GoogleOAuthClientConfig,
    code: &str,
    verifier: &str,
    redirect_uri: &str,
    endpoints: &GoogleOAuthEndpoints,
) -> AuthResult<(StoredOAuthTokens, GoogleUserInfo)> {
    let mut params = vec![
        ("client_id", cfg.client_id.as_str()),
        ("code", code),
        ("code_verifier", verifier),
        ("grant_type", "authorization_code"),
        ("redirect_uri", redirect_uri),
    ];
    if let Some(secret) = cfg.client_secret.as_deref() {
        params.push(("client_secret", secret));
    }

    let res = http.post(&endpoints.token_url).form(&params).send().await?;
    if !res.status().is_success() {
        let status = res.status();
        let raw_detail = res.text().await.unwrap_or_default();
        let detail = sanitize_oauth_error_detail(&raw_detail);
        return Err(AuthError::OAuthRejected(format!("HTTP {status}: {detail}")));
    }
    let parsed: TokenEndpointResponse = res.json().await?;
    let access_token = parsed
        .access_token
        .filter(|t| !t.trim().is_empty())
        .ok_or_else(|| AuthError::OAuthRejected("Missing access_token in response".to_string()))?;
    let expires_in = parsed.expires_in.unwrap_or(3600).max(60);
    let expires_at_ms = Utc::now().timestamp_millis() + expires_in * 1000;

    let userinfo = fetch_google_userinfo_async(http, &access_token, endpoints).await?;
    let tokens = StoredOAuthTokens {
        access_token,
        refresh_token: parsed.refresh_token.filter(|r| !r.trim().is_empty()),
        expires_at_ms,
    };
    Ok((tokens, userinfo))
}

/// Refreshes a short-lived Google `access_token` using a stored `refresh_token`.
///
/// # Errors
/// Returns `AuthError` if the refresh request is rejected or network communication fails.
pub async fn refresh_access_token_async(
    http: &reqwest::Client,
    cfg: &GoogleOAuthClientConfig,
    refresh_token: &str,
    endpoints: &GoogleOAuthEndpoints,
) -> AuthResult<(String, i64)> {
    if refresh_token.trim().is_empty() {
        return Err(AuthError::MissingRefreshToken);
    }
    let mut params = vec![
        ("client_id", cfg.client_id.as_str()),
        ("refresh_token", refresh_token),
        ("grant_type", "refresh_token"),
    ];
    if let Some(secret) = cfg.client_secret.as_deref() {
        params.push(("client_secret", secret));
    }
    let res = http.post(&endpoints.token_url).form(&params).send().await?;
    if !res.status().is_success() {
        let status = res.status();
        let raw_detail = res.text().await.unwrap_or_default();
        let detail = sanitize_oauth_error_detail(&raw_detail);
        return Err(AuthError::OAuthRejected(format!(
            "Refresh failed HTTP {status}: {detail}"
        )));
    }
    let parsed: TokenEndpointResponse = res.json().await?;
    let access_token = parsed
        .access_token
        .filter(|t| !t.trim().is_empty())
        .ok_or_else(|| {
            AuthError::OAuthRejected("Missing access_token in refresh response".to_string())
        })?;
    let expires_in = parsed.expires_in.unwrap_or(3600).max(60);
    let expires_at_ms = Utc::now().timestamp_millis() + expires_in * 1000;
    Ok((access_token, expires_at_ms))
}

async fn fetch_google_userinfo_async(
    http: &reqwest::Client,
    access_token: &str,
    endpoints: &GoogleOAuthEndpoints,
) -> AuthResult<GoogleUserInfo> {
    let res = http
        .get(&endpoints.userinfo_url)
        .bearer_auth(access_token)
        .send()
        .await?;
    if !res.status().is_success() {
        let status = res.status();
        return Err(AuthError::OAuthRejected(format!("UserInfo HTTP {status}")));
    }
    let info: UserInfoResponse = res.json().await?;
    let sub = info
        .sub
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| AuthError::OAuthRejected("Missing sub from UserInfo".to_string()))?;
    let email = info
        .email
        .filter(|e| !e.trim().is_empty())
        .ok_or_else(|| AuthError::OAuthRejected("Missing email from UserInfo".to_string()))?;
    let name = info
        .name
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| email.clone());
    Ok(GoogleUserInfo {
        sub,
        email,
        name,
        picture_url: info.picture.filter(|p| !p.trim().is_empty()),
    })
}
