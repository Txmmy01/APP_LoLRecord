@echo off
setlocal
cd /d "%~dp0"
echo ==========================================
echo          LoLRecord - Windows Build
echo ==========================================
where node >nul 2>nul || (echo [FEHLER] Node.js 20+ fehlt. https://nodejs.org & pause & exit /b 1)
where npm >nul 2>nul || (echo [FEHLER] npm fehlt. & pause & exit /b 1)
where rustc >nul 2>nul || (echo [FEHLER] Rust fehlt. https://rustup.rs & pause & exit /b 1)
where cargo >nul 2>nul || (echo [FEHLER] Cargo fehlt. & pause & exit /b 1)
where ffmpeg >nul 2>nul
if errorlevel 1 (
  echo [INFO] Installiere FFmpeg via winget...
  where winget >nul 2>nul && winget install --id Gyan.FFmpeg --exact --accept-package-agreements --accept-source-agreements
  if errorlevel 1 echo [WARNUNG] FFmpeg bitte manuell installieren: https://ffmpeg.org/download.html
)
echo [1/4] Installiere Frontend-Abhaengigkeiten...
call npm install || goto :error
echo [2/4] Installiere Tauri CLI...
call cargo install tauri-cli --version "^2" --locked
if errorlevel 1 echo [INFO] Tauri CLI wird alternativ ueber npm verwendet.
echo [3/4] Baue LoLRecord...
call npx tauri build
if errorlevel 1 goto :error
echo [4/4] Suche Installer...
if not exist release mkdir release
for %%F in (src-tauri\target\release\bundle\nsis\*.exe) do copy /Y "%%F" release\ >nul
for %%F in (src-tauri\target\release\bundle\msi\*.msi) do copy /Y "%%F" release\ >nul
if exist src-tauri\target\release\lolrecord.exe copy /Y src-tauri\target\release\lolrecord.exe release\
echo.
echo Fertig. Artefakte befinden sich im Ordner release\
pause
exit /b 0
:error
echo.
echo [FEHLER] Build fehlgeschlagen. Ausgabe oben pruefen.
pause
exit /b 1