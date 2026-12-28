# Architecture, Layer Separation & Single Source of Truth (SSOT)

## 1. Strict Unidirectional Dependency Graph

Never bypass or invert layer boundaries across the Rust workspace and native Android Gradle modules:

1. **OS & Platform Boundary (`crates/notoplus-platform`)**
   - Sole owner of Win32/OS APIs (Credential Manager, Registry, tray icon, DWM backdrop/acrylic, file locking, single `wide()` UTF-16 helper).
   - FORBIDDEN: leaking `windows::` or `windows_core::` imports outside `crates/notoplus-platform/` and the Direct2D rendering backend (`crates/notoplus-d2d/src/backend/`).
2. **Pure Task, Habit & Calendar Domain (`crates/notoplus-domain`)**
   - Contains canonical models (`TaskRecord`, `ProjectRecord`, `HabitRecord`, `FocusSessionRecord`, `TasksFileSnapshot`, `TombstonesRecord`), recurrence engine, Vietnamese Lunar calendar, NLP quick-add parser, Eisenhower Matrix / Statistics analytics, bilingual `i18n.rs`, and workspace `source_checks.rs`.
   - Pure Rust with zero OS/UI/network coupling.
3. **Persistence, Multi-Account Vault Isolation & Manifests (`crates/notoplus-storage`)**
   - Owns atomic `tasks.json` persistence, HLC 3-way locked `tasks_desktop_prefs.json`, per-account isolated vaults (`vaults/{local,google_<sha256_16>,pcloud_<uid>}`), crash-safe `PendingOnboardingMarker`, rotating pre-sync backups, `resolve_nototasks_fallback_vault_dir`, and the sole `ActiveWorkspaceManifest` writer (`manifest.rs`).
4. **Authentication & Keyring Sessions (`crates/notoplus-auth`)**
   - Owns Google OAuth2 PKCE (`drive.file` + optional `tasks`) and pCloud OAuth2 Token Flow (zero `client_secret`, UID-isolated keyring slots `uid:<uid>`, strict CSRF state verification).
5. **Two-Phase Cloud Sync & Updater (`crates/notoplus-sync`)**
   - Owns Google Drive & pCloud two-way snapshot sync (`nototasks_data.json` with CAS revision retry), optional independent Google Tasks 2-way bridge, `SyncSingleFlight`/`DirtyTracker`/`AutoSyncRuntimeState`, and GitHub Release updater.
6. **Direct2D Frosted-Glass UI Engine (`crates/notoplus-d2d`)**
   - Clean Direct2D + DirectComposition + DirectWrite frosted-glass primitives, wallpaper-derived accent palette, Segoe Fluent Icons, spring animations, and IME-safe text editing shared by `apps/tasks-desktop-d2d` and `apps/widget-rust`.
   - *(Note: `crates/notoplus-ui` and `apps/tasks-desktop` are the legacy GPUI reference app kept compiling during transition.)*
7. **Desktop Binaries & Companion Interop**
   - `apps/tasks-desktop-d2d`: primary Direct2D Windows Tasks, Habits, Calendar, Matrix, Gantt, Pomodoro & Settings desktop app.
   - `apps/widget-rust`: Direct2D native Windows desktop widget reusing `crates/notoplus-d2d` + `crates/notoplus-*`.
   - `apps/reminder-daemon`: headless lightweight Windows background reminder & alarm daemon.
8. **Rust Mobile FFI (`crates/notoplus-mobile-ffi`) & Native Android (`apps/mobile-android`)**
   - Governed by `05-android-kotlin-uniffi.md`: `:core-rust` -> `:core-ui` / `:core-auth` -> `:feature-alarm` / `:feature-widget` -> `:feature-tasks` -> `:app-nototasks`.
   - `:core-ui` remains pure Jetpack Compose UI without FFI or auth coupling.

## 2. Single Source of Truth (Zero Overlap Policy)

Before writing a new helper, constant, or persistence path, inspect existing canonical owners:

- **ID Generation**: Only `uuid::Uuid` / deterministic `rec:<series>:<YYYY-MM-DD>` helpers in `crates/notoplus-domain`.
- **Date Normalization & Lunar Math**: Only `crates/notoplus-domain` (`local_ms_to_naive_date`, `naive_date_to_local_midnight_ms`, lunar helpers) in Rust and `TaskDateHelpers.localMidnightMs` in Android Kotlin. Never compare UTC strings against local calendar dates.
- **Vault Path Resolution**: Only `vault_dir_for_profile`, `resolve_nototasks_fallback_vault_dir`, and `recover_stale_workspace_tasks_path` in `crates/notoplus-storage`. Never hardcode `<data_dir>/vault` fallback paths in apps or daemons.
- **Constants, Reminder Offsets & Tokens**: Keep repeat presets, signed reminder offsets (`-15` for timed, `+540` for all-day `09:00`), and color palettes in ONE canonical registry per platform (`crates/notoplus-domain`, `crates/notoplus-d2d`, `:core-ui`).
- **Side-Effect Mounts**: Global sync schedulers, watchers, and lifecycle observers mount ONCE at app startup (`MainActivity` / `TasksViewModel` / desktop shell root), never duplicated inside leaf views.
