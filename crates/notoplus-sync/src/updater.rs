//! GitHub Releases auto-updater for `NotoTasks` Desktop:
//! `SemVer` comparison, release asset matching, mandatory SHA-256 verification,
//! and safe Windows portable/NSIS swap-and-relaunch orchestration.
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;
use thiserror::Error;

pub const DEFAULT_UPDATE_REPO: &str = "hoagio107/NotoTasks";
pub const AUTO_UPDATE_CHECK_COOLDOWN_MS: i64 = 12 * 3_600_000;
const MAX_DOWNLOAD_BYTES: u64 = 250 * 1024 * 1024;
const ALLOWED_GITHUB_HOSTS: &[&str] = &[
    "github.com",
    "api.github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
];

#[derive(Debug, Error)]
pub enum UpdateError {
    #[error("Invalid GitHub repository '{0}' (expected owner/repo)")]
    InvalidRepo(String),
    #[error("Invalid semantic version '{0}'")]
    InvalidVersion(String),
    #[error("No published GitHub release found for '{0}'")]
    NoReleaseFound(String),
    #[error("GitHub API rate limit exceeded; try again later")]
    RateLimited,
    #[error("Release '{0}' has no compatible Windows installer or portable zip asset")]
    NoCompatibleAsset(String),
    #[error("Release '{0}' is missing required SHA256SUMS.txt checksum verification data")]
    MissingChecksums(String),
    #[error("Rejected untrusted download URL: {0}")]
    UntrustedUrl(String),
    #[error("Download size {actual} bytes exceeds safety limit {limit} bytes")]
    AssetTooLarge { actual: u64, limit: u64 },
    #[error("SHA-256 checksum verification failed for '{file}': expected {expected}, got {actual}")]
    ChecksumMismatch {
        file: String,
        expected: String,
        actual: String,
    },
    #[error("HTTP request failed: {0}")]
    Http(String),
    #[error("Failed parsing GitHub release JSON: {0}")]
    Json(String),
    #[error("Filesystem error at {path}: {detail}")]
    Io { path: String, detail: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Option<String>,
}

impl SemVer {
    /// Parses a semantic version string such as `"2.0.0"`, `"v2.1.3"`, or `"v2.1.0-beta.1"`.
    ///
    /// # Errors
    /// Returns [`UpdateError::InvalidVersion`] if the string is not a valid `major.minor.patch`.
    pub fn parse(raw: &str) -> Result<Self, UpdateError> {
        let trimmed = raw.trim().trim_start_matches(['v', 'V']);
        let without_build = trimmed.split('+').next().unwrap_or(trimmed);
        let (core, pre) = match without_build.split_once('-') {
            Some((c, p)) if !p.is_empty() => (c, Some(p.to_string())),
            Some((c, _)) => (c, None),
            None => (without_build, None),
        };
        let mut parts = core.split('.');
        let parse_num = |seg: Option<&str>| -> Result<u64, UpdateError> {
            seg.ok_or_else(|| UpdateError::InvalidVersion(raw.to_string()))?
                .parse::<u64>()
                .map_err(|_parse_err| UpdateError::InvalidVersion(raw.to_string()))
        };
        let major = parse_num(parts.next())?;
        let minor = parse_num(parts.next())?;
        let patch = parse_num(parts.next())?;
        if parts.next().is_some() {
            return Err(UpdateError::InvalidVersion(raw.to_string()));
        }
        Ok(Self {
            major,
            minor,
            patch,
            pre,
        })
    }
}

impl fmt::Display for SemVer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if let Some(pre) = &self.pre {
            write!(f, "-{pre}")?;
        }
        Ok(())
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (&self.pre, &other.pre) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => compare_prerelease(a, b),
            })
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn compare_prerelease(a: &str, b: &str) -> Ordering {
    let mut pa = a.split('.');
    let mut pb = b.split('.');
    loop {
        match (pa.next(), pb.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(sa), Some(sb)) => {
                let ord = match (sa.parse::<u64>(), sb.parse::<u64>()) {
                    (Ok(na), Ok(nb)) => na.cmp(&nb),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => sa.cmp(sb),
                };
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseAssetKind {
    SetupExe,
    PortableZip,
    AndroidApk,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub version: SemVer,
    pub html_url: String,
    pub body: String,
    pub published_at: Option<String>,
    pub asset_name: String,
    pub asset_download_url: String,
    pub asset_size: u64,
    pub asset_kind: ReleaseAssetKind,
    pub checksums_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateCheckOutcome {
    UpToDate { current: SemVer, latest: SemVer },
    Available(Box<ReleaseInfo>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedUpdate {
    pub file_path: PathBuf,
    pub kind: ReleaseAssetKind,
    pub version: String,
    pub sha256_verified: bool,
}

#[derive(Debug, Deserialize)]
struct GitHubReleasePayload {
    tag_name: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    assets: Vec<GitHubAssetPayload>,
}

#[derive(Debug, Deserialize)]
struct GitHubAssetPayload {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

/// Validates and normalizes a GitHub repository identifier (`"owner/repo"` or GitHub URL).
///
/// # Errors
/// Returns [`UpdateError::InvalidRepo`] if the input does not match a strict `owner/repo` slug.
pub fn validate_github_repo(raw: &str) -> Result<String, UpdateError> {
    let trimmed = raw.trim().trim_end_matches('/');
    let stripped = trimmed
        .strip_prefix("https://github.com/")
        .or_else(|| trimmed.strip_prefix("http://github.com/"))
        .unwrap_or(trimmed)
        .trim_end_matches(".git")
        .trim_end_matches('/');
    let Some((owner, repo)) = stripped.split_once('/') else {
        return Err(UpdateError::InvalidRepo(raw.to_string()));
    };
    let valid_seg = |s: &str| -> bool {
        !s.is_empty()
            && s.len() <= 100
            && !s.contains("..")
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    if !valid_seg(owner) || !valid_seg(repo) {
        return Err(UpdateError::InvalidRepo(raw.to_string()));
    }
    Ok(format!("{owner}/{repo}"))
}

/// Returns `true` if the URL uses HTTPS and points to an official GitHub release host.
#[must_use]
pub fn is_trusted_github_url(raw_url: &str) -> bool {
    let Ok(parsed) = url::Url::parse(raw_url.trim()) else {
        return false;
    };
    if parsed.scheme() != "https" {
        return false;
    }
    parsed.host_str().is_some_and(|host| {
        ALLOWED_GITHUB_HOSTS
            .iter()
            .any(|allowed| host.eq_ignore_ascii_case(allowed))
    })
}

/// Returns `true` when `current_exe` resides inside an NSIS-installed directory (`Uninstall.exe` sibling).
#[must_use]
pub fn is_nsis_installed(current_exe: &Path) -> bool {
    current_exe
        .parent()
        .is_some_and(|dir| dir.join("Uninstall.exe").is_file())
}

/// Parses a GitHub `releases/latest` JSON payload for Windows Desktop and compares against `current_version`.
///
/// # Errors
/// Returns [`UpdateError`] if JSON/version is malformed or no compatible Windows asset exists.
pub fn parse_github_release_json(
    json_body: &str,
    current_version: &str,
    prefer_setup: bool,
) -> Result<UpdateCheckOutcome, UpdateError> {
    parse_github_release_with_selector(json_body, current_version, |assets| {
        select_windows_asset(assets, prefer_setup)
    })
}

/// Parses a GitHub `releases/latest` JSON payload for Android and compares against `current_version`.
///
/// Selects the matching `arm64-v8a` (or requested `preferred_abi`) `.apk` asset and requires
/// `SHA256SUMS.txt` over trusted HTTPS GitHub hosts (fail-closed).
///
/// # Errors
/// Returns [`UpdateError`] if JSON/version is malformed, no compatible `.apk` asset exists,
/// or `SHA256SUMS.txt` is missing / untrusted.
pub fn parse_github_android_release_json(
    json_body: &str,
    current_version: &str,
    preferred_abi: &str,
) -> Result<UpdateCheckOutcome, UpdateError> {
    parse_github_release_with_selector(json_body, current_version, |assets| {
        select_android_apk_asset(assets, preferred_abi)
    })
}

fn parse_github_release_with_selector<F>(
    json_body: &str,
    current_version: &str,
    select_asset: F,
) -> Result<UpdateCheckOutcome, UpdateError>
where
    F: FnOnce(&[GitHubAssetPayload]) -> Option<(&GitHubAssetPayload, ReleaseAssetKind)>,
{
    let current = SemVer::parse(current_version)?;
    let payload: GitHubReleasePayload =
        serde_json::from_str(json_body).map_err(|e| UpdateError::Json(e.to_string()))?;
    if payload.draft {
        return Err(UpdateError::NoReleaseFound(payload.tag_name));
    }
    let latest = SemVer::parse(&payload.tag_name)?;
    if latest <= current {
        return Ok(UpdateCheckOutcome::UpToDate { current, latest });
    }

    let (asset, kind) = select_asset(&payload.assets)
        .ok_or_else(|| UpdateError::NoCompatibleAsset(payload.tag_name.clone()))?;
    if !is_trusted_github_url(&asset.browser_download_url) {
        return Err(UpdateError::UntrustedUrl(
            asset.browser_download_url.clone(),
        ));
    }
    let checksums_url = payload
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
        .map(|a| a.browser_download_url.clone())
        .ok_or_else(|| UpdateError::MissingChecksums(payload.tag_name.clone()))?;
    if !is_trusted_github_url(&checksums_url) {
        return Err(UpdateError::UntrustedUrl(checksums_url));
    }

    let html_url = if is_trusted_github_url(&payload.html_url) {
        payload.html_url
    } else {
        format!(
            "https://github.com/{DEFAULT_UPDATE_REPO}/releases/tag/{}",
            payload.tag_name
        )
    };

    Ok(UpdateCheckOutcome::Available(Box::new(ReleaseInfo {
        tag_name: payload.tag_name,
        version: latest,
        html_url,
        body: payload.body.unwrap_or_default().trim().to_string(),
        published_at: payload.published_at,
        asset_name: asset.name.clone(),
        asset_download_url: asset.browser_download_url.clone(),
        asset_size: asset.size,
        asset_kind: kind,
        checksums_url,
    })))
}

fn select_android_apk_asset<'a>(
    assets: &'a [GitHubAssetPayload],
    preferred_abi: &str,
) -> Option<(&'a GitHubAssetPayload, ReleaseAssetKind)> {
    let abi_low = preferred_abi.trim().to_ascii_lowercase();
    let is_apk = |a: &&GitHubAssetPayload| {
        let low = a.name.to_ascii_lowercase();
        low.contains("nototasks")
            && Path::new(&a.name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("apk"))
    };
    if !abi_low.is_empty()
        && let Some(exact) = assets
            .iter()
            .find(|a| is_apk(a) && a.name.to_ascii_lowercase().contains(&abi_low))
    {
        return Some((exact, ReleaseAssetKind::AndroidApk));
    }
    // Fallback to universal APK (rejecting APKs explicitly tagged for another ABI).
    let other_abis = ["arm64-v8a", "armeabi-v7a", "x86_64", "x86"];
    assets
        .iter()
        .find(|a| {
            if !is_apk(a) {
                return false;
            }
            let low = a.name.to_ascii_lowercase();
            !other_abis
                .iter()
                .any(|abi| *abi != abi_low.as_str() && low.contains(abi))
        })
        .map(|a| (a, ReleaseAssetKind::AndroidApk))
}

fn select_windows_asset(
    assets: &[GitHubAssetPayload],
    prefer_setup: bool,
) -> Option<(&GitHubAssetPayload, ReleaseAssetKind)> {
    let setup = assets.iter().find(|a| {
        let low = a.name.to_ascii_lowercase();
        low.contains("nototasks") && low.ends_with("-setup.exe")
    });
    let portable = assets.iter().find(|a| {
        a.name.to_ascii_lowercase().contains("nototasks")
            && Path::new(&a.name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("zip"))
    });
    if prefer_setup {
        setup
            .map(|a| (a, ReleaseAssetKind::SetupExe))
            .or_else(|| portable.map(|a| (a, ReleaseAssetKind::PortableZip)))
    } else {
        portable
            .map(|a| (a, ReleaseAssetKind::PortableZip))
            .or_else(|| setup.map(|a| (a, ReleaseAssetKind::SetupExe)))
    }
}

/// Extracts the expected lowercase SHA-256 hex digest for `target_filename` from a `SHA256SUMS.txt` file.
#[must_use]
pub fn parse_sha256sums(content: &str, target_filename: &str) -> Option<String> {
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(hash) = parts.next() else {
            continue;
        };
        let Some(name_raw) = parts.next() else {
            continue;
        };
        let name = name_raw.trim_start_matches('*');
        let leaf = name.rsplit(['/', '\\']).next().unwrap_or(name);
        if leaf.eq_ignore_ascii_case(target_filename)
            && hash.len() == 64
            && hash.chars().all(|c| c.is_ascii_hexdigit())
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

/// Computes lowercase hex SHA-256 of `bytes`.
#[must_use]
pub fn compute_sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

fn build_http_client(
    current_version: &str,
    timeout_secs: u64,
) -> Result<reqwest::Client, UpdateError> {
    reqwest::Client::builder()
        .user_agent(format!("NotoTasks/{current_version}"))
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(|e| UpdateError::Http(e.to_string()))
}

async fn fetch_latest_github_release_json_async(
    repo: &str,
    current_version: &str,
) -> Result<String, UpdateError> {
    let clean_repo = validate_github_repo(repo)?;
    let _ = SemVer::parse(current_version)?;
    let endpoint = format!("https://api.github.com/repos/{clean_repo}/releases/latest");
    let client = build_http_client(current_version, 15)?;
    let resp = client
        .get(&endpoint)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .await
        .map_err(|e| UpdateError::Http(e.to_string()))?;

    let status = resp.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Err(UpdateError::NoReleaseFound(clean_repo));
    }
    if status == reqwest::StatusCode::FORBIDDEN || status == reqwest::StatusCode::TOO_MANY_REQUESTS
    {
        return Err(UpdateError::RateLimited);
    }
    if !status.is_success() {
        return Err(UpdateError::Http(format!("GitHub API HTTP {status}")));
    }
    resp.text()
        .await
        .map_err(|e| UpdateError::Http(e.to_string()))
}

/// Queries the GitHub Releases API asynchronously for the latest Windows Desktop release of `repo`.
///
/// # Errors
/// Returns [`UpdateError`] on invalid repo/version, network/rate-limit errors, or missing assets.
pub async fn check_latest_github_release_async(
    repo: &str,
    current_version: &str,
    prefer_setup: bool,
) -> Result<UpdateCheckOutcome, UpdateError> {
    let body = fetch_latest_github_release_json_async(repo, current_version).await?;
    parse_github_release_json(&body, current_version, prefer_setup)
}

/// Queries the GitHub Releases API asynchronously for the latest Android APK release of `repo`.
///
/// # Errors
/// Returns [`UpdateError`] on invalid repo/version, network/rate-limit errors, or missing APK/checksums.
pub async fn check_latest_android_github_release_async(
    repo: &str,
    current_version: &str,
    preferred_abi: &str,
) -> Result<UpdateCheckOutcome, UpdateError> {
    let body = fetch_latest_github_release_json_async(repo, current_version).await?;
    parse_github_android_release_json(&body, current_version, preferred_abi)
}

/// Blocking wrapper for [`check_latest_github_release_async`] suitable for background threads.
///
/// # Errors
/// Propagates [`UpdateError`] from the async check or runtime initialization.
pub fn check_latest_github_release_blocking(
    repo: &str,
    current_version: &str,
    prefer_setup: bool,
) -> Result<UpdateCheckOutcome, UpdateError> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| UpdateError::Http(e.to_string()))?;
    rt.block_on(check_latest_github_release_async(
        repo,
        current_version,
        prefer_setup,
    ))
}

/// Downloads `release`'s asset into `dest_dir` and enforces mandatory SHA-256 verification
/// against the release's `SHA256SUMS.txt` (fail-closed).
///
/// # Errors
/// Returns [`UpdateError`] on untrusted URL, missing checksums, download failure, size limit,
/// checksum mismatch, or I/O error.
pub async fn download_and_verify_update_to_dir_async(
    release: &ReleaseInfo,
    current_version: &str,
    dest_dir: &Path,
) -> Result<StagedUpdate, UpdateError> {
    if !is_trusted_github_url(&release.asset_download_url) {
        return Err(UpdateError::UntrustedUrl(
            release.asset_download_url.clone(),
        ));
    }
    if !is_trusted_github_url(&release.checksums_url) {
        return Err(UpdateError::UntrustedUrl(release.checksums_url.clone()));
    }
    if release.asset_size > MAX_DOWNLOAD_BYTES {
        return Err(UpdateError::AssetTooLarge {
            actual: release.asset_size,
            limit: MAX_DOWNLOAD_BYTES,
        });
    }

    let client = build_http_client(current_version, 180)?;
    let sums_resp = client
        .get(&release.checksums_url)
        .send()
        .await
        .map_err(|e| UpdateError::Http(e.to_string()))?;
    if !sums_resp.status().is_success() {
        return Err(UpdateError::MissingChecksums(format!(
            "{} (SHA256SUMS.txt HTTP {})",
            release.tag_name,
            sums_resp.status()
        )));
    }
    let sums_txt = sums_resp
        .text()
        .await
        .map_err(|e| UpdateError::Http(e.to_string()))?;
    let expected_hash = parse_sha256sums(&sums_txt, &release.asset_name).ok_or_else(|| {
        UpdateError::MissingChecksums(format!("{} ({})", release.tag_name, release.asset_name))
    })?;

    let resp = client
        .get(&release.asset_download_url)
        .send()
        .await
        .map_err(|e| UpdateError::Http(e.to_string()))?;
    if !resp.status().is_success() {
        return Err(UpdateError::Http(format!(
            "Download HTTP {}",
            resp.status()
        )));
    }
    if let Some(len) = resp.content_length()
        && len > MAX_DOWNLOAD_BYTES
    {
        return Err(UpdateError::AssetTooLarge {
            actual: len,
            limit: MAX_DOWNLOAD_BYTES,
        });
    }

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| UpdateError::Http(e.to_string()))?;
    let actual_len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    if actual_len > MAX_DOWNLOAD_BYTES {
        return Err(UpdateError::AssetTooLarge {
            actual: actual_len,
            limit: MAX_DOWNLOAD_BYTES,
        });
    }

    let actual_hash = compute_sha256_hex(&bytes);
    if actual_hash != expected_hash {
        return Err(UpdateError::ChecksumMismatch {
            file: release.asset_name.clone(),
            expected: expected_hash,
            actual: actual_hash,
        });
    }

    std::fs::create_dir_all(dest_dir).map_err(|e| UpdateError::Io {
        path: dest_dir.display().to_string(),
        detail: e.to_string(),
    })?;
    let raw_leaf = release
        .asset_name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("nototasks-update.bin");
    let safe_leaf: String = raw_leaf
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let leaf_name = if safe_leaf.is_empty() || safe_leaf.starts_with('.') {
        "nototasks-update.bin".to_string()
    } else {
        safe_leaf
    };
    let file_path = dest_dir.join(leaf_name);
    let tmp_path = dest_dir.join(format!(".tmp-{}.part", uuid::Uuid::new_v4().simple()));
    std::fs::write(&tmp_path, &bytes).map_err(|e| UpdateError::Io {
        path: tmp_path.display().to_string(),
        detail: e.to_string(),
    })?;
    if let Err(err) = std::fs::rename(&tmp_path, &file_path) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(UpdateError::Io {
            path: file_path.display().to_string(),
            detail: err.to_string(),
        });
    }

    Ok(StagedUpdate {
        file_path,
        kind: release.asset_kind,
        version: release.version.to_string(),
        sha256_verified: true,
    })
}

/// Downloads `release`'s Windows asset to a temporary staging folder and enforces mandatory
/// SHA-256 verification against the release's `SHA256SUMS.txt` (fail-closed).
///
/// # Errors
/// Returns [`UpdateError`] on untrusted URL, missing checksums, download failure, size limit,
/// checksum mismatch, or I/O error.
pub async fn download_and_stage_update_async(
    release: &ReleaseInfo,
    current_version: &str,
) -> Result<StagedUpdate, UpdateError> {
    let safe_tag: String = release
        .tag_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let stage_dir = std::env::temp_dir().join(format!("nototasks-update-{safe_tag}"));
    download_and_verify_update_to_dir_async(release, current_version, &stage_dir).await
}

/// Blocking wrapper for [`download_and_stage_update_async`].
///
/// # Errors
/// Propagates [`UpdateError`] from the async download/verify pipeline.
pub fn download_and_stage_update_blocking(
    release: &ReleaseInfo,
    current_version: &str,
) -> Result<StagedUpdate, UpdateError> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| UpdateError::Http(e.to_string()))?;
    rt.block_on(download_and_stage_update_async(release, current_version))
}

/// Launches the staged update (either the NSIS setup executable or a detached PowerShell
/// swap-and-relaunch script for portable ZIP releases) and stops the companion reminder daemon.
///
/// The caller should exit `nototasks-d2d.exe` immediately after this returns `Ok(())`.
///
/// # Errors
/// Returns [`UpdateError::Io`] if writing the helper script or spawning the updater process fails.
pub fn launch_staged_update(
    staged: &StagedUpdate,
    current_exe: &Path,
    current_pid: u32,
) -> Result<(), UpdateError> {
    notoplus_platform::signal_stop_reminder_daemon();
    match staged.kind {
        ReleaseAssetKind::SetupExe => {
            std::process::Command::new(&staged.file_path)
                .spawn()
                .map_err(|e| UpdateError::Io {
                    path: staged.file_path.display().to_string(),
                    detail: e.to_string(),
                })?;
            Ok(())
        }
        ReleaseAssetKind::PortableZip => launch_portable_zip_swap(staged, current_exe, current_pid),
        ReleaseAssetKind::AndroidApk => Err(UpdateError::Io {
            path: staged.file_path.display().to_string(),
            detail: "Android APK installation must be launched via Android FileProvider"
                .to_string(),
        }),
    }
}

fn ps_single_quote(path: &Path) -> String {
    path.to_string_lossy().replace('\'', "''")
}

fn launch_portable_zip_swap(
    staged: &StagedUpdate,
    current_exe: &Path,
    current_pid: u32,
) -> Result<(), UpdateError> {
    let install_dir = current_exe.parent().ok_or_else(|| UpdateError::Io {
        path: current_exe.display().to_string(),
        detail: "Cannot resolve executable parent directory".to_string(),
    })?;
    let stage_dir = staged.file_path.parent().unwrap_or_else(|| Path::new("."));
    let extract_dir = stage_dir.join("extracted");
    let script_path = stage_dir.join("apply-nototasks-update.ps1");

    let script = format!(
        r"$ErrorActionPreference = 'Stop'
$targetPid = {current_pid}
$zipPath = '{zip}'
$extractDir = '{extract}'
$installDir = '{install}'
$exePath = '{exe}'

for ($i = 0; $i -lt 80; $i++) {{
    if (-not (Get-Process -Id $targetPid -ErrorAction SilentlyContinue)) {{ break }}
    Start-Sleep -Milliseconds 250
}}
Stop-Process -Name 'notoplus-widget','notoplus-reminder-daemon' -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 350

if (Test-Path $extractDir) {{ Remove-Item -Recurse -Force $extractDir }}
Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::ExtractToDirectory($zipPath, $extractDir)

$backupExe = $exePath + '.old'
if (Test-Path $backupExe) {{ Remove-Item -Force $backupExe -ErrorAction SilentlyContinue }}
if (Test-Path $exePath) {{ Move-Item -Force $exePath $backupExe }}

try {{
    Get-ChildItem -Path $extractDir -File | ForEach-Object {{
        Copy-Item -Force $_.FullName (Join-Path $installDir $_.Name)
    }}
}} catch {{
    if ((Test-Path $backupExe) -and (-not (Test-Path $exePath))) {{
        Move-Item -Force $backupExe $exePath
    }}
    throw
}}

Start-Process -FilePath $exePath -WorkingDirectory $installDir
Remove-Item -Recurse -Force $extractDir -ErrorAction SilentlyContinue
Remove-Item -Force $zipPath -ErrorAction SilentlyContinue
",
        zip = ps_single_quote(&staged.file_path),
        extract = ps_single_quote(&extract_dir),
        install = ps_single_quote(install_dir),
        exe = ps_single_quote(current_exe),
    );

    std::fs::write(&script_path, script.as_bytes()).map_err(|e| UpdateError::Io {
        path: script_path.display().to_string(),
        detail: e.to_string(),
    })?;

    notoplus_platform::spawn_hidden_powershell_script(&script_path).map_err(|e| UpdateError::Io {
        path: script_path.display().to_string(),
        detail: e.to_string(),
    })
}
