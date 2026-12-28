use crate::updater::{
    ReleaseAssetKind, SemVer, UpdateCheckOutcome, UpdateError, compute_sha256_hex,
    is_trusted_github_url, parse_github_release_json, parse_sha256sums, validate_github_repo,
};

#[test]
fn semver_parsing_and_ordering_handles_v_prefix_and_prereleases() {
    let v200 = SemVer::parse("v2.0.0");
    let v201 = SemVer::parse("2.0.1");
    let v210_beta = SemVer::parse("v2.1.0-beta.2");
    let v210_rc = SemVer::parse("v2.1.0-rc.1");
    let v210 = SemVer::parse("2.1.0");
    assert!(v200.is_ok() && v201.is_ok() && v210_beta.is_ok() && v210_rc.is_ok() && v210.is_ok());

    if let (Ok(a), Ok(b), Ok(c), Ok(d), Ok(e)) = (v200, v201, v210_beta, v210_rc, v210) {
        assert!(a < b);
        assert!(b < c);
        assert!(c < d);
        assert!(d < e);
        assert_eq!(e.to_string(), "2.1.0");
        assert_eq!(c.to_string(), "2.1.0-beta.2");
    }

    assert!(SemVer::parse("not-a-version").is_err());
    assert!(SemVer::parse("2.0").is_err());
    assert!(SemVer::parse("2.0.0.1").is_err());
}

#[test]
fn validate_github_repo_accepts_slugs_and_urls_and_rejects_injection() {
    assert_eq!(
        validate_github_repo("hoagio107/NotoTasks").ok().as_deref(),
        Some("hoagio107/NotoTasks")
    );
    assert_eq!(
        validate_github_repo("https://github.com/hoagio107/NotoTasks.git/")
            .ok()
            .as_deref(),
        Some("hoagio107/NotoTasks")
    );
    assert!(validate_github_repo("").is_err());
    assert!(validate_github_repo("only-owner").is_err());
    assert!(validate_github_repo("../evil/repo").is_err());
    assert!(validate_github_repo("owner/repo?foo=bar").is_err());
    assert!(validate_github_repo("owner/repo/extra").is_err());
}

#[test]
fn trusted_github_url_check_blocks_http_and_foreign_hosts() {
    assert!(is_trusted_github_url(
        "https://github.com/hoagio107/NotoTasks/releases/download/v2.1.0/NotoTasks-Rust-v2.1.0-win64-portable.zip"
    ));
    assert!(is_trusted_github_url(
        "https://objects.githubusercontent.com/github-production-release-asset/123"
    ));
    assert!(!is_trusted_github_url(
        "http://github.com/hoagio107/NotoTasks/releases/download/v2.1.0/a.zip"
    ));
    assert!(!is_trusted_github_url(
        "https://evil.example.com/github.com/a.zip"
    ));
}

#[test]
fn parse_github_release_json_selects_portable_or_setup_and_detects_up_to_date() {
    let payload = r###"{
      "tag_name": "v2.1.0",
      "html_url": "https://github.com/hoagio107/NotoTasks/releases/tag/v2.1.0",
      "body": "## Changes\n- Faster sync\n- Fixed calendar",
      "published_at": "2026-12-28T10:00:00Z",
      "draft": false,
      "assets": [
        {
          "name": "NotoTasks-Rust-v2.1.0-win64-portable.zip",
          "browser_download_url": "https://github.com/hoagio107/NotoTasks/releases/download/v2.1.0/NotoTasks-Rust-v2.1.0-win64-portable.zip",
          "size": 12345678
        },
        {
          "name": "NotoTasks-Rust-v2.1.0-setup.exe",
          "browser_download_url": "https://github.com/hoagio107/NotoTasks/releases/download/v2.1.0/NotoTasks-Rust-v2.1.0-setup.exe",
          "size": 9876543
        },
        {
          "name": "SHA256SUMS.txt",
          "browser_download_url": "https://github.com/hoagio107/NotoTasks/releases/download/v2.1.0/SHA256SUMS.txt",
          "size": 256
        }
      ]
    }"###;

    // Portable preference selects portable ZIP
    let res_portable = parse_github_release_json(payload, "2.0.0", false);
    assert!(matches!(res_portable, Ok(UpdateCheckOutcome::Available(_))));
    if let Ok(UpdateCheckOutcome::Available(info)) = res_portable {
        assert_eq!(info.asset_kind, ReleaseAssetKind::PortableZip);
        assert_eq!(info.asset_name, "NotoTasks-Rust-v2.1.0-win64-portable.zip");
        assert!(info.checksums_url.ends_with("SHA256SUMS.txt"));
    }

    // NSIS preference selects setup EXE
    let res_setup = parse_github_release_json(payload, "2.0.0", true);
    assert!(matches!(res_setup, Ok(UpdateCheckOutcome::Available(_))));
    if let Ok(UpdateCheckOutcome::Available(info)) = res_setup {
        assert_eq!(info.asset_kind, ReleaseAssetKind::SetupExe);
        assert_eq!(info.asset_name, "NotoTasks-Rust-v2.1.0-setup.exe");
    }

    // Same or newer current version reports UpToDate
    let up_to_date = parse_github_release_json(payload, "2.1.0", false);
    assert!(matches!(
        up_to_date,
        Ok(UpdateCheckOutcome::UpToDate { .. })
    ));

    // Untrusted download URL is rejected
    let evil = payload.replace("https://github.com/hoagio107/NotoTasks/releases/download/v2.1.0/NotoTasks-Rust-v2.1.0-win64-portable.zip", "https://attacker.example/bad.zip");
    assert!(matches!(
        parse_github_release_json(&evil, "2.0.0", false),
        Err(UpdateError::UntrustedUrl(_))
    ));

    // Missing SHA256SUMS.txt fails closed with MissingChecksums
    let no_sums = payload.replace("SHA256SUMS.txt", "OTHER_FILE.txt");
    assert!(matches!(
        parse_github_release_json(&no_sums, "2.0.0", false),
        Err(UpdateError::MissingChecksums(_))
    ));
}

#[test]
fn sha256_sums_parser_and_digest_verification_catch_tampering() {
    let data = b"nototasks-release-binary-payload";
    let expected = compute_sha256_hex(data);
    let sums = format!(
        "# NotoTasks checksums\n{expected}  NotoTasks-Rust-v2.1.0-win64-portable.zip\n\
         0000000000000000000000000000000000000000000000000000000000000000  other.exe\n"
    );

    let found = parse_sha256sums(&sums, "NotoTasks-Rust-v2.1.0-win64-portable.zip");
    assert_eq!(found.as_deref(), Some(expected.as_str()));
    assert_eq!(parse_sha256sums(&sums, "missing.zip"), None);

    let tampered = compute_sha256_hex(b"nototasks-release-binary-payloae");
    assert_ne!(tampered, expected);
}

#[test]
fn android_release_parser_selects_matching_abi_apk_and_requires_checksums() {
    use crate::updater::{
        ReleaseAssetKind, UpdateCheckOutcome, UpdateError, parse_github_android_release_json,
    };

    let json = r#"{
        "tag_name": "v2.2.0",
        "html_url": "https://github.com/hoagio107/NotoTasks/releases/tag/v2.2.0",
        "body": "Android performance & updater",
        "published_at": "2026-12-28T10:00:00Z",
        "draft": false,
        "assets": [
            {
                "name": "NotoTasks-Rust-v2.2.0-setup.exe",
                "browser_download_url": "https://github.com/hoagio107/NotoTasks/releases/download/v2.2.0/NotoTasks-Rust-v2.2.0-setup.exe",
                "size": 4500000
            },
            {
                "name": "NotoTasks-Android-v2.2.0-x86_64.apk",
                "browser_download_url": "https://github.com/hoagio107/NotoTasks/releases/download/v2.2.0/NotoTasks-Android-v2.2.0-x86_64.apk",
                "size": 7100000
            },
            {
                "name": "NotoTasks-Android-v2.2.0-arm64-v8a.apk",
                "browser_download_url": "https://github.com/hoagio107/NotoTasks/releases/download/v2.2.0/NotoTasks-Android-v2.2.0-arm64-v8a.apk",
                "size": 6720000
            },
            {
                "name": "SHA256SUMS.txt",
                "browser_download_url": "https://github.com/hoagio107/NotoTasks/releases/download/v2.2.0/SHA256SUMS.txt",
                "size": 512
            }
        ]
    }"#;

    let res = parse_github_android_release_json(json, "2.1.1", "arm64-v8a");
    assert!(matches!(res, Ok(UpdateCheckOutcome::Available(_))));
    if let Ok(UpdateCheckOutcome::Available(info)) = res {
        assert_eq!(info.asset_name, "NotoTasks-Android-v2.2.0-arm64-v8a.apk");
        assert_eq!(info.asset_kind, ReleaseAssetKind::AndroidApk);
        assert_eq!(info.version.to_string(), "2.2.0");
    }

    let up_to_date = parse_github_android_release_json(json, "2.2.0", "arm64-v8a");
    assert!(matches!(
        up_to_date,
        Ok(UpdateCheckOutcome::UpToDate { .. })
    ));

    // Rejects mismatched ABI when only x86_64 exists and arm64-v8a is requested.
    let wrong_abi_json = r#"{
        "tag_name": "v2.2.0",
        "html_url": "https://github.com/hoagio107/NotoTasks/releases/tag/v2.2.0",
        "assets": [
            {
                "name": "NotoTasks-Android-v2.2.0-x86_64.apk",
                "browser_download_url": "https://github.com/hoagio107/NotoTasks/releases/download/v2.2.0/NotoTasks-Android-v2.2.0-x86_64.apk",
                "size": 7100000
            },
            {
                "name": "SHA256SUMS.txt",
                "browser_download_url": "https://github.com/hoagio107/NotoTasks/releases/download/v2.2.0/SHA256SUMS.txt",
                "size": 512
            }
        ]
    }"#;
    assert!(matches!(
        parse_github_android_release_json(wrong_abi_json, "2.1.1", "arm64-v8a"),
        Err(UpdateError::NoCompatibleAsset(_))
    ));
}
