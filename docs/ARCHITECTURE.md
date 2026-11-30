# LoLRecord architecture

## Goals and non-goals

The app must behave as a native Windows desktop recorder, not as a browser page that merely displays recording controls. UI state must always reflect the native capture engine's actual state.

The final output is a finalized MP4. Temporary media segments are an implementation detail and must be cleaned up only after successful muxing/finalization.

## Proposed layers

1. **Tauri 2 UI shell** — settings, source selection, recording controls, status, elapsed time, and library.
2. **Rust application core** — authoritative recording state machine, settings persistence, global shortcut registration, lifecycle/error handling.
3. **Capture adapters** — display/window capture, webcam capture, and audio capture. Windows-native APIs are preferred where they provide stable device selection and performance.
4. **Media pipeline** — timestamp normalization, pause-gap removal, speed changes, audio synchronization, encoding, and MP4 finalization.
5. **Packaging** — Windows x64 build, bundled runtime assets, MSI installer, and reproducible build script.

## Recording state machine

Allowed states:

- `Idle`
- `Preparing`
- `Recording`
- `Paused`
- `Finalizing`
- `Error`

Commands are validated in the Rust core. For example, Pause is accepted only from Recording; Resume only from Paused; Stop from Recording or Paused. UI controls are projections of this state, not the source of truth.

## Timelapse semantics

The speed selector is a timeline mode, not a cosmetic UI toggle. Each change records a timestamped mode boundary. The media pipeline must map captured timestamps onto the output timeline so that 1x and accelerated sections remain continuous in one MP4. Pause intervals are excluded from the output timeline.

A true frame-skipping timelapse mode (capturing fewer source frames) may be offered separately from accelerated playback. The UI must distinguish the two because they have different CPU, storage, and motion characteristics.

## Hotkeys

Global shortcuts are registered by the native layer and work while the app is unfocused. User-defined combinations must be validated for conflicts and registration failures. The UI must show the effective shortcut and an actionable error if Windows or another application owns the combination.

## Reliability requirements

- Never report Recording until the capture backend confirms it has started.
- Never report a successful MP4 until the container has been finalized and validated.
- Preserve temporary recordings after a failure so recovery is possible.
- Keep audio/video timestamps synchronized across pause and speed transitions.
- Surface device loss, permission failures, disk-full errors, and encoder failures.
- Persist settings atomically and retain safe defaults when settings are corrupt.

## Open technical validation

Before selecting the final capture backend, validate on supported Windows versions:

- display capture at 1080p60 and 4K where hardware permits;
- webcam capture and device hot-plug behavior;
- system audio loopback and microphone capture;
- pause/resume without timestamp discontinuities;
- dynamic speed changes without drift or broken MP4 output;
- CPU/GPU utilization and long-session stability.
