# Usage: package-windows-msi.ps1 <version>. Builds dist/strata-<version>-windows-x86_64.msi
# (needs cargo-wix and the WiX toolset).
param([Parameter(Mandatory)][string]$Version)
$ErrorActionPreference = "Stop"
cargo wix --nocapture --package strata-app --no-build `
    --output "dist/strata-$Version-windows-x86_64.msi"
if ($LASTEXITCODE -ne 0) { throw "cargo wix failed" }
