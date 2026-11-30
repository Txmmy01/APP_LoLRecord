# Implementation roadmap

## Milestone 0 — Product and architecture foundation
- [x] Inspect the existing repository.
- [x] Create an isolated development branch.
- [x] Document the target behavior and architecture constraints.

## Milestone 1 — Native desktop shell
- [x] Tauri 2 + Rust + TypeScript UI project.
- [x] Local settings persistence for output folder, FPS and webcam selection.
- [x] Global shortcuts Alt+R and Alt+P (fixed defaults).
- [x] Windows build and installer pipeline (build.bat, NSIS/MSI targets, CI workflow).

## Milestone 2 — Capture MVP
- [x] Display capture via FFmpeg gdigrab.
- [x] Optional webcam capture via DirectShow with picture-in-picture composition.
- [ ] System audio and microphone capture/mixing.
- [x] Start / stop / pause / resume state machine.
- [x] MP4 output and temporary MKV segments.

## Milestone 3 — Timeline and composition
- [x] Dynamic speed changes (1x / 2x / 4x / 8x / 16x) via timestamped segments.
- [x] Remove paused intervals from the final timeline.
- [x] Webcam picture-in-picture composition (fixed lower-right position and size).
- [ ] Audio/video synchronization and audio speed tests.
- [ ] Configurable webcam position/size.

## Milestone 4 — Release quality
- [x] Basic settings UI and persistent defaults.
- [ ] Device-loss and disk-full recovery.
- [x] Windows CI build workflow.
- [ ] Successful Windows CI run and smoke test on real hardware.
- [x] README and build.bat.
- [ ] Verified EXE/MSI and ZIP release artifacts.

A milestone is not complete until its behavior is implemented and tested. This branch is a functional capture MVP, not yet a fully verified release: audio capture, editable hotkeys, webcam layout controls, and a successful Windows hardware smoke test remain open.
