@echo off
setlocal EnableExtensions
set "AURA_LANG=en"
cd /d "%~dp0"
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
set "EXE=%~dp0target\release\aura-theme.exe"

if not exist "%EXE%" (
    echo [Aura] Building release binary...
    cargo build --release || goto :err
)

if not "%~1"=="" (
    "%EXE%" %*
    exit /b %ERRORLEVEL%
)

:menu
cls
echo ======================================================
echo   Aura Theme Studio v1.0.0  (Antigravity Customizer)
echo ======================================================
echo   [1] All-in-One Setup (Recommended for first time)
echo       Install, connect Antigravity, pick theme ^& image
echo   [2] Open Wallpapers Folder (drop any image to auto-apply)
echo   [3] Switch Color Theme (8 Dark / Light presets)
echo   [4] Adjust Backdrop Dim ^& Wallpaper Blur
echo   [5] Remove Custom Wallpaper
echo   [6] Check ^& Repair Antigravity Connection
echo   [7] Uninstall Completely (Restore original UI)
echo   [0] Exit
echo ======================================================
set /p "CH=Select option (1-7 or 0): "

if "%CH%"=="1" ("%EXE%" setup & call :wait & goto :menu)
if "%CH%"=="2" ("%EXE%" wallpaper & call :wait & goto :menu)
if "%CH%"=="3" ("%EXE%" theme & call :wait & goto :menu)
if "%CH%"=="4" ("%EXE%" adjust & call :wait & goto :menu)
if "%CH%"=="5" ("%EXE%" clear-wallpaper & call :wait & goto :menu)
if "%CH%"=="6" ("%EXE%" repair & call :wait & goto :menu)
if "%CH%"=="7" ("%EXE%" uninstall & call :wait & goto :menu)
if "%CH%"=="0" exit /b 0
goto :menu

:wait
echo.
echo Press any key to continue...
pause >nul
exit /b 0

:err
echo [Aura] Rust toolchain not found or build failed. Install https://rustup.rs/
call :wait
exit /b 1
