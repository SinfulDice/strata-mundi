# Usage: package-windows.ps1 <version>. Builds dist/strata-<version>-windows-x86_64.zip.
# The game files are built into strata.exe (D103): no assets/ folder to ship.
param([Parameter(Mandatory)][string]$Version)
$ErrorActionPreference = "Stop"
$stage = "dist/strata-windows"
Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item target/release/strata.exe, README.md, LICENSE, LICENSE-CONTENT $stage
Compress-Archive -Path "$stage/*" -DestinationPath "dist/strata-$Version-windows-x86_64.zip" -Force
