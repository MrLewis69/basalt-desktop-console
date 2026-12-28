# Windows release build script for Basalt Desktop
# Robust build with version detection, error handling, and output verification.
# Usage: .\scripts\build-windows.ps1 [-Profile release|desktop] [-SkipStage]

param(
    [ValidateSet("release", "desktop")]
    [string]$Profile = "release",
    [switch]$SkipStage
)

$ErrorActionPreference = "Stop"

# Navigate to repo root
$RepoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $RepoRoot

Write-Host "Basalt Desktop Windows Build" -ForegroundColor Cyan
Write-Host "============================" -ForegroundColor Cyan
Write-Host "Profile: $Profile"
Write-Host "Repo:    $RepoRoot"
Write-Host ""

# Check prerequisites
Write-Host "Checking prerequisites..." -ForegroundColor Yellow
try {
    $cargoVersion = & cargo --version 2>&1
    if ($LASTEXITCODE -ne 0) { throw "cargo not found" }
    Write-Host "  [OK] $cargoVersion"
} catch {
    Write-Host "  [FAIL] cargo not found. Install Rust via rustup: https://rustup.rs" -ForegroundColor Red
    exit 1
}

# Read version from Cargo.toml
$cargoToml = Get-Content "Cargo.toml" -Raw
$Version = "unknown"
if ($cargoToml -match "version\s*=\s*`"([^`"]+)`"") {
    $Version = $Matches[1]
    Write-Host "  [OK] Version: $Version"
} else {
    Write-Host "  [WARN] Could not read version from Cargo.toml" -ForegroundColor Yellow
}

# Stage helpers if not skipped
if (-not $SkipStage) {
    Write-Host ""
    Write-Host "Staging helper binaries..." -ForegroundColor Yellow
    & cargo xtask stage
    if ($LASTEXITCODE -ne 0) {
        Write-Host "  [FAIL] Staging failed" -ForegroundColor Red
        exit 1
    }
    Write-Host "  [OK] Helpers staged"
} else {
    Write-Host ""
    Write-Host "Skipping staging (-SkipStage)" -ForegroundColor Yellow
}

# Build
Write-Host ""
Write-Host "Building release exe..." -ForegroundColor Yellow
$buildArgs = @("build", "--release", "-p", "basalt-desktop")
if ($Profile -eq "desktop") {
    $buildArgs = @("build", "--profile", "desktop", "-p", "basalt-desktop")
}

& cargo @buildArgs
if ($LASTEXITCODE -ne 0) {
    Write-Host "  [FAIL] Build failed" -ForegroundColor Red
    exit 1
}

# Verify output
$ExePath = if ($Profile -eq "desktop") {
    "target\desktop\basalt-desktop.exe"
} else {
    "target\release\basalt-desktop.exe"
}

if (-not (Test-Path $ExePath)) {
    Write-Host "  [FAIL] Build output not found: $ExePath" -ForegroundColor Red
    exit 1
}

$ExeInfo = Get-Item $ExePath
$SizeMB = [math]::Round($ExeInfo.Length / 1MB, 2)
$Hash = (Get-FileHash $ExePath -Algorithm SHA256).Hash

Write-Host "  [OK] Build complete" -ForegroundColor Green
Write-Host ""
Write-Host "Output:" -ForegroundColor Cyan
Write-Host "  Path:   $ExePath"
Write-Host "  Size:   $SizeMB MB"
Write-Host "  SHA256: $Hash"
Write-Host "  Built:  $($ExeInfo.LastWriteTime)"
Write-Host ""
Write-Host "Done." -ForegroundColor Green