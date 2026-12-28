pub mod client_config;
pub mod error;
pub mod oauth;
pub mod pcloud;
pub mod pkce;
pub mod session;
pub mod workspace;

#[cfg(test)]
mod unit_tests;

pub use client_config::{
    ClientConfigSource, GOOGLE_OAUTH_SCOPES, GoogleOAuthClientConfig, clear_client_config,
    detect_client_config_source, load_client_config, save_client_config,
};
pub use error::{AuthError, AuthResult};
pub use oauth::{
    GoogleOAuthEndpoints, GoogleUserInfo, StoredOAuthTokens, await_loopback_callback_async,
    build_google_auth_url, exchange_code_for_tokens_async, refresh_access_token_async,
    start_loopback_listener,
};
pub use pcloud::{
    PCLOUD_AUTHORIZE_URL, PCLOUD_CRED_ACCOUNT, PCLOUD_CRED_SERVICE, PCLOUD_DESKTOP_REDIRECT_URI,
    PCLOUD_EU_HOST, PCLOUD_LOOPBACK_PORT, PCLOUD_US_HOST, PCloudAccountMeta, PCloudCallbackPayload,
    PCloudLoopbackParams, build_pcloud_auth_url, connect_pcloud_from_redirect_url_async,
    connect_pcloud_from_redirect_url_verified_async, disconnect_pcloud,
    fetch_pcloud_userinfo_async, has_embedded_pcloud_client_id, load_active_pcloud_bearer,
    load_embedded_pcloud_client_id, load_pcloud_account_meta, load_pcloud_bearer,
    load_pcloud_bearer_for_uid, load_pcloud_client_id, normalize_pcloud_hostname,
    parse_pcloud_callback_fragment, pcloud_cred_account_for_uid, pcloud_meta_path,
    run_pcloud_token_sign_in_async, run_pcloud_token_sign_in_with_listener_async,
    save_pcloud_client_id, save_pcloud_session,
};
pub use pkce::{PkcePair, compute_s256_challenge, generate_oauth_state, generate_pkce_pair};
pub use session::{
    AccountSummary, AccountsMetadataFile, AuthSessionManager, GoogleSignInParams,
    LOCAL_PROFILE_SUB, PublicGoogleAccount, run_google_pkce_sign_in_async,
    run_google_pkce_sign_in_with_launcher_async,
};
pub use workspace::{
    DEFAULT_WORKSPACE_COLORS, DEFAULT_WORKSPACE_ICONS, UserWorkspace, sanitize_workspace_slug,
    vault_has_existing_data, workspace_icon_asset_path,
};
