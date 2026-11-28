# LoLRecord

LoLRecord is a Windows-first recording application designed to produce a finished MP4 directly during capture. The project is being developed on the `develop/tauri-foundation` branch; `main` is intentionally left untouched while the foundation is built.

## Product goals

- Capture a display, a webcam, or a combined screen + webcam composition.
- Start, stop, pause, and resume recording.
- Change timelapse speed while recording (1x / 2x / 4x / 8x / 16x).
- Configurable global Windows hotkeys.
- Configurable output folder, resolution, frame rate, and recording sources.
- Produce a finalized MP4 without requiring a separate editing step.
- Ship a reproducible Windows build with an installer and a `build.bat`.

## Architecture

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the proposed capture pipeline and [docs/ROADMAP.md](docs/ROADMAP.md) for implementation milestones.

The selected foundation is Tauri 2 + Rust for the Windows desktop shell and native control layer. The capture/encoding backend will be selected and validated against Windows capture APIs and FFmpeg capabilities before claiming full recording support.

## Build status

**Foundation / planning phase.** This repository does not yet contain a runnable application or installer. A successful Windows build and real-device recording tests are required before a release can be called complete.

## Development

The target build environment is Windows 10/11 x64. The build script will bootstrap supported prerequisites where possible and clearly report any prerequisite that Windows cannot install automatically (for example, required system components or a pending restart).
