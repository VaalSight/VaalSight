@echo off
chcp 65001 >nul
echo === VaalSight Pure Rust Native Build (1 binario · 0%% GPU · Zero Browser/WebView) ===
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"

where cargo >nul 2>&1
if errorlevel 1 (
  echo [ERRO] cargo nao encontrado no PATH. Feche e reabra o terminal ou reinstale Rustup.
  exit /b 1
)

pushd vaalsight-rs
echo.
echo [1/2] Rodando testes unitarios Rust (cargo test)...
cargo test
if errorlevel 1 (
  popd
  echo [ERRO] Falha nos testes Rust!
  exit /b 1
)

echo.
echo [2/2] Compilando binario release otimizado (cargo build --release)...
cargo build --release
if errorlevel 1 (
  popd
  echo [ERRO] Falha no build Rust!
  exit /b 1
)
popd

if not exist "dist" mkdir "dist"
copy /Y "vaalsight-rs\target\release\VaalSight.exe" "dist\VaalSight-v5.0.0-Setup.exe" >nul

echo.
echo === BUILD RUST CONCLUIDO ===
for %%I in ("dist\VaalSight-v5.0.0-Setup.exe") do echo Tamanho do binario: %%~zI bytes
echo Arquivo pronto em: dist\VaalSight-v5.0.0-Setup.exe
