<#
.SYNOPSIS
    End-to-end verification pipeline for NotoTasks Android (Kotlin Compose + Rust UniFFI).
#>
param(
    [switch]$SkipRust,
    [switch]$SkipReleaseApk
)

$ErrorActionPreference = "Stop"
$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$AndroidDir = Join-Path $RepoRoot "apps\mobile-android"
$Gradlew = Join-Path $AndroidDir "gradlew.bat"

if (-not $env:ANDROID_HOME) {
    $DefaultSdk = Join-Path $env:LOCALAPPDATA "Android\Sdk"
    if (Test-Path $DefaultSdk) {
        $env:ANDROID_HOME = $DefaultSdk
    } else {
        throw "ANDROID_HOME is not set and default SDK path ($DefaultSdk) was not found."
    }
}

function Invoke-Checked {
    param([string]$Label, [scriptblock]$Action)
    Write-Host "`n=== $Label ===" -ForegroundColor Cyan
    & $Action
    if ($LASTEXITCODE -ne 0) {
        throw "Step failed ($LASTEXITCODE): $Label"
    }
}

Push-Location $RepoRoot
try {
    if (-not $SkipRust) {
        Invoke-Checked "Rust fmt check" { cargo fmt --all -- --check }
        Invoke-Checked "Rust clippy pedantic (-D warnings)" { cargo clippy --workspace --all-targets -- -D warnings }
        Invoke-Checked "Rust workspace tests (including source_checks & FFI tests)" { cargo test --workspace }
    }

    Push-Location $AndroidDir
    try {
        Invoke-Checked "Gradle JVM unit tests (all NotoTasks modules)" { & $Gradlew testDebugUnitTest --stacktrace }
        Invoke-Checked "Android Lint (app-nototasks)" { & $Gradlew :app-nototasks:lintDebug --stacktrace }

        if (-not $SkipReleaseApk) {
            Invoke-Checked "Assemble Release APK (R8 Full Mode)" { & $Gradlew :app-nototasks:assembleRelease --stacktrace }
        }
    } finally {
        Pop-Location
    }

    if (-not $SkipReleaseApk) {
        Write-Host "`n=== Release APK Binary & Security Inspection ===" -ForegroundColor Cyan
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $dir = Join-Path $AndroidDir "app-nototasks\build\outputs\apk\release"
        $apkFile = Get-ChildItem -Path $dir -Filter "*arm64-v8a*release*.apk" -ErrorAction SilentlyContinue | Select-Object -First 1
        if (-not $apkFile) {
            $apkFile = Get-ChildItem -Path $dir -Filter "*release*.apk" -ErrorAction SilentlyContinue | Select-Object -First 1
        }
        if (-not $apkFile) { throw "Missing release APK for NotoTasks under $dir" }
        $apkPath = $apkFile.FullName
        $sizeMb = [Math]::Round($apkFile.Length / 1MB, 2)
        $zip = [System.IO.Compression.ZipFile]::OpenRead($apkPath)
        try {
            $hasArm64So = $zip.Entries | Where-Object { $_.FullName -eq "lib/arm64-v8a/libnotoplus_mobile_ffi.so" }
            $hasJnaSo = $zip.Entries | Where-Object { $_.FullName -eq "lib/arm64-v8a/libjnidispatch.so" }
            if (-not $hasArm64So) { throw "NotoTasks APK missing lib/arm64-v8a/libnotoplus_mobile_ffi.so" }
            if (-not $hasJnaSo) { throw "NotoTasks APK missing lib/arm64-v8a/libjnidispatch.so" }
            Write-Host "PASS NotoTasks: $sizeMb MB | Rust .so + JNA .so verified ($apkPath)" -ForegroundColor Green
        } finally {
            $zip.Dispose()
        }
    }

    Write-Host "`nALL NOTOTASKS ANDROID VERIFICATION CHECKS PASSED!" -ForegroundColor Green
} finally {
    Pop-Location
}
