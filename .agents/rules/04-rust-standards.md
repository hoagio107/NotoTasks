# Rust Engineering Standards (Adapted from Koimsurai/Arke)

All Rust crates in this workspace (`crates/notoplus-*`, `apps/tasks-desktop-d2d`, `apps/widget-rust`, `apps/reminder-daemon`, `apps/tasks-desktop`) MUST follow these rules adapted from [Koimsurai/Arke](https://github.com/Koimsurai/Arke).

## 1. Compiler, Clippy & Formatting Discipline

1. **Workspace Lints (`Cargo.toml` + `[lints] workspace = true`)**:
   - **Rust**: `unsafe_op_in_unsafe_fn = "deny"`, `unused_must_use = "deny"`, `unreachable_pub = "warn"`, `trivial_numeric_casts = "warn"`, `unused_lifetimes = "warn"`, `redundant_lifetimes = "warn"`, `unit_bindings = "warn"`.
   - **Clippy**: `all = "warn"`, `pedantic = "warn"`, plus nursery cherry-picks: `or_fun_call`, `significant_drop_in_scrutinee`, `significant_drop_tightening`, `redundant_clone`, `clone_on_ref_ptr`, `use_self`.
   - **Hard Errors (`deny`)**:
     - `todo`, `unimplemented`, `dbg_macro`, `print_stdout`, `print_stderr` (use `log` instead of `println!`/`dbg!`; CLI tools excluded only with local `#[expect]`).
     - `missing_safety_doc`, `undocumented_unsafe_blocks`, `multiple_unsafe_ops_per_block` (exactly **one** `unsafe` operation per `unsafe { ... }` block, always preceded by `// SAFETY: ...`).
     - `mod_module_files` (modules MUST be `foo.rs` beside `foo/`, NEVER `foo/mod.rs` and NEVER `#[path = ...]`).
     - `arc_with_non_send_sync`.
   - **Strict Warnings (treated as errors via `cargo clippy -- -D warnings`)**:
     - `unwrap_used`, `expect_used`, `unwrap_in_result`, `map_err_ignore`, `panic`, `unused_result_ok` (propagate `Result` with typed errors; never silently drop errors with `.ok();`).
     - `allow_attributes` and `allow_attributes_without_reason` — ALWAYS use `#[expect(lint, reason = "...")]`, NEVER `#[allow(...)]`, so stale suppressions are caught automatically.
     - `mutex_atomic`, `mutex_integer`, `large_futures`, `result_large_err`, `large_stack_arrays`, `large_enum_variant`, `inefficient_to_string`.
2. **No Poisoning Locks (`clippy.toml`)**:
   - Configure `too-many-arguments-threshold = 8`.
   - Disallow `std::sync::{Mutex, RwLock, Condvar}` via `disallowed-types` in favor of `parking_lot::{Mutex, RwLock, Condvar}`.
3. **Formatting (`rustfmt.toml`)**:
   - `edition = "2024"`, `max_width = 100`, `tab_spaces = 4`, `newline_style = "Unix"`, `reorder_imports = true`, `reorder_modules = true`, `use_field_init_shorthand = true`, `use_try_shorthand = true`.
4. **Profiles & Static CRT (`.cargo/config.toml` & `Cargo.toml`)**:
   - `[target.'cfg(all(windows, target_env = "msvc"))']` enables `-C target-feature=+crt-static` so standalone binaries run cleanly without requiring external VC++ Redistributable installs.
   - `[profile.dev]` uses `debug = "line-tables-only"` and `[profile.dev.package."*"]` uses `opt-level = 2` for snappy UI rendering.
   - `[profile.release]` uses `lto = "fat"`, `codegen-units = 1`, `opt-level = 3`, `strip = "debuginfo"` (keep `panic = "unwind"` so UniFFI catches Rust panics cleanly and a worker panic does not abort the host process).

## 2. Layer Separation, Platform Isolation & Shared Helpers

1. **Strict OS / Platform Boundary**:
   - Only `crates/notoplus-platform/` and the Direct2D rendering backend (`crates/notoplus-d2d/src/backend/`) may import `windows::` / `windows_core::` crates or call raw Win32/D2D/DComp/DWrite/Registry/DWM/Tray APIs (mechanically enforced by `windows_api_is_isolated_to_platform_crate`).
   - Domain, storage, auth, sync, and UI view modules MUST interact with the OS strictly through neutral facades/traits exposed by `notoplus-platform` or `notoplus-d2d`.
   - Never duplicate UTF-16 NUL-terminated string conversion (`wide()`): reuse `notoplus_platform::wide` (enforced by `single_wide_helper_definition_in_workspace`).
2. **Error Handling & Zero Corrupt-Snapshot Overwrite**:
   - Domain, storage, auth, sync, and platform layers MUST return typed errors built with `thiserror`; binaries/CLI tools may use `anyhow` at the top boundary.
   - NEVER swallow `load_tasks_snapshot` errors with `.unwrap_or_default()` (mechanically enforced by `workspace_forbids_swallowing_tasks_snapshot_load_errors`) — fail closed so corrupt JSON on disk is never overwritten with an empty snapshot.
3. **Zero Blocking on the UI Thread**:
   - File reads/writes, `notify` directory watching, JSON serialization, cloud HTTP sync, and Registry writes MUST run on named background threads or the shared Tokio runtime (`SerializedTasksWriter` / `workers.rs`) and communicate via channels/events tagged with `vault_generation`.
4. **Zero Hardcoded Third-Party Vendor Names**:
   - Never write workarounds targeting a named third-party sync client; use generic, standards-based file locking and atomic write-rename semantics.

## 3. UI Design Tokens, i18n & Testing Discipline

1. **Centralized Design System (`crates/notoplus-d2d` & legacy `crates/notoplus-ui`)**:
   - Keep all colors (Light/Dark + Wallpaper/Acrylic/Solid palettes), spacing, radii, typography, and motion tokens in ONE centralized theme module (`crates/notoplus-d2d/src/theme.rs`).
   - Express disabled/hover/pressed/selected states with explicit semantic theme color tokens — never fake states using arbitrary opacity under glass/acrylic transparency.
2. **Root-Cause Rust Fixes (3-Layer Meta-Cognition)**:
   - When resolving borrow/lifetime/`Send`/`Sync` errors, trace from mechanics up to ownership & data-flow design (`rust-skills`) instead of papering over errors with blind `.clone()`, `Arc<Mutex<_>>`, or `.unwrap()`.
3. **Localization & Copy**:
   - Support Vietnamese (`vi`) and English (`en`) cleanly through centralized translation keys (`crates/notoplus-domain/src/i18n.rs`); keep code comments, logs, and unit test names in clear English.
   - Recoverable actions act immediately (with undo/feedback); destructive actions (permanent delete, shared-PC cache wipe) confirm clearly with explicit action verbs.
4. **Lossless JSON Persistence & Safe Testing**:
   - Shared files like `tasks.json` MUST preserve unknown fields via `#[serde(flatten)]` (`BTreeMap<String, serde_json::Value>`) and write atomically (temp file + rename with retry).
   - Multi-process preferences (`tasks_desktop_prefs.json`) MUST be saved via `save_desktop_prefs_three_way_locked_hlc` (never unlocked `save_desktop_prefs`).
   - Unit and integration tests MUST NEVER read or write real user `%LOCALAPPDATA%` / `%APPDATA%` / Vault paths; always use `tempfile::tempdir()` or trait-injected fake storage.
   - Maintain `crates/notoplus-domain/src/unit_tests/source_checks.rs` enforcing all architectural, security, BYOD isolation, and i18n invariants mechanically.

## 4. Mandatory Rust Verification Commands

Before considering any Rust change complete, run:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
