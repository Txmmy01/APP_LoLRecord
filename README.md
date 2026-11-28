# LoLRecord

LoLRecord ist ein Windows-Desktop-Recorder auf Basis von Tauri 2, Rust und FFmpeg.

## Aktueller Funktionsumfang

- Bildschirmaufnahme des gesamten Windows-Desktops (FFmpeg `gdigrab`).
- Optionale Webcam als Picture-in-Picture unten rechts; verfügbare DirectShow-Kameras werden erkannt.
- Start, Pause, Fortsetzen und Stoppen.
- Dynamische Geschwindigkeit 1x / 2x / 4x / 8x / 16x. Geschwindigkeitswechsel und Pausen werden als getrennte Segmente aufgenommen und beim Stoppen zu einer MP4 zusammengefügt; Pausen werden aus dem Video entfernt.
- MP4/H.264-Ausgabe mit finalem FFmpeg-Remux/Encode.
- Globale Hotkeys: Alt+R (Start/Stop), Alt+P (Pause/Fortsetzen).
- Bildrate 15 / 24 / 30 / 60 FPS.
- Ausgabeordner und Bildrate werden lokal gespeichert.
- Moderne deutsche Desktop-Oberfläche; Aufnahmen werden lokal verarbeitet.

## Noch nicht enthalten

- Systemaudio und separates Mikrofon-Mixing.
- Einstellbare Hotkey-Kombinationen (aktuell Alt+R und Alt+P).
- Webcam-Größen-/Positionseditor.
- Auswahl einzelner Fenster oder frei definierter Bildschirmbereiche.

Diese Punkte werden nicht als fertig ausgegeben, solange sie nicht implementiert und auf Windows getestet sind.

## Voraussetzungen

- Windows 10/11 x64
- Node.js 20 oder neuer
- Rust stable (MSVC-Toolchain)
- Visual Studio Build Tools mit C++ Desktop-Workload
- WebView2 Runtime
- FFmpeg im PATH (Build-Skript versucht die Installation via winget)

## Start im Entwicklungsmodus

```powershell
npm install
npx tauri dev
```

## Windows-Build

Doppelklick auf `build.bat`. Das Skript installiert die npm-Abhängigkeiten, prüft/versucht FFmpeg via winget bereitzustellen und erzeugt die Tauri-App samt NSIS- und MSI-Installer. Die erzeugten Pakete werden nach `release\` kopiert.

Alternativ:

```powershell
npm install
npx tauri build
```

## Bedienung

1. FFmpeg installieren bzw. sicherstellen, dass `ffmpeg.exe` im PATH liegt.
2. LoLRecord starten und optional eine Webcam auswählen.
3. FPS und Ausgabeordner wählen.
4. Aufnahme starten. Alt+P pausiert/setzt fort; Alt+R beendet oder startet.
5. Während der Aufnahme das Tempo wechseln. Beim Stoppen wird die finale MP4 erstellt.

Die Webcam wird über FFmpeg DirectShow angesprochen. Falls eine Kamera nicht in der Liste erscheint, prüfe die Windows-Kamera-Berechtigungen und ob eine andere Anwendung sie exklusiv verwendet.

## Projektstruktur

- `src/`: UI und lokale Einstellungen
- `src-tauri/src/main.rs`: Tauri-Kommandos und globale Hotkeys
- `src-tauri/src/recorder.rs`: Aufnahmezustand, FFmpeg-Segmente und MP4-Finalisierung
- `build.bat`: Windows-Build und Installer-Kopie
- `.github/workflows/windows-build.yml`: Windows-CI

## Hinweise

Die erste Aufnahme benötigt einen funktionierenden FFmpeg-Build mit `gdigrab`, `dshow` und dem Encoder `libx264`. Bei Konflikten mit Alt+R/Alt+P kann die Registrierung durch eine andere Anwendung scheitern. Die App bleibt in diesem Fall bedienbar über die Oberfläche.

Es liegt noch kein auf einem Windows-Rechner verifizierter Release-Installer vor. CI baut die Windows-Pakete bei Pushes auf dem Entwicklungsbranch.
