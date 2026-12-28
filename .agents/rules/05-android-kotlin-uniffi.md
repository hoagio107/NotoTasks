# Android Native Engineering Standards (Kotlin Jetpack Compose + Rust UniFFI)

All code under `apps/mobile-android/` and `crates/notoplus-mobile-ffi/` MUST follow these rules. Most invariants are mechanically enforced by `crates/notoplus-domain/src/unit_tests/source_checks.rs`, Kotlin `-Werror` (`allWarningsAsErrors = true`), and `apps/mobile-android/lint.xml` (`abortOnError = true`).

## 1. Strict Gradle Module Boundaries

Unidirectional dependencies only across the 7 Android modules:
1. **`:core-rust`**: UniFFI bindings (`uniffi.notoplus_mobile_ffi`), hardware-backed `AndroidKeystoreVault` (AES-256-GCM), `NotoCoreRuntime` preferences & cross-surface `SharedFlow` bus.
2. **`:core-ui`**: Pure Jetpack Compose Design System (`NotoTheme`, `NotoThemeTokens`, `NotoStringsVi`/`NotoStringsEn`, delegated `Noto*Strings.kt`, `NotoBricks`, `NotoSettingsBricks`, `NotoDialogs`).
   - FORBIDDEN: importing `uniffi.*`, `NotoCoreRuntime`, `:core-auth`, or `:feature-*`.
3. **`:core-auth`**: Chrome Custom Tabs OAuth coordinators + `OAuthPendingStore` + `PCloudSyncSection` (never imports `:feature-*`).
4. **`:feature-alarm` & `:feature-widget`**: Native lock-screen alarm, `BootReceiver`, `PomodoroEngine`/`PomodoroService`, Home Screen Widgets & `QuickVoiceActivity` calling Rust directly off the Main thread.
5. **`:feature-tasks`**: Full Tasks, Habits, Calendar, Matrix, Pomodoro, Statistics & Settings screens/ViewModels.
6. **`:app-nototasks`**: Thin application shell (Manifest, `MainActivity` deep-link handling, tailored `arm64-v8a/libnotoplus_mobile_ffi.so`, release signing, `backup_rules.xml`, `data_extraction_rules.xml`).

## 2. Kotlin Quality, Concurrency & Maintainability Budgets

- **File Size Budget**: Every hand-written `.kt` file under `src/main/` MUST stay `<= 300` non-blank/non-comment lines (enforced by `android_kotlin_enforces_file_size_budget`). Split ViewModels cleanly into internal delegates (`*QueryDelegate`, `*MutationDelegate`, `*SyncDelegate`, `*HabitsDelegate`).
- **Zero Warnings**: `allWarningsAsErrors = true` is enabled on all hand-written subprojects.
- **Forbidden Constructs** (enforced by `android_kotlin_forbids_unsafe_patterns`):
  - NEVER use `!!`, `GlobalScope`, `println(`, `System.out`, or `runBlocking` in `src/main/`.
  - NEVER store `Context` in a `ViewModel` property (use `getApplication<Application>().applicationContext` via a getter to prevent `StaticFieldLeak`).
- **Off-Main-Thread FFI, Mutex Serialization & Doze-Safe Receivers**:
  - Run every Rust FFI call on `Dispatchers.IO` (`NotoCoreRuntime.onIo { ... }`) or inside `BroadcastReceiver.goAsync()` with `SupervisorJob() + Dispatchers.IO + CoroutineExceptionHandler`.
  - Every `BroadcastReceiver` that mutates Rust state (`AlarmActionReceiver`, `BootReceiver`, `PomodoroReceiver`) MUST complete its Rust persistence inline inside the `goAsync()` coroutine BEFORE calling `pending.finish()` and releasing any `WakeLock`.
  - Serialize state-mutating FFI writes and cloud auth/sync/vault transitions with a Kotlin `Mutex` (`TasksMutationDelegate`, `TasksSyncDelegate`) and serialize `AlarmSyncCoordinator.syncFromRust` with a lock; cancel superseded search/refresh `Job`s.
  - `BootReceiver` MUST call `reloadFromDisk()` before `AlarmSyncCoordinator.syncFromRust()` so midnight auto-spawns and fresh disk state are reflected immediately.

## 3. Unified Compose Design System & Bilingual i18n

- **Zero Hardcoded Colors**: Never write `Color(0x...)`, `Color.White`, `Color.Black`, etc. outside `core-ui/.../theme/NotoTheme.kt` (enforced by `android_kotlin_enforces_layer_and_theme_isolation`). Always consume `NotoThemeTokens.colors`.
- **100% VI/EN Parity Across ALL String Tables**: Every user-facing string MUST live in `NotoStrings.kt` or its delegated `Noto*Strings.kt` tables (`NotoCloudStrings`, `NotoHabitStrings`, `NotoParityStrings`, `NotoPomodoroStrings`, `NotoAdvancedStrings`) with identical VI/EN keys and zero empty strings (enforced by `android_strings_have_vi_en_parity`).
- **Touch Targets & Lifecycle**: Interactive controls use `>= 44dp` hit targets; destructive actions require confirmation dialogs (`NotoConfirmDialog` / `CloudDisconnectDialog`).

## 4. Security, BYOD Vault Isolation, OAuth & Android 16 (API 36) Invariants

- **Zero Secrets in Source or Logs**: Never embed `GOCSPX`, `pcloud_secret`, or log `accessToken`/`refreshToken`/`pcloudToken`/`pastedUrl`/`rawUrl` (enforced by `android_kotlin_sources_never_contain_oauth_secrets`).
- **Vault-Safe Cloud Disconnect**: Android Kotlin MUST NEVER call `authEngine.disconnectPcloud()` or `authEngine.disconnectGoogleTasks()` directly (mechanically enforced by `source_checks.rs`). Always route sign-out through `tasksEngine.disconnectCloudAccount(provider, wipeLocalCache)` so tokens, vault switching, provider alignment, sidecars (`AlarmSyncCoordinator`, `PomodoroEngine`, `WidgetStatePrefs`), and cross-account UI state stay atomic.
- **Cold-Start Onboarding Recovery**: Restore `tasksEngine.getPendingAccountTransition()` in `TasksViewModel.init`, keep the Merge-vs-Separate dialog open if `applyAccountVaultTransition` fails, and return `Result.success()` early in `TasksSyncWorker` while onboarding is pending.
- **pCloud CSRF Protection**: Always enforce non-empty `expected_state` with a 15-minute `OAuthPendingStore` TTL (`@Synchronized` + `.commit()`) and reject clock skew.
- **Keystore Resilience**: `AndroidKeystoreVault` flushes with `.commit()`, only clears entries on `AEADBadTagException`/`IllegalArgumentException`, and preserves ciphertext on transient Keystore failures.
- **Backup & D2D Exclusions**: `:app-nototasks` MUST exclude `notoplus_encrypted_secrets_v1.xml` and `notoplus_oauth_pending_v1.xml` in BOTH `backup_rules.xml` and `data_extraction_rules.xml` (enforced by `android_manifests_enforce_security_invariants`).
- **Alarms & Widgets**: Never request Play-restricted `USE_EXACT_ALARM` (use `SCHEDULE_EXACT_ALARM` + `ACTION_SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED`); use `OnBackPressedDispatcher` (never deprecated `onBackPressed()`) for Android 16 Predictive Back; never expose internal widget actions in exported `<intent-filter>` or set `showWhenLocked="true"` on voice capture activities.
- **ABI Sync**: Whenever `crates/notoplus-mobile-ffi` exports change, regenerate BOTH `notoplus_mobile_ffi.kt` (via unstripped host `.dll` + `uniffi-bindgen --features bindgen-cli`) AND `app-nototasks/src/main/jniLibs/arm64-v8a/libnotoplus_mobile_ffi.so` (via `cargo ndk --profile mobile-release`).

## 5. Mandatory Android Verification Command

Before completing any change touching `apps/mobile-android/` or `crates/notoplus-mobile-ffi/`:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/verify-mobile-android.ps1 -SkipReleaseApk
```
*(Omit `-SkipReleaseApk` only when explicitly packaging a Release APK.)*
