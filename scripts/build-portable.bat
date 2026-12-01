@echo off
setlocal
call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat"
if errorlevel 1 (
  echo MSVC ortami bulunamadi.
  exit /b 1
)
set VCPKG_ROOT=C:\vcpkg
set ROOT=%~dp0..
set CARGO_TARGET_DIR=%ROOT%\target
cd /d "%ROOT%"

echo [1/5] Ana uygulama derleniyor...
call "%~dp0build-windows-release.bat"
if errorlevel 1 exit /b 1

echo [2/5] Portable paket hazirlaniyor...
set STAGING=%ROOT%\libs\portable\staging
if exist "%STAGING%" rmdir /s /q "%STAGING%"
mkdir "%STAGING%"
copy /Y "%ROOT%\target\release\ArmadaRemote.exe" "%STAGING%\ArmadaRemote.exe" >nul
copy /Y "%ROOT%\target\sciter.dll" "%STAGING%\sciter.dll" >nul

echo [3/5] data.bin olusturuluyor...
python -c "import brotli" 2>nul
if errorlevel 1 (
  echo Python brotli modulu gerekli: pip install brotli
  exit /b 1
)
python "%ROOT%\libs\portable\generate.py" -f "%STAGING%" -o "%ROOT%\libs\portable" -e "%STAGING%\ArmadaRemote.exe"
if errorlevel 1 exit /b 1

echo [4/5] Destek EXE derleniyor...
set CARGO_TARGET_DIR=%ROOT%\libs\portable\target
cd /d "%ROOT%\libs\portable"
cargo build --release --manifest-path "%ROOT%\libs\portable\Cargo.toml" --features destek --bin ArmadaRemote-Destek
if errorlevel 1 exit /b 1

echo [5/5] Musteri EXE derleniyor...
cargo build --release --manifest-path "%ROOT%\libs\portable\Cargo.toml" --features musteri --bin ArmadaRemote-Musteri
if errorlevel 1 exit /b 1

if not exist "%ROOT%\dist" mkdir "%ROOT%\dist"
copy /Y "%ROOT%\libs\portable\target\release\ArmadaRemote-Destek.exe" "%ROOT%\dist\ArmadaRemote-Destek.exe" >nul
copy /Y "%ROOT%\libs\portable\target\release\ArmadaRemote-Musteri.exe" "%ROOT%\dist\ArmadaRemote-Musteri.exe" >nul
copy /Y "%ROOT%\dist\ArmadaRemote-Destek.exe" "%USERPROFILE%\Desktop\ArmadaRemote-Destek.exe" >nul
copy /Y "%ROOT%\dist\ArmadaRemote-Musteri.exe" "%USERPROFILE%\Desktop\ArmadaRemote-Musteri.exe" >nul
if exist "%ROOT%\dist\ArmadaRemote.exe" del /F /Q "%ROOT%\dist\ArmadaRemote.exe" >nul 2>&1

echo.
echo Hazir - masaustune kopyalandi:
echo   %USERPROFILE%\Desktop\ArmadaRemote-Destek.exe
echo   %USERPROFILE%\Desktop\ArmadaRemote-Musteri.exe
exit /b 0
