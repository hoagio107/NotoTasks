# NotoTasks Workspace Engineering Charter

NotoTasks is a standalone Cargo + Gradle monorepo for Tasks, Habits, Calendar/Gantt, Pomodoro, Desktop Widget, Headless Reminder Daemon, and Android (`crates/notoplus-*`, `apps/tasks-desktop-d2d`, `apps/widget-rust`, `apps/reminder-daemon`, `apps/mobile-android`) governed by strict architectural separation, Single Source of Truth (SSOT), per-account BYOD vault isolation, pure domain logic, and a unified Design System UI component contract.

All detailed always-on rules live in `.agents/rules/`.

## Core Principles

1. **Thống nhất (Consistency)**: All UI, tokens, naming, and user-facing copy come from centralized registries (`crates/notoplus-d2d`, `:core-ui`, `crates/notoplus-domain/src/i18n.rs`).
2. **Minh bạch (Transparency)**: Zero silent error swallowing, explicit `#[expect(..., reason = "...")]` over `#[allow]`, and scoped `TODO(scope): ...` comments.
3. **Tách bạch (Separation of Concerns)**: Unidirectional dependencies only:
   - `crates/notoplus-{platform,domain,storage,auth,sync,d2d,mobile-ffi}` -> pure Rust shared workspace crates (Win32 isolated strictly in `notoplus-platform` and `notoplus-d2d/src/backend`; UniFFI Android bridge in `notoplus-mobile-ffi`).
   - `apps/tasks-desktop-d2d` -> primary Direct2D frosted-glass Tasks, Habits, Calendar, Matrix, Gantt & Pomodoro desktop app (`%LOCALAPPDATA%\NotoTasks\vaults\*`, Google Drive or pCloud `nototasks_data.json`, optional independent Google Tasks 2-way sync).
   - `apps/widget-rust` -> Direct2D native desktop widget reusing `crates/notoplus-d2d` + `crates/notoplus-*`.
   - `apps/reminder-daemon` -> headless lightweight Windows background reminder & alarm daemon.
   - `apps/mobile-android` -> native Kotlin Jetpack Compose + Rust UniFFI Gradle multi-module project (`:app-nototasks`, sharing `:core-rust`, `:core-ui`, `:core-auth`, `:feature-alarm`, `:feature-widget`, `:feature-tasks`).
4. **Duy nhất, không chồng chéo (Single Source of Truth)**: Never reimplement ID generation, date/lunar normalization, recurrence logic, habit streak math, vault fallback resolution, pickers, modals, or empty states in feature files.
5. **UI thống nhất, không sinh UI tuỳ tiện**: Every screen and feature component MUST compose UI strictly from centralized UI bricks (`crates/notoplus-d2d`, `:core-ui`) and semantic theme tokens.

- **Rust (`crates/notoplus-*`, `apps/tasks-desktop-d2d`, `apps/widget-rust`, `apps/reminder-daemon`)**: Follow [04-rust-standards.md](.agents/rules/04-rust-standards.md).
- **Android (`apps/mobile-android`, `crates/notoplus-mobile-ffi`)**: Follow [05-android-kotlin-uniffi.md](.agents/rules/05-android-kotlin-uniffi.md).
- **BYOD Vault Isolation & Anti-Vibe Testing**: Follow [06-byod-vault-isolation-and-testing.md](.agents/rules/06-byod-vault-isolation-and-testing.md).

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

<!-- REM_GRAPH_START -->
## RemGraph

In an indexed repository, use RemGraph MCP tools first — their `initialize` instructions cover daily lookup, flows, and batch reading (start directly with your lookup; do not spend Turn 1 on status). Use `rg -F -- 'OldName'` for exact literal text, strings, comments, or unindexed files (such as `.prisma`/`.sql`).

If an MCP tool is deferred, load it by name via tool search. When MCP is unavailable, use the CLI (`-p .` for research commands, positional `.` for lifecycle):
- Research: `rem-graph search "<symbol>" -p .`, `rem-graph explore "<question>" -p .`, `rem-graph node "fileA#SymA" "fileB#SymB" -p .` (`--symbols-only` for Markdown/large-file maps).
- Health/recovery (CLI-only sessions, errors, or stale banners only): `rem-graph status .` (run `rem-graph <command> --help` on flag errors).

Do not create, rebuild, or drop `.rem-graph/` unless the user asks or `status` explicitly requires it.
<!-- REM_GRAPH_END -->
