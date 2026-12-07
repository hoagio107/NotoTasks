pub mod client_config;
pub mod error;
pub mod oauth;
pub mod pkce;
pub mod session;

#[cfg(test)]
mod unit_tests;

pub use client_config::{
    GOOGLE_OAUTH_SCOPES, GoogleOAuthClientConfig, load_client_config, save_client_config,
};
pub use error::{AuthError, AuthResult};
pub use oauth::{
    GoogleOAuthEndpoints, GoogleUserInfo, StoredOAuthTokens, await_loopback_callback_async,
    build_google_auth_url, exchange_code_for_tokens_async, refresh_access_token_async,
    start_loopback_listener,
};
pub use pkce::{PkcePair, compute_s256_challenge, generate_oauth_state, generate_pkce_pair};
pub use session::{
    AccountsMetadataFile, AuthSessionManager, PublicGoogleAccount, run_google_pkce_sign_in_async,
};
