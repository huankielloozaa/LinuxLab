$ErrorActionPreference = "Stop"
$projectRoot = Split-Path -Parent $PSScriptRoot

Push-Location $projectRoot
try {
    wasm-pack build crates/wasm --target web --out-dir ../../web/pkg --release --locked
    if ($LASTEXITCODE -ne 0) {
        throw "wasm-pack failed with exit code $LASTEXITCODE"
    }

    $frontend = @("web/main.js", "web/styles.css")
    $wasm = @("web/pkg/linux_lab_wasm.js", "web/pkg/linux_lab_wasm_bg.wasm")
    $hashes = ($frontend + $wasm) | ForEach-Object { (Get-FileHash -LiteralPath $_).Hash }
    $hashStream = [System.IO.MemoryStream]::new([System.Text.Encoding]::ASCII.GetBytes(($hashes -join "")))
    try {
        $version = (Get-FileHash -InputStream $hashStream).Hash.Substring(0, 24).ToLowerInvariant()
    } finally {
        $hashStream.Dispose()
    }

    $assetUrl = "./assets/$version"
    $assets = "$projectRoot/dist/assets/$version"
    New-Item -ItemType Directory -Path "$assets/pkg" -Force | Out-Null
    Copy-Item -LiteralPath $frontend -Destination $assets
    Copy-Item -LiteralPath $wasm -Destination "$assets/pkg"

    $html = Get-Content -LiteralPath "web/index.html" -Raw -Encoding UTF8
    if (-not $html.Contains('href="./styles.css"') -or -not $html.Contains('src="./main.js"')) {
        throw "The HTML entry point is missing the expected stylesheet or JavaScript link."
    }
    $html = $html.Replace('href="./styles.css"', ('href="{0}/styles.css"' -f $assetUrl))
    $html = $html.Replace('src="./main.js"', ('src="{0}/main.js"' -f $assetUrl))
    [System.IO.File]::WriteAllText("$projectRoot/dist/index.html", $html)
    Write-Host "Production build created in dist/ with assets $version."
} finally {
    Pop-Location
}
