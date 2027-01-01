<#
.SYNOPSIS
    Runs Tiny Voices local verification checks (formatting, types, builds, asset budgets, and tests).
#>
param(
    [switch]$IncludeReleaseBuild,
    [string]$TestAssetsDir = ""
)

$ErrorActionPreference = "Stop"
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:LOCALAPPDATA\llvm\bin;$env:PATH"

Write-Host "==> 1. Frontend type-check, tests, and production bundle" -ForegroundColor Cyan
npm run check
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

npm test
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

npm run build
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$distBytes = (Get-ChildItem -Path "dist" -Recurse -File | Measure-Object -Property Length -Sum).Sum
Write-Host ("    dist/ uncompressed size: {0:N1} KiB" -f ($distBytes / 1024))

Write-Host "==> 2. Rust formatting, clippy, and tests" -ForegroundColor Cyan
cargo fmt --check -p tiny-voices-core -p audio-engine -p speech-engine -p text-processor -p platform -p storage -p model-manager -p benchmark -p tiny-voices -p tiny-voices-tests
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

cargo clippy --workspace --all-targets --no-deps -- -D warnings
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

if (-not [string]::IsNullOrWhiteSpace($TestAssetsDir)) {
    $env:TINY_VOICES_TEST_ASSETS = $TestAssetsDir
}

cargo test --workspace
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

if ($IncludeReleaseBuild) {
    Write-Host "==> 3. Release binary build" -ForegroundColor Cyan
    cargo build --release -p tiny-voices -p benchmark
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

Write-Host "All verification steps succeeded." -ForegroundColor Green
