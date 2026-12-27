use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

fn parse_dotenv_file(path: &Path) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Ok(raw) = fs::read_to_string(path) else {
        return map;
    };
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let body = trimmed.strip_prefix("export ").unwrap_or(trimmed).trim();
        let Some((key, raw_val)) = body.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let val = strip_quotes(raw_val.trim());
        if !key.is_empty() && !val.is_empty() {
            map.insert(key.to_string(), val.to_string());
        }
    }
    map
}

fn strip_quotes(val: &str) -> &str {
    if val.len() >= 2
        && ((val.starts_with('"') && val.ends_with('"'))
            || (val.starts_with('\'') && val.ends_with('\'')))
    {
        &val[1..val.len() - 1]
    } else {
        val
    }
}

fn read_process_env(keys: &[&str]) -> Option<String> {
    keys.iter()
        .find_map(|key| env::var(key).ok())
        .map(|val| val.trim().to_string())
        .filter(|val| !val.is_empty())
}

fn resolve_credential(keys: &[&str], env_files: &[HashMap<String, String>]) -> Option<String> {
    if let Some(val) = read_process_env(keys) {
        return Some(val);
    }
    for file_map in env_files {
        for key in keys {
            if let Some(val) = file_map.get(*key)
                && !val.is_empty()
            {
                return Some(val.clone());
            }
        }
    }
    None
}

fn candidate_env_paths(manifest_dir: &Path) -> Vec<PathBuf> {
    vec![
        manifest_dir.join(".env.local"),
        manifest_dir.join("../..").join(".env.local"),
        manifest_dir
            .join("../..")
            .join("legacy/desktop-tauri/.env.local"),
    ]
}

fn main() {
    let manifest_dir =
        env::var_os("CARGO_MANIFEST_DIR").map_or_else(|| PathBuf::from("."), PathBuf::from);
    let paths = candidate_env_paths(&manifest_dir);
    let mut out = std::io::stdout().lock();

    for path in &paths {
        let _ = writeln!(out, "cargo:rerun-if-changed={}", path.display());
    }
    for env_key in [
        "NOTOPLUS_GOOGLE_CLIENT_ID",
        "NOTOPLUS_GOOGLE_CLIENT_SECRET",
        "VITE_GOOGLE_DESKTOP_CLIENT_ID",
        "VITE_GOOGLE_DESKTOP_CLIENT_SECRET",
        "NOTOPLUS_PCLOUD_CLIENT_ID",
    ] {
        let _ = writeln!(out, "cargo:rerun-if-env-changed={env_key}");
    }

    let parsed_files: Vec<HashMap<String, String>> =
        paths.iter().map(|p| parse_dotenv_file(p)).collect();

    if let Some(client_id) = resolve_credential(
        &["NOTOPLUS_GOOGLE_CLIENT_ID", "VITE_GOOGLE_DESKTOP_CLIENT_ID"],
        &parsed_files,
    ) && !client_id.contains(['\r', '\n'])
    {
        let _ = writeln!(
            out,
            "cargo:rustc-env=NOTOPLUS_EMBEDDED_GOOGLE_CLIENT_ID={client_id}"
        );
    }

    if let Some(client_secret) = resolve_credential(
        &[
            "NOTOPLUS_GOOGLE_CLIENT_SECRET",
            "VITE_GOOGLE_DESKTOP_CLIENT_SECRET",
        ],
        &parsed_files,
    ) && !client_secret.contains(['\r', '\n'])
    {
        let _ = writeln!(
            out,
            "cargo:rustc-env=NOTOPLUS_EMBEDDED_GOOGLE_CLIENT_SECRET={client_secret}"
        );
    }

    // pCloud uses OAuth2 Token Flow (`response_type=token`): ONLY the public Client ID is used; never embed a pCloud secret.
    if let Some(pcloud_client_id) =
        resolve_credential(&["NOTOPLUS_PCLOUD_CLIENT_ID"], &parsed_files)
        && !pcloud_client_id.contains(['\r', '\n'])
    {
        let _ = writeln!(
            out,
            "cargo:rustc-env=NOTOPLUS_EMBEDDED_PCLOUD_CLIENT_ID={pcloud_client_id}"
        );
    }
}
