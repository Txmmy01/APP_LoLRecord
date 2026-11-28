# Implementation roadmap

## Milestone 0 — Product and architecture foundation
- [x] Inspect the existing repository.
- [x] Create an isolated development branch.
- [x] Document the target behavior and architecture constraints.
- [ ] Confirm product defaults for audio, webcam composition, and timelapse semantics.

## Milestone 1 — Native desktop shell
- [ ] Tauri 2 + Rust + TypeScript UI project.
- [ ] Settings persistence and typed command/event contracts.
- [ ] Global hotkey registration with conflict/error reporting.
- [ ] Windows build and installer pipeline.

## Milestone 2 — Capture MVP
- [ ] Display capture.
- [ ] Webcam capture.
- [ ] Microphone and system-audio capture.
- [ ] Start / stop / pause / resume state machine.
- [ ] Finalized MP4 output and crash-safe temporary files.

## Milestone 3 — Timeline and composition
- [ ] Dynamic speed changes (1x / 2x / 4x / 8x / 16x).
- [ ] Remove paused intervals from the final timeline.
- [ ] Webcam picture-in-picture placement and sizing.
- [ ] Audio/video synchronization tests.

## Milestone 4 — Release quality
- [ ] Settings UI and recording library.
- [ ] Device-loss and disk-full recovery.
- [ ] Automated build checks and Windows smoke tests.
- [ ] README, build.bat, ZIP packaging, EXE/MSI verification.

A milestone is not complete until its behavior is implemented and tested; UI-only placeholders do not count as completion.
