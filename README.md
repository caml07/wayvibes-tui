# wayvibes-tui

[![CI](https://github.com/caml07/wayvibes-tui/actions/workflows/ci.yml/badge.svg)](https://github.com/caml07/wayvibes-tui/actions/workflows/ci.yml)
![AUR: WIP](https://img.shields.io/badge/AUR-WIP-lightgrey?logo=archlinux)
[![Rust](https://img.shields.io/badge/rust-1.88+-orange?logo=rust)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)

A native Linux terminal interface for [WayVibes](https://github.com/sahaj-b/wayvibes), built with Rust, Ratatui and Crossterm.

Browse soundpacks, inspect their key mappings, route keyboard/audio devices, and supervise WayVibes from a responsive sampler-deck interface. Real evdev key presses light up the rendered keyboard without grabbing the device or storing key history.

[Install](#install) · [First run](#first-run) · [Controls](#controls) · [Themes](#themes) · [Troubleshooting](docs/TROUBLESHOOTING.md)

## Demo

https://github.com/user-attachments/assets/62ef0604-d102-434b-a7e6-67cf8674f2fa

The deprecated Python/Textual implementation remains available in the [`legacy-python`](https://github.com/caml07/wayvibes-tui/tree/legacy-python) branch.

## What It Does

- Native Rust executable with no Python or pipx runtime.
- Enclosed mechanical keycaps with adaptive TKL/full-size layouts.
- Non-blocking live evdev key monitor.
- Soundpack discovery and `config.json` validation.
- Correct WayVibes keyboard configuration by evdev name or stable path.
- Start, stop, restart, process reattachment, and actionable logs.
- Responsive layouts and keyboard-first controls.
- Twelve built-in dark/light palettes plus user-defined JSON themes.
- Safe preview mode for testing the live keybed without triggering controls.
- PulseAudio/PipeWire sink discovery with a best-effort `PULSE_SINK` override.
- Non-interactive compatibility report for support requests.

## Install

### Quick Install

The installer can set up both WayVibes and the Rust TUI from a clean supported Linux installation:

```sh
curl --proto '=https' --tlsv1.2 -sSf \
  https://raw.githubusercontent.com/caml07/wayvibes-tui/main/install.sh | bash
```

It will ask before installing missing system packages, WayVibes, or Rust. For an unattended installation:

```sh
curl --proto '=https' --tlsv1.2 -sSf \
  https://raw.githubusercontent.com/caml07/wayvibes-tui/main/install.sh \
  | bash -s -- --yes
```

The installer detects an existing WayVibes install, otherwise builds it, configures input access, installs Rust if needed, installs the TUI, and runs `wayvibes-tui --diagnose`. It uses `sudo` only for system packages, `/usr/local/bin/wayvibes`, and input-group membership. Do not run the entire installer with `sudo`.

See [Installation](docs/INSTALLATION.md) for every package, installer option, manual command, PATH setup, update, and uninstall procedure.

### AUR: WIP

> [!NOTE]
> The `PKGBUILD` is ready, but the package is not published yet. AUR has temporarily disabled new account registrations, so publication is blocked until registrations reopen.

When it is available, Arch Linux users will be able to install it with:

```sh
yay -S wayvibes-tui        # or: paru -S wayvibes-tui
```

It will depend on [`wayvibes-git`](https://aur.archlinux.org/packages/wayvibes-git) for the audio engine.

### Manual Build

With WayVibes, Rust 1.88+, and the required input permissions already configured:

```sh
git clone https://github.com/caml07/wayvibes-tui
cd wayvibes-tui
cargo install --path . --locked
```

Cargo installs the executable in `~/.cargo/bin`. If the command is not found after installation, restart the shell or follow the [PATH instructions](docs/INSTALLATION.md#cargo-path).

## Requirements

| Requirement | Purpose |
| --- | --- |
| Linux | WayVibes reads Linux evdev devices |
| WayVibes | Audio engine managed by this TUI |
| Rust 1.88+ | Building/installing the TUI from source |
| Readable `/dev/input/event*` | Keyboard events and live key feedback |
| Nerd Font | Intended icons in the sampler-deck UI |
| `pactl` (optional) | PulseAudio/PipeWire output discovery |

WayVibes should run as your normal user, never with `sudo`. If the installer adds you to `input`, log out completely and back in before starting the TUI.

## First Launch

Run the compatibility report:

```sh
wayvibes-tui --diagnose
```

Then launch:

```sh
wayvibes-tui
```

On the first run:

1. Press `d` and select the keyboard WayVibes should monitor.
2. Select a soundpack with `j`/`k` or the arrow keys.
3. Press `Enter` or `s` to start WayVibes.
4. Press `o` if you need a best-effort PulseAudio/PipeWire output override.

The default soundpack directory is `~/wayvibes/soundpacks`, which is populated by the upstream WayVibes repository.

## Controls

| Key | Action |
| --- | --- |
| `j` / `k`, arrows | Navigate |
| `Enter` | Start or restart with selected settings |
| `s` | Start or stop WayVibes |
| `[` / `]` | Change desired volume |
| `d` | Select keyboard input |
| `o` | Select audio output override |
| `t` | Open Theme Lab; preview with `j`/`k`, `Enter` applies, `Esc` reverts |
| `Alt+P` | Toggle preview mode (all normal controls are locked) |
| `r` | Refresh devices and soundpacks |
| `?` | Open control manual |
| `q` | Quit safely; choose whether WayVibes stays running |

## Themes

Theme Lab ships with Sampler, Gruvbox, Tokyo Night, Rosé Pine, Kanagawa, and Everforest, each with a light variant. The active palette previews before it is saved.

To add a theme, create `$XDG_CONFIG_HOME/wayvibes-tui/themes.json` (or `~/.config/wayvibes-tui/themes.json` when `XDG_CONFIG_HOME` is unset), then restart the TUI:

<details>
<summary>Custom theme example</summary>

```json
{
  "midnight-teal": {
    "background": "#10191b",
    "surface": "#172326",
    "raised": "#213235",
    "well": "#0b1214",
    "text": "#d4e7e3",
    "accent": "#55d6be",
    "accent_dim": "#244a45",
    "success": "#9fca72",
    "danger": "#eb7a77",
    "border": "#355456",
    "muted": "#83a3a0",
    "dim": "#587572"
  }
}
```

</details>

Every theme requires all twelve `#rrggbb` fields. Open Theme Lab with `t` and use `j`/`k` to preview it. A name matching a built-in theme overrides that palette. See [Themes](docs/THEMES.md) for the full reference.

## Preview Mode

Use `Alt+P` in the TUI or start with `wayvibes-tui --demo`. Preview locks all normal terminal controls, so you can type freely and see the evdev keybed glow without starting WayVibes or writing settings. Theme Lab selections made in preview last only for the current session.

## Update

Rerun the one-line installer, or update directly from Git:

```sh
cargo install \
  --git https://github.com/caml07/wayvibes-tui \
  --branch main \
  --locked \
  --force \
  wayvibes-tui
```

## Uninstall

Remove only the TUI:

```sh
cargo uninstall wayvibes-tui
```

WayVibes and its soundpacks are separate. To remove the upstream executable too:

```sh
sudo make -C ~/wayvibes uninstall
```

Configuration and logs are not removed automatically.

## Reference

### Files

The application follows the XDG base directory specification:

| Data | Location |
| --- | --- |
| TUI config | `$XDG_CONFIG_HOME/wayvibes-tui/config.json` |
| WayVibes input | `$XDG_CONFIG_HOME/wayvibes/input_device` |
| Process log | `$XDG_STATE_HOME/wayvibes-tui/wayvibes.log` |
| Runtime record | `$XDG_RUNTIME_DIR/wayvibes-tui/process.json` |
| Default soundpacks | `~/wayvibes/soundpacks` |

When an XDG variable is unset, the usual `~/.config`, `~/.local/state`, or protected per-user runtime fallback is used. Existing Python TUI configuration is imported; obsolete Python-only fields are ignored.

### Live Key Monitor

The sampler deck opens the configured evdev keyboard in non-blocking mode while the TUI is visible. It never calls `EVIOCGRAB`, so WayVibes receives the same events independently. The UI keeps only currently pressed keycodes and a short 180 ms glow; it does not decode text or retain key history.

Mapped keys glow amber. A pressed key without a soundpack mapping glows red, which makes incomplete packs visible immediately.

### Audio Compatibility

WayVibes currently initializes miniaudio with the default playback device and exposes no native output-device option. The TUI can discover PulseAudio/PipeWire sinks and set `PULSE_SINK`, but this remains best-effort for other miniaudio backends.

For no sound, missing keyboards, permission failures, broken icons, stale processes, and installation errors, see [Troubleshooting](docs/TROUBLESHOOTING.md).

## Development

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
bash -n install.sh
```

Additional documentation:

- [Installation](docs/INSTALLATION.md)
- [Troubleshooting](docs/TROUBLESHOOTING.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Themes](docs/THEMES.md)
