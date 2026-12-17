@echo off
setlocal
cd /d "%~dp0"
echo Building Lumunia in release mode...
cargo build --release
if errorlevel 1 (
  echo.
  echo Build failed. Check the Rust and Visual Studio C++ Build Tools installation.
  pause
  exit /b 1
)
echo.
echo Build successful: target\release\lumunia.exe
start "" "%CD%\target\release"
pause
