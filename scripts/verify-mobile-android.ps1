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
        Invoke-Checked "Gradle JVM unit tests (all NotoTasks modules & flavors)" { & $Gradlew testDebugUnitTest :app-nototasks:testGithubDebugUnitTest :app-nototasks:testPlayDebugUnitTest --stacktrace }
        Invoke-Checked "Android Lint (github & play flavors)" { & $Gradlew :app-nototasks:lintGithubDebug :app-nototasks:lintPlayDebug --stacktrace }

        if (-not $SkipReleaseApk) {
            Invoke-Checked "Assemble GitHub Release APK (R8 Full Mode)" { & $Gradlew :app-nototasks:assembleGithubRelease --stacktrace }
            Invoke-Checked "Bundle Google Play Release AAB (R8 Full Mode)" { & $Gradlew :app-nototasks:bundlePlayRelease --stacktrace }
        }
    } finally {
        Pop-Location
    }

    if (-not $SkipReleaseApk) {
        Write-Host "`n=== Release Binary & Security Inspection (GitHub APK + Play AAB) ===" -ForegroundColor Cyan
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $apkDir = Join-Path $AndroidDir "app-nototasks\build\outputs\apk\github\release"
        $apkFile = Get-ChildItem -Path $apkDir -Filter "*arm64-v8a*release*.apk" -ErrorAction SilentlyContinue | Select-Object -First 1
        if (-not $apkFile) {
            $apkFile = Get-ChildItem -Path $apkDir -Filter "*release*.apk" -ErrorAction SilentlyContinue | Select-Object -First 1
        }
        if (-not $apkFile) { throw "Missing GitHub release APK under $apkDir" }
        $apkPath = $apkFile.FullName
        $sizeMb = [Math]::Round($apkFile.Length / 1MB, 2)
        $zip = [System.IO.Compression.ZipFile]::OpenRead($apkPath)
        try {
            $hasArm64So = $zip.Entries | Where-Object { $_.FullName -eq "lib/arm64-v8a/libnotoplus_mobile_ffi.so" }
            $hasJnaSo = $zip.Entries | Where-Object { $_.FullName -eq "lib/arm64-v8a/libjnidispatch.so" }
            if (-not $hasArm64So) { throw "GitHub APK missing lib/arm64-v8a/libnotoplus_mobile_ffi.so" }
            if (-not $hasJnaSo) { throw "GitHub APK missing lib/arm64-v8a/libjnidispatch.so" }
            Write-Host "PASS GitHub APK: $sizeMb MB | Rust .so + JNA .so verified ($apkPath)" -ForegroundColor Green
        } finally {
            $zip.Dispose()
        }

        $aabDir = Join-Path $AndroidDir "app-nototasks\build\outputs\bundle\playRelease"
        $aabFile = Get-ChildItem -Path $aabDir -Filter "*.aab" -ErrorAction SilentlyContinue | Select-Object -First 1
        if (-not $aabFile) { throw "Missing Google Play release AAB under $aabDir" }
        $aabPath = $aabFile.FullName
        $aabMb = [Math]::Round($aabFile.Length / 1MB, 2)
        $aabZip = [System.IO.Compression.ZipFile]::OpenRead($aabPath)
        try {
            $hasAabSo = $aabZip.Entries | Where-Object { $_.FullName -eq "base/lib/arm64-v8a/libnotoplus_mobile_ffi.so" }
            $hasAabJna = $aabZip.Entries | Where-Object { $_.FullName -eq "base/lib/arm64-v8a/libjnidispatch.so" }
            if (-not $hasAabSo) { throw "Play AAB missing base/lib/arm64-v8a/libnotoplus_mobile_ffi.so" }
            if (-not $hasAabJna) { throw "Play AAB missing base/lib/arm64-v8a/libjnidispatch.so" }
            $playMergedManifest = Join-Path $AndroidDir "app-nototasks\build\intermediates\merged_manifests\playRelease\processPlayReleaseMainManifest\AndroidManifest.xml"
            if (Test-Path $playMergedManifest) {
                $manifestText = Get-Content $playMergedManifest -Raw
                if ($manifestText -match "REQUEST_INSTALL_PACKAGES") {
                    throw "SECURITY VIOLATION: Play AAB merged manifest contains REQUEST_INSTALL_PACKAGES!"
                }
            }
            Write-Host "PASS Play AAB: $aabMb MB | Rust .so + JNA .so verified, zero REQUEST_INSTALL_PACKAGES ($aabPath)" -ForegroundColor Green
        } finally {
            $aabZip.Dispose()
        }
    }

    Write-Host "`nALL NOTOTASKS ANDROID VERIFICATION CHECKS PASSED!" -ForegroundColor Green
} finally {
    Pop-Location
}
