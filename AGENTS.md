# NotoTasks Workspace Engineering Charter

NotoTasks is a standalone Cargo + Gradle monorepo for Tasks, Habits, Calendar/Gantt, Pomodoro, Desktop Widget, Headless Reminder Daemon, and Android (`crates/notoplus-*`, `apps/tasks-desktop`, `apps/widget-rust`, `apps/reminder-daemon`, `apps/mobile-android`) governed by strict architectural separation, Single Source of Truth (SSOT), pure domain logic, and a unified Design System UI component contract.

All detailed always-on rules live in `.agents/rules/`.

## Core Principles

1. **Thống nhất (Consistency)**: All UI, tokens, naming, and user-facing copy come from centralized registries (`:core-ui`, `crates/notoplus-ui`, `crates/notoplus-domain/src/i18n.rs`).
2. **Minh bạch (Transparency)**: Zero silent error swallowing, explicit `#[expect(..., reason = "...")]` over `#[allow]`, and scoped `TODO(scope): ...` comments.
3. **Tách bạch (Separation of Concerns)**: Unidirectional dependencies only:
   - `crates/notoplus-{platform,domain,storage,auth,sync,mobile-ffi,ui}` -> pure Rust shared workspace crates (Win32 isolated strictly in `notoplus-platform`; UniFFI Android bridge in `notoplus-mobile-ffi`).
   - `apps/tasks-desktop` -> pure Rust GPUI Tasks & Habits desktop app (`%LOCALAPPDATA%\NotoTasks`, pCloud `/tasks/`, optional Google Tasks 2-way sync).
   - `apps/widget-rust` -> pure Rust Slint native desktop widget reusing `crates/notoplus-*`.
   - `apps/reminder-daemon` -> headless lightweight Windows background reminder & alarm daemon.
   - `apps/mobile-android` -> native Kotlin Jetpack Compose + Rust UniFFI Gradle multi-module project (`:app-nototasks`, sharing `:core-rust`, `:core-ui`, `:core-auth`, `:feature-alarm`, `:feature-widget`, `:feature-tasks`).
4. **Duy nhất, không chồng chéo (Single Source of Truth)**: Never reimplement ID generation, date/lunar normalization, recurrence logic, habit streak math, pickers, modals, or empty states in feature files.
5. **UI thống nhất, không sinh UI tuỳ tiện**: Every screen and feature component MUST compose UI strictly from centralized UI bricks (`crates/notoplus-ui`, `ui/theme.slint`, `:core-ui`) and semantic theme tokens.

- **Rust (`crates/notoplus-*`, `apps/tasks-desktop`, `apps/widget-rust`, `apps/reminder-daemon`)**: Follow [04-rust-standards.md](.agents/rules/04-rust-standards.md).
- **Android (`apps/mobile-android`, `crates/notoplus-mobile-ffi`)**: Follow [05-android-kotlin-uniffi.md](.agents/rules/05-android-kotlin-uniffi.md).

## Mandatory Verification Commands

Before considering any task complete, run from `E:\NotoTasks`:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

And whenever Android / FFI files are modified:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/verify-mobile-android.ps1 -SkipReleaseApk
```
