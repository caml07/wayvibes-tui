# Architecture

## Goals

- Keep WayVibes as the audio engine and supervise it as an external process.
- Provide reliable status instead of optimistic PID tracking.
- Preserve compatibility with existing soundpacks and user configuration.
- Remain a small synchronous Linux application without an async runtime.
- Make failures actionable on machines other than the developer's own system.

## Modules

- `app`: state transitions and keyboard commands.
- `ui`: pure Ratatui rendering and responsive layouts.
- `config`: typed XDG configuration and atomic writes.
- `soundpack`: discovery and lightweight `config.json` validation.
- `device`: evdev keyboard enumeration and WayVibes input configuration.
- `key_monitor`: non-blocking, non-grabbing live key activity.
- `keyboard_widget`: adaptive TKL/full-size sampler deck rendering.
- `audio`: PulseAudio/PipeWire sink discovery through `pactl`.
- `process`: process-group supervision, logs and runtime ownership records.

## Process Contract

The TUI launches:

```text
wayvibes <soundpack_path> -v <volume>
```

It deliberately does not use WayVibes' `--background` option. The TUI creates a separate process group, retains the child handle while open, records process identity under the per-user runtime directory, and verifies `/proc/<pid>/stat` start time before reattaching or signaling it.

Changing soundpack, volume, keyboard or output creates desired settings that differ from the active launch settings. The UI shows a restart-required warning rather than pretending those values changed live.

## Input Devices

WayVibes' `--device-name` expects the exact libevdev device name. The legacy implementation incorrectly passed filenames from `/dev/input/by-id` and `/dev/input/by-path`.

The Rust implementation opens `/dev/input/event*` with `evdev`, filters devices that support `KEY_A`, and writes WayVibes' own input configuration:

- `NAME:<evdev name>` when the name is unique.
- `PATH:<stable path>` when duplicate device names require disambiguation.

WayVibes is then launched without `--device-name` so its own configuration remains authoritative.

The live monitor opens the same event device separately with `O_NONBLOCK`. It never calls `EVIOCGRAB`, stores no text or key history, and retains activity only long enough to render press/release feedback. Multiple evdev readers receive independent copies, so this does not consume WayVibes' events.

## Output Devices

WayVibes currently initializes miniaudio with its default engine configuration and has no CLI output option. The TUI can list PulseAudio/PipeWire sinks with `pactl` and launch WayVibes with `PULSE_SINK`, but this cannot guarantee routing for every miniaudio backend.

Recommended upstream work:

1. Upgrade vendored miniaudio from 0.11.21 to a current 0.11 release.
2. Print the selected backend and playback device.
3. Reject the null backend unless explicitly requested.
4. Add `--list-output-devices` and `--output-device`.
5. Return nonzero when the keyboard cannot be opened.
6. Add a noninteractive mode and machine-readable diagnostics.

## Roadmap

### Foundation

- Rust application and responsive interface.
- Typed configuration and legacy import.
- Soundpack validation.
- Correct evdev input-device selection.
- Process supervision, diagnostics and reattachment.
- Best-effort output selection.

### Hardening

- Add fixture-driven process supervisor integration tests.
- Add a diagnostic screen for keyboard readability, WayVibes readiness and audio routing.
- Preserve malformed legacy configuration without overwriting it.

### Distribution

- Publish versioned Linux release archives with checksums.
- Prefer release artifacts in `install.sh` once signed/versioned binaries exist; the current installer builds the locked Git source.
- Add Nix and AUR packages after release artifacts are stable.
