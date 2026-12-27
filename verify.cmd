@echo off
setlocal
pushd "%~dp0"
set "PATH=%USERPROFILE%\.cargo\bin;%USERPROFILE%\.elan\bin;%PATH%"
cargo run --locked --release || goto :failed
lean proofs/Ninth.lean || goto :failed
cargo test --locked --release || goto :failed
echo Op. 125 / Lean 4: VERIFIED
popd
if /i not "%~1"=="--quiet" pause
exit /b 0
:failed
echo FAILED
popd
if /i not "%~1"=="--quiet" pause
exit /b 1
