param(
    [ValidateSet("github", "play", "both")]
    [string]$Flavor = "github",
    [switch]$DebugBuild,
    [switch]$IncludeEmulatorAbi,
    [switch]$SkipRust,
    [switch]$Install
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
$AndroidDir = Join-Path $RepoRoot "apps\mobile-android"
$SdkDir = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } else { Join-Path $env:LOCALAPPDATA "Android\Sdk" }
$NdkBase = Join-Path $SdkDir "ndk"
$NdkDir = Get-ChildItem $NdkBase -Directory -ErrorAction SilentlyContinue | Sort-Object Name -Descending | Select-Object -First 1 -ExpandProperty FullName
if (-not $NdkDir) {
    throw "Android NDK not found under $NdkBase"
}
$env:ANDROID_HOME = $SdkDir
$env:ANDROID_NDK_HOME = $NdkDir

if (-not $SkipRust) {
    Write-Host "==> 1/3 Building NotoTasks Rust UniFFI shared library..." -ForegroundColor Cyan
    $legacyCoreJni = Join-Path $AndroidDir "core-rust\src\main\jniLibs"
    if (Test-Path $legacyCoreJni) {
        Remove-Item -Recurse -Force $legacyCoreJni
    }
    Push-Location $RepoRoot
    try {
        $tasksJniOut = Join-Path $AndroidDir "app-nototasks\src\main\jniLibs"
        $ndkTasks = @("ndk", "-t", "arm64-v8a")
        if ($IncludeEmulatorAbi) { $ndkTasks += @("-t", "x86_64") }
        $ndkTasks += @("-o", $tasksJniOut, "build", "-p", "notoplus-mobile-ffi", "--lib")
        if (-not $DebugBuild) { $ndkTasks += @("--profile", "mobile-release") }
        & cargo @ndkTasks
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

        Write-Host "==> 2/3 Regenerating UniFFI Kotlin bindings..." -ForegroundColor Cyan
        & cargo build -p notoplus-mobile-ffi --lib
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        $hostLib = Join-Path $RepoRoot "target\debug\notoplus_mobile_ffi.dll"
        $ktOut = Join-Path $AndroidDir "core-rust\src\main\java"
        & cargo run -p notoplus-mobile-ffi --features bindgen-cli --bin uniffi-bindgen -- generate --library $hostLib --language kotlin --out-dir $ktOut
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    } finally {
        Pop-Location
    }
}

Write-Host "==> 3/3 Building NotoTasks Android ($Flavor)..." -ForegroundColor Cyan
$variant = if ($DebugBuild) { "Debug" } else { "Release" }
$vLow = $variant.ToLowerInvariant()

Push-Location $AndroidDir
try {
    if ($Flavor -eq "github" -or $Flavor -eq "both") {
        & .\gradlew.bat ":app-nototasks:assembleGithub$variant"
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }
    if ($Flavor -eq "play" -or $Flavor -eq "both") {
        $playTask = if ($DebugBuild) { ":app-nototasks:assemblePlayDebug" } else { ":app-nototasks:bundlePlayRelease" }
        & .\gradlew.bat $playTask
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }
} finally {
    Pop-Location
}

if ($Flavor -eq "github" -or $Flavor -eq "both") {
    $apkPaths = Get-ChildItem (Join-Path $AndroidDir "app-nototasks\build\outputs\apk\github\$vLow") -Filter "*.apk" -ErrorAction SilentlyContinue
    foreach ($apk in $apkPaths) {
        $mb = [math]::Round($apk.Length / 1MB, 2)
        Write-Host ("GitHub APK: {0} ({1} MB)" -f $apk.FullName, $mb) -ForegroundColor Green
        if ($Install) {
            $adb = Join-Path $SdkDir "platform-tools\adb.exe"
            & $adb install -r $apk.FullName
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        }
    }
}

if (($Flavor -eq "play" -or $Flavor -eq "both") -and -not $DebugBuild) {
    $aabPaths = Get-ChildItem (Join-Path $AndroidDir "app-nototasks\build\outputs\bundle\playRelease") -Filter "*.aab" -ErrorAction SilentlyContinue
    foreach ($aab in $aabPaths) {
        $mb = [math]::Round($aab.Length / 1MB, 2)
        Write-Host ("Google Play AAB: {0} ({1} MB)" -f $aab.FullName, $mb) -ForegroundColor Green
    }
}
