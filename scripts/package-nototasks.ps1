param(
    [string]$Version = "2.0.0",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $RepoRoot

try {
    if (-not $SkipBuild) {
        Write-Host "[1/5] Building NotoTasks workspace in release profile..." -ForegroundColor Cyan
        cargo build -p notoplus-tasks -p nototasks-d2d -p notoplus-widget -p notoplus-reminder-daemon --release
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build release failed with exit code $LASTEXITCODE"
        }
    }

    $tasksBin = Join-Path $RepoRoot "target\release\notoplus-tasks.exe"
    $tasksD2dBin = Join-Path $RepoRoot "target\release\nototasks-d2d.exe"
    $widgetBin = Join-Path $RepoRoot "target\release\notoplus-widget.exe"
    $daemonBin = Join-Path $RepoRoot "target\release\notoplus-reminder-daemon.exe"
    $iconSrc = Join-Path $RepoRoot "apps\tasks-desktop\assets\icon.ico"
    if (-not (Test-Path $tasksBin)) { throw "Missing release binary: $tasksBin" }
    if (-not (Test-Path $tasksD2dBin)) { throw "Missing release binary: $tasksD2dBin" }
    if (-not (Test-Path $widgetBin)) { throw "Missing release binary: $widgetBin" }
    if (-not (Test-Path $daemonBin)) { throw "Missing release binary: $daemonBin" }

    $distRoot = Join-Path $RepoRoot "dist"
    $stageDir = Join-Path $distRoot "nototasks-rust-win64"
    $zipPath = Join-Path $distRoot "NotoTasks-Rust-v$Version-win64-portable.zip"
    $sumsPath = Join-Path $distRoot "SHA256SUMS.txt"

    if (Test-Path $stageDir) { Remove-Item -Recurse -Force $stageDir }
    New-Item -ItemType Directory -Force -Path $stageDir | Out-Null

    Write-Host "[2/5] Staging release bundle at $stageDir..." -ForegroundColor Cyan
    Copy-Item -Force $tasksBin (Join-Path $stageDir "notoplus-tasks.exe")
    Copy-Item -Force $tasksD2dBin (Join-Path $stageDir "nototasks-d2d.exe")
    Copy-Item -Force $widgetBin (Join-Path $stageDir "notoplus-widget.exe")
    Copy-Item -Force $daemonBin (Join-Path $stageDir "notoplus-reminder-daemon.exe")
    Copy-Item -Force $iconSrc (Join-Path $stageDir "icon.ico")

    $readme = @"
NotoTasks Rust Desktop v$Version (Win64)
========================================

Files:
- nototasks-d2d.exe            : NotoTasks Desktop (Direct2D + DirectComposition Frosted Glass UI)
- notoplus-tasks.exe           : NotoTasks Desktop (Legacy GPUI build)
- notoplus-widget.exe          : Companion Tasks & Habits desktop widget
- notoplus-reminder-daemon.exe : Headless background reminder & alarm daemon
"@
    [System.IO.File]::WriteAllText((Join-Path $stageDir "README.txt"), $readme, [System.Text.UTF8Encoding]::new($false))

    Write-Host "[3/5] Creating Portable ZIP ($zipPath)..." -ForegroundColor Cyan
    if (Test-Path $zipPath) { Remove-Item -Force $zipPath }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [System.IO.Compression.ZipFile]::CreateFromDirectory(
        $stageDir,
        $zipPath,
        [System.IO.Compression.CompressionLevel]::Optimal,
        $false
    )

    $artifacts = @(
        (Join-Path $stageDir "nototasks-d2d.exe"),
        (Join-Path $stageDir "notoplus-tasks.exe"),
        (Join-Path $stageDir "notoplus-widget.exe"),
        (Join-Path $stageDir "notoplus-reminder-daemon.exe"),
        $zipPath
    )

    Write-Host "[4/5] Checking NSIS installer compiler..." -ForegroundColor Cyan
    $makensisExe = $null
    $makensisCmd = Get-Command makensis -ErrorAction SilentlyContinue
    if ($null -ne $makensisCmd) {
        $makensisExe = $makensisCmd.Source
    } else {
        $nsisCandidates = @(
            "C:\Program Files (x86)\NSIS\makensis.exe",
            "C:\Program Files\NSIS\makensis.exe",
            (Join-Path $env:LOCALAPPDATA "Programs\NSIS\makensis.exe"),
            (Join-Path $env:LOCALAPPDATA "NSIS\makensis.exe")
        )
        $makensisExe = $nsisCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
    }
    if ($null -ne $makensisExe) {
        $nsiPath = Join-Path $RepoRoot "installer\nototasks.nsi"
        & $makensisExe "/DVERSION=$Version" $nsiPath
        if ($LASTEXITCODE -ne 0) {
            throw "makensis failed with exit code $LASTEXITCODE"
        }
        $setupExe = Join-Path $distRoot "NotoTasks-Rust-v$Version-setup.exe"
        if (Test-Path $setupExe) { $artifacts += $setupExe }
    } else {
        Write-Warning "makensis not found in PATH or standard NSIS directories. Portable ZIP is ready; to build the NSIS installer later, install NSIS and run: makensis /DVERSION=$Version installer\nototasks.nsi"
    }

    Write-Host "[5/5] Writing SHA-256 checksums ($sumsPath)..." -ForegroundColor Cyan
    $sumLines = foreach ($item in $artifacts) {
        $h = (Get-FileHash -Path $item -Algorithm SHA256).Hash.ToLowerInvariant()
        $name = Split-Path -Leaf $item
        $bytes = (Get-Item $item).Length
        Write-Host ("  - {0}: {1:N2} MB (SHA256: {2})" -f $name, ($bytes / 1MB), $h)
        "$h  $name"
    }
    [System.IO.File]::WriteAllText($sumsPath, ($sumLines -join "`n") + "`n", [System.Text.UTF8Encoding]::new($false))
    Write-Host "Packaging complete." -ForegroundColor Green
}
finally {
    Pop-Location
}
