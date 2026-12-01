@echo off
setlocal
call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat"
if errorlevel 1 (
  echo MSVC ortami bulunamadi.
  exit /b 1
)
set VCPKG_ROOT=C:\vcpkg
set CARGO_TARGET_DIR=%~dp0..\target
cd /d "%~dp0.."
if not exist target\packfolder.exe (
  echo packfolder.exe bulunamadi. Sciter SDK indirin.
  exit /b 1
)
rem Donanim H264/H265 (hwcodec) icin: FFmpeg vcpkg'de kurulu olmali
rem (ffmpeg[avcodec,avformat,swscale,swresample,nvcodec,amf,qsv]:x64-windows-static)
rem ve statik CRT gerekir (hwcodec /MT ile derleniyor).
set "RUSTFLAGS=-C target-feature=+crt-static"
cargo build --release --features packui,hwcodec
if errorlevel 1 exit /b 1
if not exist dist mkdir dist
copy /Y target\release\ArmadaRemote.exe dist\ArmadaRemote.exe >nul
copy /Y target\sciter.dll dist\sciter.dll >nul
echo.
echo Hazir: %~dp0..\dist\ArmadaRemote.exe
exit /b 0
