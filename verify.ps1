$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\.elan\bin;$env:Path"
function Assert-Success { if ($LASTEXITCODE -ne 0) {throw "Command failed ($LASTEXITCODE)"} }
cargo run --locked --release
Assert-Success
lean proofs/Ninth.lean
Assert-Success
cargo test --locked --release
Assert-Success
Write-Output 'Op.125 / Lean 4: verified.'
