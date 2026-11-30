# LoLRecord

Ein einfacher Windows-Bildschirmrecorder. Keine Anmeldung, kein Cloud-Konto und keine separate FFmpeg-Installation.

## Funktionen

- Bildschirmaufnahme unter Windows
- Optionale Webcam-Einblendung
- Start, Pause und Stop
- 1x, 2x, 4x, 8x und 16x Geschwindigkeit
- MP4-Ausgabe (H.264)
- 15, 24, 30 oder 60 FPS
- Alt+R: Aufnahme starten/stoppen
- Alt+P: Pause/Fortsetzen

## Installation

Die fertige Windows-App enthält FFmpeg bereits. Auf dem Ziel-PC muss FFmpeg nicht installiert und der PATH nicht angepasst werden.

Lade den Windows-Installer aus dem GitHub-Release herunter und installiere LoLRecord wie eine normale Windows-App.

## Selbst bauen

Voraussetzungen für den Entwickler-PC: Windows 10/11, Node.js 20+, Rust stable mit MSVC Build Tools und WebView2 Runtime.

```powershell
npm install
./scripts/fetch-ffmpeg.ps1
npx tauri build
```

Oder build.bat starten. Das Skript lädt FFmpeg automatisch herunter, legt es als App-Ressource bei und erstellt Installer und ZIP. FFmpeg wird nur während des Builds heruntergeladen; Nutzer müssen es nicht selbst installieren.

FFmpeg wird unter der mitgelieferten Lizenz weitergegeben. Lizenzhinweise liegen der App unter resources/ffmpeg-LICENSE.txt bei.

## Noch nicht enthalten

- Systemaudio und Mikrofonaufnahme
- Auswahl einzelner Fenster oder Bildschirmausschnitte
- Webcam-Größe und -Position einstellen

Aufnahmen werden lokal auf dem PC verarbeitet und gespeichert.
