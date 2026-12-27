---
name: android-rust-uniffi
description: Guides building, regenerating UniFFI Kotlin bindings, configuring R8/AAPT2/Android 16 compatibility, and verifying the Kotlin Jetpack Compose + Rust Core Android apps (:app-nototasks and :app-notoplus). Use whenever modifying crates/notoplus-mobile-ffi, updating apps/mobile-android native code or manifests, troubleshooting UniFFI/JNA/R8/AAPT2 build errors, or packaging Release APKs.
---

# Android Kotlin Compose + Rust UniFFI Build & Verification Skill

## 1. Environment Preconditions (Windows PowerShell 5.1)

- Always chain commands with `; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }` (never `&&` or `||`).
- Set `ANDROID_HOME` in fresh shells before invoking Gradle:
  ```powershell
  $env:ANDROID_HOME = Join-Path $env:LOCALAPPDATA "Android\Sdk"
  ```

## 2. Rebuilding Rust `.so` & Regenerating UniFFI Kotlin Bindings

Whenever `crates/notoplus-mobile-ffi/src/**` changes any exported `#[uniffi::export]` method, `#[derive(uniffi::Record)]`, `#[derive(uniffi::Enum)]`, or `#[derive(uniffi::Error)]`:

1. **Cross-compile tailored stripped Android `.so` libraries** (`arm64-v8a`, `mobile-release` profile):
   - `:app-nototasks` uses the **slim** build (`--no-default-features` — strips `rusqlite`/SQLite FTS5, `argon2`, `serde_yaml_ng`, `notoplus-editor-core` while keeping 100% identical UniFFI ABI checksums):
   ```powershell
   cargo ndk -t arm64-v8a -o apps\mobile-android\app-nototasks\src\main\jniLibs build -p notoplus-mobile-ffi --no-default-features --profile mobile-release --lib
   ```
   - `:app-notoplus` uses the **full** build (default `notes` feature):
   ```powershell
   cargo ndk -t arm64-v8a -o apps\mobile-android\app-notoplus\src\main\jniLibs build -p notoplus-mobile-ffi --profile mobile-release --lib
   ```
   *(Never leave a duplicate `.so` in `core-rust/src/main/jniLibs` — each app packages its own tailored `.so`.)*
2. **Build an UNSTRIPPED host library for `uniffi-bindgen`**:
   - **CRITICAL**: Never run `uniffi-bindgen` against the stripped Android `.so` (`strip = "symbols"` removes UniFFI metadata symbols). Always build the host debug `.dll` first:
   ```powershell
   cargo build -p notoplus-mobile-ffi --lib
   cargo run -p notoplus-mobile-ffi --bin uniffi-bindgen -- generate `
     --library target\debug\notoplus_mobile_ffi.dll `
     --language kotlin `
     --out-dir apps\mobile-android\core-rust\src\main\java
   ```
   *(Or run `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build-mobile-android.ps1 -App all` which performs both steps plus Release APK assembly.)*

## 3. Hard-Won Pitfalls & Invariants

1. **UniFFI Error Field Naming**: Never name a field `message` inside a `#[derive(uniffi::Error)]` enum — it collides with `kotlin.Throwable.message` in the generated `Exception` subclass. Name it `detail: String`.
2. **Release Panic Strategy**: Keep `panic = "unwind"` in workspace `[profile.release]` so UniFFI can catch Rust panics cleanly instead of aborting the Android JVM process.
3. **R8 Full Mode & JNA**: Maintain keep rules in `core-rust/consumer-rules.pro` and app `proguard-rules.pro` for `com.sun.jna.**`, `uniffi.notoplus_mobile_ffi.**`, and `-dontwarn java.lang.ref.Cleaner`.
4. **Android Lint & Generated UniFFI Code**: Keep `NewApi` at `severity="error"` in `apps/mobile-android/lint.xml` with `<ignore path="**/uniffi/**" />` ONLY for generated UniFFI bindings (UniFFI 0.29 guards `java.lang.ref.Cleaner` at runtime via reflection).
5. **AAPT2 Adaptive Icon on `minSdk = 26`**:
   - Never use `mipmap-anydpi-v26` when `minSdk = 26` (fails `ObsoleteSdkInt`).
   - Never put `<monochrome>` (API 33) directly inside `mipmap-anydpi/ic_launcher.xml` (AAPT2 auto-versions the file to `-v33`, causing `resource mipmap/ic_launcher not found` on API 26–32).
   - Keep `<background>` + `<foreground>` in `mipmap-anydpi/ic_launcher.xml` and add `<monochrome>` in `mipmap-anydpi-v33/ic_launcher.xml`.
6. **UTF-16 Offsets Across FFI**: Rust string indices are UTF-8 byte offsets while Kotlin `TextFieldValue` selection uses UTF-16 code units. Convert byte offsets via `prefix.encode_utf16().count()` in Rust before returning cursor positions (e.g. `trigger_utf16_start`).

## 4. End-to-End Verification Checklist

Run the full automated pipeline before completing any mobile task:
```powershell
pnpm android:verify
```
This verifies:
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` (including all 11 Rust + Android `source_checks` and `notoplus-mobile-ffi` tests)
- `gradlew.bat testDebugUnitTest` across all 7 Android library modules (with Kotlin `allWarningsAsErrors = true`)
- `gradlew.bat :app-nototasks:lintDebug :app-notoplus:lintDebug` (`abortOnError = true`)
- `gradlew.bat :app-nototasks:assembleRelease :app-notoplus:assembleRelease` (`lintVitalRelease` + R8 Full Mode)
- Release APK zip audit confirming both `lib/arm64-v8a/libnotoplus_mobile_ffi.so` and `lib/arm64-v8a/libjnidispatch.so` are packaged.
