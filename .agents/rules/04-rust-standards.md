# Rust Engineering Standards (Adapted from Koimsurai/Arke)

All Rust crates in this workspace (`crates/notoplus-*`, `apps/desktop-rust`, `apps/tasks-desktop`, `apps/widget-rust`) MUST follow these rules adapted from [Koimsurai/Arke](https://github.com/Koimsurai/Arke). (`legacy/desktop-tauri/src-tauri` is frozen and excluded from the active Rust workspace.)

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
   - `[profile.release]` uses `lto = "fat"`, `codegen-units = 1`, `opt-level = 3`, `strip = "debuginfo"` (keep unwinding panics so a background worker failure does not abort the whole process).

## 2. Layer Separation, Platform Isolation & Shared Helpers

1. **Strict OS / Platform Boundary (`platform/` layer)**:
   - Only `platform/` modules (behind `#[cfg(windows)]` where OS-specific) may import `windows::` / `windows_core::` crates or call raw Win32/Registry/DWM/Tray APIs.
   - Domain, storage, and UI orchestration modules MUST interact with the OS strictly through neutral facades/traits exposed by `platform`.
   - Never duplicate UTF-16 NUL-terminated string conversion (`wide()`): define ONE canonical helper (e.g., `platform::wide`) and reuse it everywhere.
2. **Error Handling**:
   - Domain, storage, and platform layers MUST return typed errors built with `thiserror`; binaries/CLI tools may use `anyhow` at the top boundary.
3. **Zero Blocking on the UI Thread**:
   - File reads/writes, `notify` directory watching, JSON serialization of large files, Registry writes, and IPC MUST run on named background threads (`spawn_thread(name, ...)`) or async workers and push updates back cleanly via channels/UI callbacks.
4. **Zero Hardcoded Third-Party Vendor Names**:
   - Never write fixes targeting a named third-party sync client or external app; implement generic, standards-based file locking/atomic-write behavior instead.

## 3. UI Design Tokens, i18n & Testing Discipline

1. **Centralized Design System (GPUI `crates/notoplus-ui` & Slint `ui/theme.slint`)**:
   - Keep all colors (Light/Dark palettes), spacing, radii, typography, and motion tokens in ONE centralized theme module (`crates/notoplus-ui/src/theme.rs` for GPUI, `ui/theme.slint` for Slint).
   - Build reusable buttons, icon buttons, checkboxes, switches, cards, popovers, and dialogs inside `crates/notoplus-ui/src/ui_kit/` or `ui/components/*.slint`; never duplicate ad-hoc control styles inside feature screens.
   - Express disabled/hover/pressed/selected states with explicit semantic theme color tokens — never fake states using opacity under Acrylic/Mica transparency.
2. **GPUI Runtime Safety & Async Executor Discipline**:
   - **Zero Duplicate Interactive Hooks**: GPUI `debug_assert!` panics in dev builds if `.hover(...)`, `.on_hover(...)`, `.tooltip(...)`, or `.on_drag(...)` is called twice on the same element (`hover style already set`). NEVER chain `.hover(...)` onto pre-hovered UI kit bricks (`noto_icon_btn_div`, `noto_danger_icon_btn_div`, `noto_btn_div`, `task_checkbox_div`); add a semantic variant inside `crates/notoplus-ui` instead (guarded by `gpui_ui_kit_callers_never_chain_duplicate_hover`).
   - **GPUI Executor vs Tokio**: Inside GPUI `cx.spawn(...)`, NEVER call `tokio::time::sleep` or Tokio reactor primitives directly (panics with `there is no reactor running`). Use `async_cx.background_executor().timer(...)` for UI timers/debounces, and isolate Tokio I/O on `shared_tokio_runtime()`.
   - **Floating Popovers**: Render popovers via `floating_popover_host` (`gpui::deferred` + `anchored` + `snap_to_window_with_margin` + `.occlude()` + `.on_mouse_down_out`), toggling triggers on `MouseButton::Left` `on_mouse_down` with `c.stop_propagation()`.
3. **Root-Cause Rust Fixes (3-Layer Meta-Cognition)**:
   - When resolving borrow/lifetime/`Send`/`Sync` errors, trace from mechanics up to ownership & data-flow design (`rust-skills`) instead of papering over errors with blind `.clone()`, `Arc<Mutex<_>>`, or `.unwrap()`.
4. **Localization & Copy**:
   - Support Vietnamese (`vi`) and English (`en`) cleanly through centralized translation keys; keep code comments, logs, and unit test names in clear English.
   - Recoverable actions act immediately (with undo/feedback); destructive actions (permanent delete) confirm clearly with explicit action verbs.
5. **Lossless JSON Persistence & Safe Testing**:
   - Shared files like `tasks.json` MUST preserve unknown fields via `#[serde(flatten)]` (`BTreeMap<String, serde_json::Value>`) and write atomically (temp file + rename with retry).
   - Unit and integration tests MUST NEVER read or write real user `%LOCALAPPDATA%` / `%APPDATA%` / Vault paths; always use `tempfile::tempdir()` (cleaned up on drop even on panic) or trait-injected fake storage.
   - Maintain a `source_checks` unit test suite enforcing layer boundaries (`windows::` isolation, no `#[path]`, no `mod.rs`, single `wide()`, theme tokens, i18n key parity).

## 4. Mandatory Rust Verification Commands

Before considering any Rust change complete, run:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
