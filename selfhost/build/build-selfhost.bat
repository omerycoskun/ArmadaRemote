@echo off
REM ============================================================================
REM  ArmadaRemote — KENDI SUNUCUNUZA gomulu istemci derlemesi (Windows)
REM ----------------------------------------------------------------------------
REM  Bu betik, derleme aninda ortam degiskenleriyle tum HopToDesk adreslerini
REM  KENDI sunucunuzun adresleriyle degistirir. Boylece uretilen .exe iceride
REM  hicbir hoptodesk.com adresi tasimaz (kaynak varsayilan fallback'ler devre disi).
REM
REM  KULLANIM: Asagidaki 3 degeri kendinize gore doldurun, sonra bu .bat'i calistirin.
REM  Onkosul: Rust toolchain + VCPKG_ROOT (libopus/libvpx) — projenin normal derleme kosulu.
REM ============================================================================

REM --- DOLDURUN ---
set "DOMAIN=KENDI-DOMAININIZ.com"
set "TURN_PASSWORD=BURAYA_GUCLU_TURN_PAROLASI"
REM ----------------

REM Kendi sunucu adresleri (derlemeye gomulur):
set "ARMADA_API_URL=https://api.%DOMAIN%/"
set "ARMADA_DASHBOARD_URL=https://dashboard.%DOMAIN%/api"
set "ARMADA_DASHBOARD_WS=wss://dashboard.%DOMAIN%/socket.io/"
set "ARMADA_TURN_SERVER=turn.%DOMAIN%:3478:armada:%TURN_PASSWORD%"
set "ARMADA_UPDATE_WIN64=https://download.%DOMAIN%/ArmadaRemote-win64.exe"
set "ARMADA_UPDATE_WIN32=https://download.%DOMAIN%/ArmadaRemote-win32.exe"
set "ARMADA_UPDATE_ARM64=https://download.%DOMAIN%/ArmadaRemote-arm64.exe"

echo === ArmadaRemote self-host derleme ===
echo API      : %ARMADA_API_URL%
echo TURN     : turn.%DOMAIN%:3478
echo.

cargo build --release
if %ERRORLEVEL% NEQ 0 (
  echo.
  echo DERLEME HATASI. VCPKG_ROOT ayarli mi? ^(libopus/libvpx gerekir^)
  exit /b 1
)
echo.
echo TAMAM: target\release\ArmadaRemote.exe kendi sunucunuza gomulu olarak uretildi.
