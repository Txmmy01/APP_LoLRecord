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

where ffmpeg >nul 2>nul
if errorlevel 1 (
  echo [WARNUNG] FFmpeg fehlt. Es wird fuer die Aufnahme benoetigt, nicht fuer den Build.
  where winget >nul 2>nul
  if not errorlevel 1 (
    choice /M "FFmpeg jetzt mit winget installieren"
    if not errorlevel 2 winget install --id Gyan.FFmpeg --exact --accept-package-agreements --accept-source-agreements
  )
)

echo [1/4] Installiere Frontend-Abhaengigkeiten...
call npm install
if errorlevel 1 goto :error

echo [2/4] Erzeuge Windows-App und Installer...
call npx tauri build
if errorlevel 1 goto :error

echo [3/4] Sammle Release-Dateien...
if exist release rmdir /S /Q release
mkdir release
if exist "src-tauri\target\release\bundle\nsis" copy /Y "src-tauri\target\release\bundle\nsis\*.exe" release\ >nul
if exist "src-tauri\target\release\bundle\msi" copy /Y "src-tauri\target\release\bundle\msi\*.msi" release\ >nul
if exist "src-tauri\target\release\lolrecord.exe" copy /Y "src-tauri\target\release\lolrecord.exe" release\ >nul

dir /b release\*.exe >nul 2>nul
if errorlevel 1 (
  dir /b release\*.msi >nul 2>nul
  if errorlevel 1 (
    echo [FEHLER] Es wurden keine Installer erzeugt.
    goto :error
  )
)

echo [4/4] Erzeuge ZIP-Paket...
powershell -NoProfile -ExecutionPolicy Bypass -Command "Compress-Archive -Path 'release\*' -DestinationPath 'LoLRecord-Windows.zip' -Force"
if errorlevel 1 goto :error

echo.
echo Fertig. EXE/MSI: release\
echo ZIP: LoLRecord-Windows.zip
if not exist release\*.exe if not exist release\*.msi echo [WARNUNG] Installer fehlen, bitte Build-Ausgabe pruefen.
pause
exit /b 0

:error
echo.
echo [FEHLER] Build fehlgeschlagen. Ausgabe oben pruefen.
pause
exit /b 1
