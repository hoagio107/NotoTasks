use crate::error::MobileResult;
use crate::runtime::shared_mobile_runtime;
use notoplus_sync::{
    ReleaseAssetKind, ReleaseInfo, SemVer, UpdateCheckOutcome,
    check_latest_android_github_release_async, download_and_verify_update_to_dir_async,
};
use std::path::Path;

#[derive(Debug, Clone, uniffi::Record)]
pub struct MobileUpdateCheckDto {
    pub is_available: bool,
    pub current_version: String,
    pub latest_version: String,
    pub tag_name: String,
    pub html_url: String,
    pub release_notes: String,
    pub asset_name: String,
    pub asset_download_url: String,
    pub asset_size_bytes: u64,
    pub checksums_url: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct MobileApkDownloadInputDto {
    pub tag_name: String,
    pub version: String,
    pub html_url: String,
    pub asset_name: String,
    pub asset_download_url: String,
    pub asset_size_bytes: u64,
    pub checksums_url: String,
    pub current_version: String,
    pub dest_dir: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct MobileStagedApkDto {
    pub file_path: String,
    pub version: String,
    pub sha256_verified: bool,
}

/// Checks GitHub Releases (`owner/repo`) for a newer Android APK matching `preferred_abi`
/// (with mandatory `SHA256SUMS.txt` presence and HTTPS GitHub host allowlist).
///
/// # Errors
/// Returns `MobileError` on invalid repo/version, network error, missing APK, or missing checksums.
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI exported functions accept owned String parameters"
)]
pub fn check_android_github_update(
    repo: String,
    current_version: String,
    preferred_abi: String,
) -> MobileResult<MobileUpdateCheckDto> {
    let rt = shared_mobile_runtime()?;
    let outcome = rt.block_on(check_latest_android_github_release_async(
        &repo,
        &current_version,
        &preferred_abi,
    ))?;
    Ok(match outcome {
        UpdateCheckOutcome::UpToDate { current, latest } => MobileUpdateCheckDto {
            is_available: false,
            current_version: current.to_string(),
            latest_version: latest.to_string(),
            tag_name: format!("v{latest}"),
            html_url: String::new(),
            release_notes: String::new(),
            asset_name: String::new(),
            asset_download_url: String::new(),
            asset_size_bytes: 0,
            checksums_url: String::new(),
        },
        UpdateCheckOutcome::Available(info) => MobileUpdateCheckDto {
            is_available: true,
            current_version,
            latest_version: info.version.to_string(),
            tag_name: info.tag_name,
            html_url: info.html_url,
            release_notes: info.body,
            asset_name: info.asset_name,
            asset_download_url: info.asset_download_url,
            asset_size_bytes: info.asset_size,
            checksums_url: info.checksums_url,
        },
    })
}

/// Downloads the Android APK into `input.dest_dir` and verifies its SHA-256 against `SHA256SUMS.txt`
/// (fail-closed: refuses untrusted URLs, missing checksums, oversized files, or tampered bytes).
///
/// # Errors
/// Returns `MobileError` if validation, download, checksum verification, or disk write fails.
#[uniffi::export]
pub fn download_and_verify_android_apk(
    input: MobileApkDownloadInputDto,
) -> MobileResult<MobileStagedApkDto> {
    let parsed_ver = SemVer::parse(&input.version)?;
    let release = ReleaseInfo {
        tag_name: input.tag_name,
        version: parsed_ver,
        html_url: input.html_url,
        body: String::new(),
        published_at: None,
        asset_name: input.asset_name,
        asset_download_url: input.asset_download_url,
        asset_size: input.asset_size_bytes,
        asset_kind: ReleaseAssetKind::AndroidApk,
        checksums_url: input.checksums_url,
    };
    let rt = shared_mobile_runtime()?;
    let staged = rt.block_on(download_and_verify_update_to_dir_async(
        &release,
        &input.current_version,
        Path::new(&input.dest_dir),
    ))?;
    Ok(MobileStagedApkDto {
        file_path: staged.file_path.to_string_lossy().to_string(),
        version: staged.version,
        sha256_verified: staged.sha256_verified,
    })
}
