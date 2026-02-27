# ============================================================================
# Setup Script for Rust Windows CE 6.0 Cross-Compilation Toolchain
# ============================================================================
# This script prepares your system for cross-compiling Rust to Windows CE 6.
#
# Usage:
#   .\scripts\setup.ps1
# ============================================================================

Write-Host "========================================" -ForegroundColor Cyan
Write-Host " Rust WinCE 6 Toolchain Setup" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# --------------------------------------------------------------------------
# Step 1: Check Rust Installation
# --------------------------------------------------------------------------
Write-Host "[1/4] Checking Rust installation..." -ForegroundColor Yellow

$rustc = Get-Command rustc -ErrorAction SilentlyContinue
if (-not $rustc) {
    Write-Host "  ERROR: Rust is not installed!" -ForegroundColor Red
    Write-Host "  Install from: https://rustup.rs/" -ForegroundColor Red
    exit 1
}

$rustVersion = & rustc --version
Write-Host "  Found: $rustVersion" -ForegroundColor Green

# --------------------------------------------------------------------------
# Step 2: Install Nightly Toolchain
# --------------------------------------------------------------------------
Write-Host ""
Write-Host "[2/4] Installing Rust nightly toolchain..." -ForegroundColor Yellow
Write-Host "  (Required for custom target specs and build-std)" -ForegroundColor Gray

try {
    & rustup install nightly 2>&1 | ForEach-Object { Write-Host "  $_" }
    & rustup component add rust-src --toolchain nightly 2>&1 | ForEach-Object { Write-Host "  $_" }
    Write-Host "  Nightly toolchain installed!" -ForegroundColor Green
} catch {
    Write-Host "  WARNING: Could not install nightly." -ForegroundColor Yellow
    Write-Host "  You may need to run this again when internet is available." -ForegroundColor Yellow
}

# --------------------------------------------------------------------------
# Step 3: Check for CeGCC Cross-Compiler
# --------------------------------------------------------------------------
Write-Host ""
Write-Host "[3/4] Checking for CeGCC cross-compiler..." -ForegroundColor Yellow

$cegcc = Get-Command arm-wince-cegcc-gcc -ErrorAction SilentlyContinue
if ($cegcc) {
    Write-Host "  Found CeGCC: $($cegcc.Source)" -ForegroundColor Green
} else {
    Write-Host "  CeGCC not found in PATH." -ForegroundColor Yellow
    Write-Host ""
    Write-Host "  To install CeGCC:" -ForegroundColor Cyan
    Write-Host "  Option A - Download prebuilt:" -ForegroundColor White
    Write-Host "    1. Download from: https://github.com/nicktakis/cegcc/releases" -ForegroundColor Gray
    Write-Host "    2. Extract to C:\CeGCC" -ForegroundColor Gray
    Write-Host "    3. Add C:\CeGCC\bin to your PATH" -ForegroundColor Gray
    Write-Host ""
    Write-Host "  Option B - Build from source:" -ForegroundColor White
    Write-Host "    1. Clone: git clone https://github.com/nicktakis/cegcc.git" -ForegroundColor Gray
    Write-Host "    2. Follow build instructions in the repo" -ForegroundColor Gray
    Write-Host ""
    Write-Host "  Option C - Use Microsoft Visual Studio CE SDK:" -ForegroundColor White
    Write-Host "    1. Install Visual Studio 2005 or 2008" -ForegroundColor Gray
    Write-Host "    2. Install Windows CE 6.0 Platform Builder" -ForegroundColor Gray
    Write-Host "    3. Update .cargo/config.toml with MSVC linker path" -ForegroundColor Gray
}

# --------------------------------------------------------------------------
# Step 4: Check for CE SDK (Microsoft)
# --------------------------------------------------------------------------
Write-Host ""
Write-Host "[4/4] Checking for Microsoft Windows CE SDK..." -ForegroundColor Yellow

$ceSdkPaths = @(
    "C:\Program Files\Windows CE Tools",
    "C:\Program Files (x86)\Windows CE Tools",
    "C:\WINCE600"
)

$sdkFound = $false
foreach ($path in $ceSdkPaths) {
    if (Test-Path $path) {
        Write-Host "  Found CE SDK at: $path" -ForegroundColor Green
        $sdkFound = $true
        break
    }
}

if (-not $sdkFound) {
    Write-Host "  Microsoft CE SDK not found (optional if using CeGCC)" -ForegroundColor Gray
}

# --------------------------------------------------------------------------
# Summary
# --------------------------------------------------------------------------
Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host " Setup Summary" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "  To build for ARM Windows CE 6:" -ForegroundColor White
Write-Host "    cargo +nightly build --release" -ForegroundColor Green
Write-Host ""
Write-Host "  To build for x86 Windows CE 6 (emulator):" -ForegroundColor White
Write-Host "    cargo +nightly build --release --target targets/i586-unknown-wince.json" -ForegroundColor Green
Write-Host ""
Write-Host "  To build an example:" -ForegroundColor White
Write-Host "    cargo +nightly build --example hello_ce --release" -ForegroundColor Green
Write-Host ""
Write-Host "  Output will be in:" -ForegroundColor White
Write-Host "    target\armv4t-unknown-wince\release\" -ForegroundColor Gray
Write-Host ""
