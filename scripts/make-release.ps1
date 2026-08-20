# make-release.ps1 - Assemble the portable (no-install) build into release/
#
# Prerequisite: run `npm run tauri build -- --no-bundle` first
#   (produces src-tauri/target/release/iplayer.exe)
#
# Usage:
#   ./scripts/make-release.ps1                        # auto-detect mpv source
#   ./scripts/make-release.ps1 -MpvSource "C:\xxx\mpv"  # specify mpv dir manually

param(
    [string]$ProjectRoot = (Split-Path $PSScriptRoot -Parent),
    [string]$MpvSource = $null
)

$ErrorActionPreference = 'Stop'
$releaseDir = Join-Path $ProjectRoot 'release'

# ---------- 1. Locate the release binary ----------
$exe = Join-Path $ProjectRoot 'src-tauri\target\release\iplayer.exe'
if (-not (Test-Path $exe)) {
    throw "iplayer.exe not found at $exe - run: npm run tauri build -- --no-bundle"
}

# ---------- 2. Locate the mpv portable directory ----------
if (-not $MpvSource) {
    if ($env:IPLAYER_MPV_PATH -and (Test-Path $env:IPLAYER_MPV_PATH)) {
        $MpvSource = Split-Path $env:IPLAYER_MPV_PATH -Parent
    } elseif (Test-Path 'C:\Program Files\MPV Player') {
        $MpvSource = 'C:\Program Files\MPV Player'
    } elseif (Get-Command mpv -ErrorAction SilentlyContinue) {
        $MpvSource = Split-Path (Get-Command mpv).Source -Parent
    } else {
        throw 'mpv source not found - pass -MpvSource <dir>'
    }
}

# ---------- 3. Assemble release/ ----------
Write-Host "==> binary: $exe"
Write-Host "==> mpv src: $MpvSource"

New-Item -ItemType Directory -Path (Join-Path $releaseDir 'mpv') -Force | Out-Null

Copy-Item $exe (Join-Path $releaseDir 'iplayer.exe') -Force

$mpvExe = Join-Path $MpvSource 'mpv.exe'
if (-not (Test-Path $mpvExe)) {
    throw "mpv.exe not found at $MpvSource"
}
Copy-Item $mpvExe (Join-Path $releaseDir 'mpv\mpv.exe') -Force

# Portable dependencies (d3dcompiler_43.dll / fonts.conf may live in root or mpv\ subdir)
foreach ($dep in @('d3dcompiler_43.dll', 'fonts.conf')) {
    $candidates = @(
        (Join-Path $MpvSource $dep),
        (Join-Path $MpvSource "mpv\$dep")
    )
    $found = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
    if ($found) {
        Copy-Item $found (Join-Path $releaseDir "mpv\$dep") -Force
        Write-Host "==> bundled: $dep"
    }
}

# Usage notes
$readmeTxt = Join-Path $PSScriptRoot 'release-notes.txt'
if (Test-Path $readmeTxt) {
    Copy-Item $readmeTxt (Join-Path $releaseDir '使用说明.txt') -Force
}

Write-Host ''
Write-Host "Done -> $releaseDir (copy the whole folder to any Windows x64 machine)"
