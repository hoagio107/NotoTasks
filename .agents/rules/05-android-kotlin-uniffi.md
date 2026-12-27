---
trigger: always_on
---

# Android Native Engineering Standards (Kotlin Jetpack Compose + Rust UniFFI)

All code under `apps/mobile-android/` and `crates/notoplus-mobile-ffi/` MUST follow these rules. Most invariants are mechanically enforced by `crates/notoplus-domain/src/unit_tests/source_checks.rs`, Kotlin `-Werror` (`allWarningsAsErrors = true`), and `apps/mobile-android/lint.xml` (`abortOnError = true`).

## 1. Strict Gradle Module Boundaries

Unidirectional dependencies only across the 9 Android modules:
1. **`:core-rust`**: UniFFI bindings (`uniffi.notoplus_mobile_ffi`), `libnotoplus_mobile_ffi.so`, hardware-backed `AndroidKeystoreVault` (AES-256-GCM), `NotoCoreRuntime` preferences & cross-surface `SharedFlow` bus.
2. **`:core-ui`**: Pure Jetpack Compose Design System (`NotoTheme`, `NotoThemeTokens`, `NotoStringsVi`/`NotoStringsEn`, `NotoBricks`, `NotoDialogs`).
   - FORBIDDEN: importing `uniffi.*`, `NotoCoreRuntime`, `:core-auth`, or `:feature-*`.
3. **`:core-auth`**: Chrome Custom Tabs OAuth coordinators + `OAuthPendingStore` (never imports `:feature-*`).
4. **`:feature-alarm` & `:feature-widget`**: Native lock-screen alarm, `BootReceiver`, Home Screen Widgets & `QuickVoiceActivity` calling Rust directly off the Main thread (zero `HeadlessJsTaskService`).
5. **`:feature-tasks` vs `:feature-notes`**: Completely decoupled. `:feature-notes` MUST NEVER import `:feature-tasks`, `:feature-alarm`, or `:feature-widget`; `:feature-tasks` MUST NEVER import `:feature-notes`.
6. **`:app-nototasks` & `:app-notoplus`**: Thin application shells (Manifest, `MainActivity` deep-link handling, release signing, `backup_rules.xml`, `data_extraction_rules.xml`).

## 2. Kotlin Quality, Concurrency & Maintainability Budgets

- **File Size Budget**: Every hand-written `.kt` file under `src/main/` MUST stay `<= 300` non-blank/non-comment lines (enforced by `android_kotlin_enforces_file_size_budget`). Split ViewModels cleanly into internal delegates (`*QueryDelegate`, `*MutationDelegate`, `*SyncDelegate`, `*VaultOpsDelegate`).
- **Zero Warnings**: `allWarningsAsErrors = true` is enabled on all hand-written subprojects.
- **Forbidden Constructs** (enforced by `android_kotlin_forbids_unsafe_patterns`):
  - NEVER use `!!`, `GlobalScope`, `println(`, `System.out`, or `runBlocking` in `src/main/`.
  - NEVER store `Context` in a `ViewModel` property (use `getApplication<Application>().applicationContext` via a getter to prevent `StaticFieldLeak`).
- **Off-Main-Thread FFI & Serialized Writes**:
  - Run every Rust FFI call on `Dispatchers.IO` (`NotoCoreRuntime.onIo { ... }`) or inside `BroadcastReceiver.goAsync()` with `SupervisorJob() + Dispatchers.IO + CoroutineExceptionHandler`.
  - Serialize state-mutating FFI writes with a Kotlin `Mutex` and cancel superseded search/refresh `Job`s.

## 3. Unified Compose Design System & Bilingual i18n

- **Zero Hardcoded Colors**: Never write `Color(0x...)`, `Color.White`, `Color.Black`, etc. outside `core-ui/.../theme/NotoTheme.kt` (enforced by `android_kotlin_enforces_layer_and_theme_isolation`). Always consume `NotoThemeTokens.colors`.
- **100% VI/EN Parity**: Every user-facing string MUST live in `NotoStrings.kt` with identical keys in `NotoStringsVi.kt` and `NotoStringsEn.kt` and zero empty strings (enforced by `android_strings_have_vi_en_parity`).
- **Touch Targets & Lifecycle**: Interactive controls use `>= 44dp` hit targets; editors flush safely on `BackHandler` and `Lifecycle.Event.ON_STOP` without triggering destructive vault-wide WikiLink rewrites mid-typing; destructive actions require `NotoConfirmDialog`.

## 4. Security, OAuth, Alarms & Android 16 (API 36) Invariants

- **Zero Secrets in Source or Logs**: Never embed `GOCSPX`, `pcloud_secret`, or log `accessToken`/`refreshToken`/`pcloudToken`/`pastedUrl`/`rawUrl` (enforced by `android_kotlin_sources_never_contain_oauth_secrets`).
- **pCloud CSRF Protection**: Always enforce non-empty `expected_state` with a 15-minute `OAuthPendingStore` TTL (`@Synchronized` + `.commit()`) and reject clock skew.
- **Keystore Resilience**: `AndroidKeystoreVault` flushes with `.commit()`, only clears entries on `AEADBadTagException`/`IllegalArgumentException`, and preserves ciphertext on transient Keystore failures.
- **Backup & D2D Exclusions**: Both apps MUST exclude `notoplus_encrypted_secrets_v1.xml` and `notoplus_oauth_pending_v1.xml` in BOTH `backup_rules.xml` and `data_extraction_rules.xml` (enforced by `android_manifests_enforce_security_invariants`).
- **Alarms & Widgets**: Never request Play-restricted `USE_EXACT_ALARM` (use `SCHEDULE_EXACT_ALARM` + `ACTION_SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED`); use `OnBackPressedDispatcher` (never deprecated `onBackPressed()`) for Android 16 Predictive Back; never expose internal widget actions in exported `<intent-filter>` or set `showWhenLocked="true"` on voice capture activities.

## 5. Mandatory Android Verification Command

Before completing any change touching `apps/mobile-android/` or `crates/notoplus-mobile-ffi/`:

```powershell
pnpm android:verify
```
