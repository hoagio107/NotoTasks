---
trigger: always_on
---

# Code Quality, Transparency & AI-Codegen Standards

## 1. Function, File & Complexity Budgets

- **Max File Length**: `<= 300` non-blank/non-comment lines across Android Kotlin (`android_kotlin_enforces_file_size_budget`). Split large pickers, modals, and ViewModels into cohesive subcomponents and internal delegates.
- **Complexity Caps**: Keep Rust functions within Clippy complexity and length caps (`cognitive_complexity`, `too_many_lines`, `too-many-arguments-threshold = 8` in `clippy.toml`). Use lookup tables and early returns instead of deeply nested `if/else` chains.
- **No Duplicated Logic**: Share pure domain helpers (`crates/notoplus-domain`), persistence/locking (`crates/notoplus-storage`), and UI bricks (`crates/notoplus-d2d`, `:core-ui`) instead of copy-pasting business rules across Desktop, Widget, Daemon, and Android.

## 2. Transparency & Error Handling

- **Explicit Error Handling**: Every `Result` / `runCatching` path MUST recover meaningfully, surface user-visible feedback, log via a centralized logger, or propagate typed domain errors (`thiserror`). Never silently swallow errors with `.ok();` or `unwrap_or_default()` on `load_tasks_snapshot`.
- **Strict Type & Concurrency Safety**:
  - Serialize async writes and state transitions explicitly (`SerializedTasksWriter`, `SyncSingleFlight`, `vault_generation` fencing) to prevent load/write race conditions.
  - Forbid `!!`, `GlobalScope`, `runBlocking`, `println(`, and `System.out` in Android Kotlin (`android_kotlin_forbids_unsafe_patterns`).
- **No Silent Rule Suppression**:
  - In Rust, NEVER use `#[allow(...)]`; always use `#[expect(..., reason = "...")]` so stale suppressions fail Clippy automatically.
  - In Kotlin, document every `@Suppress(...)` / `@SuppressLint(...)` with a clear justification.

## 3. Naming, Constants, i18n & AI-Codegen Predictability

- **Semantic Naming**:
  - Booleans start with `is`, `has`, `can`, `should`, `show`, `enable`, or `allow`.
  - Async callbacks/timers use named `*_MS` constants instead of bare numeric literals.
  - `TODO` / `FIXME` comments follow `TODO(scope): actionable next step`.
- **Unified Bilingual Copy**:
  - Never mix English and Vietnamese hardcoded literals inside UI components. Store all UI strings in centralized typed dictionaries (`crates/notoplus-domain/src/i18n.rs`, `:core-ui/.../i18n/NotoStrings*.kt` + delegated `*Strings.kt`) with 100% VI/EN parity.
- **Pre-Codegen & Verification Checklist**:
  1. Verify exact types in `crates/notoplus-domain/src/` and `crates/notoplus-mobile-ffi/src/`.
  2. Reuse canonical utilities (`crates/notoplus-domain`, `crates/notoplus-storage`, `TaskDateHelpers`) and Design System bricks (`crates/notoplus-d2d`, `:core-ui`).
  3. Update all dependent callers when adding/changing callbacks or actions — verify no no-op callbacks drop user data.
  4. Verify mandatory commands pass after changes:
     - Rust: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
     - Android / FFI: `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/verify-mobile-android.ps1 -SkipReleaseApk`
