param(
    [string]$Output = "RenPy-ModForge-v2.exe"
)

$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

$cargo = Get-Command cargo -ErrorAction SilentlyContinue
if (-not $cargo) {
    Write-Error "cargo не найден. Установи Rust: https://rustup.rs/"
}

Write-Host "Сборка release..." -ForegroundColor Cyan
& $cargo.Source build --release
if ($LASTEXITCODE -ne 0) {
    Write-Error "cargo build завершился с ошибкой $LASTEXITCODE"
}

$source = Join-Path $PSScriptRoot "target\release\renpy-modforge.exe"
if (-not (Test-Path -LiteralPath $source)) {
    Write-Error "Не найден $source"
}

$destination = Join-Path $PSScriptRoot $Output
Copy-Item -LiteralPath $source -Destination $destination -Force
Write-Host ""
Write-Host "Готово: $destination" -ForegroundColor Green
Write-Host ("Размер: {0:N0} байт" -f (Get-Item -LiteralPath $destination).Length)
Write-Host ("SHA-256: {0}" -f (Get-FileHash -Algorithm SHA256 -LiteralPath $destination).Hash)
