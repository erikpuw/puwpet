$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    $meta = cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
    $version = ($meta.packages | Where-Object name -eq 'puwpet').version
    $release = Join-Path $meta.target_directory 'release'

    cargo test --locked --workspace
    if ($LASTEXITCODE -ne 0) { throw 'Tests failed' }
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'App build failed' }
    $env:PUWPET_PAYLOAD = Join-Path $release 'puwpet.exe'
    try {
        cargo build --release --locked -p puwpet-setup
        if ($LASTEXITCODE -ne 0) { throw 'Installer build failed' }
    } finally { Remove-Item Env:PUWPET_PAYLOAD }

    New-Item -ItemType Directory -Force dist | Out-Null
    $setup = "dist\puwpet-setup-v$version-x64.exe"
    Copy-Item -Force (Join-Path $release 'puwpet-setup.exe') $setup
    Copy-Item -Force LICENSE, THIRD-PARTY-LICENSES.md dist
    Get-FileHash $setup -Algorithm SHA256
} finally { Pop-Location }
