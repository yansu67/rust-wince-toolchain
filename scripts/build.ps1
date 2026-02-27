# ============================================================================
# Build Script for Rust Windows CE 6.0
# ============================================================================
# Compiles Rust code to ARM ELF, then converts to PE for Windows CE.
#
# Usage:
#   .\scripts\build.ps1                       # Build library (ARM, release)
#   .\scripts\build.ps1 -Example hello_ce     # Build example
#   .\scripts\build.ps1 -Target x86           # Build for x86 CE
#   .\scripts\build.ps1 -Debug                # Debug build
# ============================================================================

param(
    [string]$Example = "",
    [ValidateSet("arm", "x86")]
    [string]$Target = "arm",
    [switch]$Debug
)

$ErrorActionPreference = "Stop"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host " Building Rust for Windows CE 6.0" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan

# Determine target spec
if ($Target -eq "x86") {
    $targetSpec = "targets/i586-unknown-wince.json"
    $targetName = "i586 (x86) Windows CE"
    $targetDir = "i586-unknown-wince"
} else {
    $targetSpec = "targets/armv4t-unknown-wince.json"
    $targetName = "ARMv4T Windows CE"
    $targetDir = "armv4t-unknown-wince"
}

# Build profile
if ($Debug) {
    $profile = ""
    $profileName = "debug"
} else {
    $profile = "--release"
    $profileName = "release"
}

Write-Host ""
Write-Host "  Target:  $targetName" -ForegroundColor White
Write-Host "  Profile: $profileName" -ForegroundColor White
if ($Example) {
    Write-Host "  Example: $Example" -ForegroundColor White
}
Write-Host ""

# Build the command
$cargoArgs = @("+nightly", "build", "-Zjson-target-spec", "--target", $targetSpec)

if ($profile) {
    $cargoArgs += $profile
}

if ($Example) {
    $cargoArgs += @("--example", $Example)
}

Write-Host "[1/2] Compiling Rust..." -ForegroundColor Yellow
Write-Host "  cargo $($cargoArgs -join ' ')" -ForegroundColor Gray
Write-Host ""

# Execute build
& cargo @cargoArgs 2>&1 | ForEach-Object {
    $line = $_.ToString()
    if ($line -match "error") {
        Write-Host "  $line" -ForegroundColor Red
    } elseif ($line -match "warning") {
        Write-Host "  $line" -ForegroundColor Yellow
    } elseif ($line -match "Compiling|Finished") {
        Write-Host "  $line" -ForegroundColor Green
    } else {
        Write-Host "  $line" -ForegroundColor Gray
    }
}

# Check if ELF was produced
$outputDir = "target\$targetDir\$profileName"
if ($Example) {
    $elfFile = "$outputDir\examples\$Example.exe"
} else {
    $elfFile = Get-ChildItem "$outputDir\*.exe" -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty FullName
}

if (-not (Test-Path $elfFile)) {
    Write-Host ""
    Write-Host "========================================" -ForegroundColor Red
    Write-Host " Build Failed!" -ForegroundColor Red
    Write-Host "========================================" -ForegroundColor Red
    Write-Host ""
    Write-Host "  Troubleshooting:" -ForegroundColor Yellow
    Write-Host "    - Nightly not installed? Run: rustup install nightly" -ForegroundColor Gray
    Write-Host "    - rust-src missing? Run: rustup component add rust-src --toolchain nightly" -ForegroundColor Gray
    exit 1
}

# Convert ELF to PE
Write-Host ""
Write-Host "[2/2] Converting ELF to PE (Windows CE)..." -ForegroundColor Yellow

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$elf2pe = Join-Path $scriptDir "elf2pe.ps1"

& powershell -ExecutionPolicy Bypass -File $elf2pe -InputFile $elfFile

if ($Example) {
    $peFile = "$outputDir\examples\${Example}_ce.exe"
} else {
    $peFile = Get-ChildItem "$outputDir\*_ce.exe" -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty FullName
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host " Build Complete!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""
Write-Host "  ELF binary: $elfFile" -ForegroundColor Gray
Write-Host "  PE binary:  $peFile" -ForegroundColor White
Write-Host ""
Write-Host "  Deploy to your CE device:" -ForegroundColor Cyan
Write-Host "    1. Connect device via ActiveSync/WMDC" -ForegroundColor Gray
Write-Host "    2. Copy the *_ce.exe file to device storage" -ForegroundColor Gray
Write-Host "    3. Run on device" -ForegroundColor Gray
