$ErrorActionPreference = "Stop"
$projectRoot = Split-Path -Parent $PSScriptRoot
& "$PSScriptRoot/build.ps1"

if (Test-Path "$projectRoot/.preview") {
    Remove-Item -Recurse -Force -LiteralPath "$projectRoot/.preview"
}
New-Item -ItemType Directory -Path "$projectRoot/.preview/linux-lab" -Force | Out-Null
Copy-Item -Recurse "$projectRoot/dist/*" -Destination "$projectRoot/.preview/linux-lab"

Write-Host "Open http://localhost:8080/linux-lab/"
cargo run --locked -p linux-lab-dev-server -- "$projectRoot/.preview" 8080
