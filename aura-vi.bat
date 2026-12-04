@echo off
chcp 65001 >nul
setlocal EnableExtensions
set "AURA_LANG=vi"
cd /d "%~dp0"
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
set "EXE=%~dp0target\release\aura-theme.exe"

if not exist "%EXE%" (
    echo [Aura] Đang biên dịch lần đầu, vui lòng chờ...
    cargo build --release || goto :err
)

if not "%~1"=="" (
    "%EXE%" %*
    exit /b %ERRORLEVEL%
)

:menu
cls
echo ======================================================
echo   Aura Theme Studio v1.0.0  (Tùy biến Antigravity)
echo ======================================================
echo   [1] Cài đặt trọn gói từ A-Z (Khuyên dùng lần đầu)
echo       Tự cài chạy ngầm, kết nối, chọn màu ^& ảnh nền
echo   [2] Mở thư mục ảnh nền (bỏ bất kỳ ảnh nào vào là tự nhận)
echo   [3] Đổi màu giao diện (8 mẫu tối/sáng)
echo   [4] Chỉnh độ tối nền ^& độ mờ ảnh
echo   [5] Xóa ảnh nền (về nền màu mặc định)
echo   [6] Kiểm tra ^& Sửa lỗi kết nối Antigravity
echo   [7] Gỡ cài đặt hoàn toàn (về giao diện gốc)
echo   [0] Thoát
echo ======================================================
set /p "CH=Chọn chức năng (1-7 hoặc 0): "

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
echo Nhấn phím bất kỳ để tiếp tục...
pause >nul
exit /b 0

:err
echo [Aura] Chưa cài Rust hoặc lỗi biên dịch. Tải tại https://rustup.rs/
call :wait
exit /b 1
