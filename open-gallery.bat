@echo off
setlocal

set "ROOT=%~dp0"
set "MODE=%~1"

if /I "%MODE%"=="gpu" goto open_gpu
if /I "%MODE%"=="web" goto open_web
if /I "%MODE%"=="term" goto open_term

echo ==================================================
echo   OreUI-NSH Component Gallery Launcher
echo ==================================================
echo   [1] GPU Native Window  (NSH Win32 + Direct2D) [Default]
echo   [2] Web Preview        (gallery\preview.html)
echo   [3] Terminal Preview   (cargo run --example gallery_terminal)
echo ==================================================
set "CHOICE="
set /p "CHOICE=Select mode [1/2/3, Enter for 1]: "
if "%CHOICE%"=="" set "CHOICE=1"

if "%CHOICE%"=="1" goto open_gpu
if "%CHOICE%"=="2" goto open_web
if "%CHOICE%"=="3" goto open_term

echo Invalid choice: %CHOICE%
pause
exit /b 1

:open_gpu
echo.
echo [OreUI-NSH] Starting GPU Native Gallery (GPUI)...
cd /d "%ROOT%gallery-gpu"
set "RUST_LOG=info"
set "RUST_BACKTRACE=1"
cargo run
set "ERR=%errorlevel%"
echo.
echo [OreUI-NSH] Exited with code %ERR%.
pause
exit /b %ERR%

:open_web
echo.
echo [OreUI-NSH] Opening %ROOT%gallery\preview.html ...
start "" "%ROOT%gallery\preview.html"
pause
exit /b 0

:open_term
echo.
cd /d "%ROOT%"
cargo run --example gallery_terminal
set "ERR=%errorlevel%"
echo.
echo [OreUI-NSH] Exited with code %ERR%.
pause
exit /b %ERR%
