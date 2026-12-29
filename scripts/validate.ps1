$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)

function Invoke-Step {
    param([string]$Name, [scriptblock]$Action)
    Write-Host "`n===== $Name =====" -ForegroundColor Cyan
    & $Action
    if ($LASTEXITCODE -ne 0) {
        throw "$Name failed (exit code $LASTEXITCODE)"
    }
    Write-Host "[PASS] $Name" -ForegroundColor Green
}

Invoke-Step "Formatting" { cargo fmt --all -- --check }
Invoke-Step "Unit tests" { cargo test }
Invoke-Step "WASM check" { cargo check --target wasm32-unknown-unknown }
Invoke-Step "Clippy" { cargo clippy --all-targets --target wasm32-unknown-unknown -- -D warnings }
Invoke-Step "Release build" { trunk build --release }

Write-Host "`nAll validation steps passed." -ForegroundColor Green
