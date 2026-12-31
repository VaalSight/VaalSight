@echo off
chcp 65001 >nul
echo === VaalSight v1.0.0 Pure Rust Native Build (1 binary · 0%% GPU · Zero Browser/WebView) ===
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"

where cargo >nul 2>&1
if errorlevel 1 (
  echo [ERROR] cargo not found in PATH. Reopen your terminal or reinstall Rustup.
  exit /b 1
)

pushd vaalsight-rs
echo.
echo [1/2] Running Rust unit tests (cargo test --locked)...
set "RUSTFLAGS=-D warnings"
cargo test --locked
if errorlevel 1 (
  popd
  echo [ERROR] Rust tests failed!
  exit /b 1
)

echo.
echo [2/2] Building deterministic release binary (cargo build --release --locked)...
set "RUSTFLAGS=-D warnings -Clink-arg=/Brepro -Clink-arg=/OPT:REF -Clink-arg=/OPT:ICF -Clink-arg=/DEBUG:NONE -Clink-arg=/EMITVOLATILEMETADATA:NO"
cargo build --release --locked
if errorlevel 1 (
  popd
  echo [ERROR] Rust release build failed!
  exit /b 1
)
popd

if not exist "dist" mkdir "dist"
copy /Y "vaalsight-rs\target\release\VaalSight.exe" "dist\VaalSight.exe" >nul

echo.
echo === RUST BUILD COMPLETE ===
for %%I in ("dist\VaalSight.exe") do echo Binary size: %%~zI bytes (budget: ^< 972800 bytes)
echo Output ready at: dist\VaalSight.exe
