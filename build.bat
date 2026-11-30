@echo off
setlocal EnableExtensions
cd /d "%~dp0"
echo ==========================================
echo          LoLRecord - Windows Build
echo ==========================================

where node >nul 2>nul || (echo [FEHLER] Node.js 20+ fehlt. https://nodejs.org & pause & exit /b 1)
where npm >nul 2>nul || (echo [FEHLER] npm fehlt. & pause & exit /b 1)
where rustc >nul 2>nul || (echo [FEHLER] Rust stable fehlt. https://rustup.rs & pause & exit /b 1)
where cargo >nul 2>nul || (echo [FEHLER] Cargo fehlt. & pause & exit /b 1)

echo [1/4] Installiere Frontend-Abhaengigkeiten...
call npm install
if errorlevel 1 goto :error

echo [2/4] Lade FFmpeg fuer das App-Paket...
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\fetch-ffmpeg.ps1
if errorlevel 1 goto :error

echo [3/4] Erzeuge Windows-App und Installer...
call npx tauri build
if errorlevel 1 goto :error

echo [4/4] Sammle Release-Dateien...
if exist release rmdir /S /Q release
mkdir release
if exist "src-tauri\target\release\bundle\nsis" copy /Y "src-tauri\target\release\bundle\nsis\*.exe" release\ >nul
if exist "src-tauri\target\release\bundle\msi" copy /Y "src-tauri\target\release\bundle\msi\*.msi" release\ >nul
if exist "src-tauri\target\release\lolrecord.exe" copy /Y "src-tauri\target\release\lolrecord.exe" release\ >nul
if exist "src-tauri\resources\ffmpeg" xcopy /E /I /Y "src-tauri\resources\ffmpeg" "release\resources\ffmpeg" >nul
if exist "src-tauri\resources\ffmpeg-LICENSE.txt" copy /Y "src-tauri\resources\ffmpeg-LICENSE.txt" release\resources\ >nul

dir /b release\*.exe >nul 2>nul
if errorlevel 1 (
  dir /b release\*.msi >nul 2>nul
  if errorlevel 1 (
    echo [FEHLER] Es wurden keine Installer erzeugt.
    goto :error
  )
)

powershell -NoProfile -ExecutionPolicy Bypass -Command "Compress-Archive -Path 'release\*' -DestinationPath 'LoLRecord-Windows.zip' -Force"
if errorlevel 1 goto :error

echo.
echo Fertig. Die App enthaelt FFmpeg bereits.
echo EXE/MSI: release\
echo ZIP: LoLRecord-Windows.zip
pause
exit /b 0

:error
echo.
echo [FEHLER] Build fehlgeschlagen. Ausgabe oben pruefen.
pause
exit /b 1
