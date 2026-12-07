param(
    [string]$Version = "2.0.0",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $RepoRoot

try {
    if (-not $SkipBuild) {
        Write-Host "[1/5] Building workspace in release profile..." -ForegroundColor Cyan
        cargo build --workspace --release
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build --workspace --release failed with exit code $LASTEXITCODE"
        }
    }

    $desktopBin = Join-Path $RepoRoot "target\release\notoplus-desktop.exe"
    $widgetBin = Join-Path $RepoRoot "target\release\notoplus-widget.exe"
    $iconSrc = Join-Path $RepoRoot "apps\desktop-rust\assets\icon.ico"
    if (-not (Test-Path $desktopBin)) { throw "Missing release binary: $desktopBin" }
    if (-not (Test-Path $widgetBin)) { throw "Missing release binary: $widgetBin" }

    $distRoot = Join-Path $RepoRoot "dist"
    $stageDir = Join-Path $distRoot "notoplus-rust-win64"
    $zipPath = Join-Path $distRoot "NotoPlus-Rust-v$Version-win64-portable.zip"
    $sumsPath = Join-Path $distRoot "SHA256SUMS.txt"

    if (Test-Path $stageDir) { Remove-Item -Recurse -Force $stageDir }
    New-Item -ItemType Directory -Force -Path $stageDir | Out-Null

    Write-Host "[2/5] Staging release bundle at $stageDir..." -ForegroundColor Cyan
    Copy-Item -Force $desktopBin (Join-Path $stageDir "notoplus-desktop.exe")
    Copy-Item -Force $widgetBin (Join-Path $stageDir "notoplus-widget.exe")
    Copy-Item -Force $iconSrc (Join-Path $stageDir "icon.ico")

    $readme = @"
NotoPlus Rust Desktop v$Version (Win64)
=======================================

Files:
- notoplus-desktop.exe : Main Desktop GPUI app (Tasks, Notes Block Editor E4, Diary, Google Sync)
- notoplus-widget.exe  : Companion desktop widget (launched automatically via 'Open Widget')

Key Shortcuts:
- Ctrl+K       : Command Palette
- Ctrl+S       : Save active note / diary entry (plus 1.6s local auto-save)
- Ctrl+Shift+S : Manual Google Drive & Google Tasks sync (strictly manual, no background polling)
- Ctrl+Z / Y   : Undo / Redo in Block Editor
- /            : Slash Menu for headings, checklist, code, table, math, callout, attachments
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
        (Join-Path $stageDir "notoplus-desktop.exe"),
        (Join-Path $stageDir "notoplus-widget.exe"),
        $zipPath
    )

    Write-Host "[4/5] Checking NSIS installer compiler..." -ForegroundColor Cyan
    $makensis = Get-Command makensis -ErrorAction SilentlyContinue
    if ($null -ne $makensis) {
        $nsiPath = Join-Path $RepoRoot "installer\notoplus.nsi"
        & $makensis.Source "/DVERSION=$Version" $nsiPath
        if ($LASTEXITCODE -ne 0) {
            throw "makensis failed with exit code $LASTEXITCODE"
        }
        $setupExe = Join-Path $distRoot "NotoPlus-Rust-v$Version-setup.exe"
        if (Test-Path $setupExe) { $artifacts += $setupExe }
    } else {
        Write-Warning "makensis not found in PATH. Portable ZIP is ready; to build the NSIS installer later, install NSIS and run: makensis /DVERSION=$Version installer\notoplus.nsi"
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
