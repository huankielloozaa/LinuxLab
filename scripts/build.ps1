$ErrorActionPreference = "Stop"
$projectRoot = Split-Path -Parent $PSScriptRoot

Push-Location $projectRoot
try {
    wasm-pack build crates/wasm --target web --out-dir ../../web/pkg --release --locked
    if ($LASTEXITCODE -ne 0) {
        throw "wasm-pack failed with exit code $LASTEXITCODE"
    }
    if (Test-Path "$projectRoot/dist") {
        Remove-Item -Recurse -Force -LiteralPath "$projectRoot/dist"
    }
    New-Item -ItemType Directory -Path "$projectRoot/dist/pkg" -Force | Out-Null
    Copy-Item "$projectRoot/web/index.html", "$projectRoot/web/main.js", "$projectRoot/web/styles.css" -Destination "$projectRoot/dist"
    Copy-Item "$projectRoot/web/pkg/linux_lab_wasm.js", "$projectRoot/web/pkg/linux_lab_wasm_bg.wasm" -Destination "$projectRoot/dist/pkg"
    Write-Host "Production build created in dist/."
} finally {
    Pop-Location
}
