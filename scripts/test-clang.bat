@echo off
call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
"C:\Program Files\LLVM\bin\clang.exe" -I C:\vcpkg\installed\x64-windows-static\include -target x86_64-pc-windows-msvc -std=c99 -E "%~dp0..\libs\scrap\src\bindings\vpx_ffi.h" > "%TEMP%\vpx_preprocessed.h" 2>&1
findstr /C:"g_w" "%TEMP%\vpx_preprocessed.h" | more +0
