$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\.elan\bin;$env:Path"
& .\verify.ps1
cargo build --locked --lib --target wasm32-unknown-unknown --release
if ($LASTEXITCODE -ne 0) {throw 'Wasm failed'}
python bind.py
if ($LASTEXITCODE -ne 0) {throw 'Packaging failed'}
rustc --edition 2021 -C opt-level=s -C strip=symbols ui/launch.rs -o Beethoven.exe
if ($LASTEXITCODE -ne 0) {throw 'Native build failed'}
