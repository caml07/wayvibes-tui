# Troubleshooting

Start every support request with:

```sh
wayvibes-tui --diagnose
```

The report does not include key history or soundpack audio. Include its output, Linux distribution, desktop audio system, and terminal emulator when filing an issue.

## `wayvibes-tui`: Command Not Found

Cargo installs into `~/.cargo/bin`:

```sh
source "$HOME/.cargo/env"
command -v wayvibes-tui
```

For Fish:

```fish
source "$HOME/.cargo/env.fish"
command -v wayvibes-tui
```

If an old pipx command appears first, remove it:

```sh
pipx uninstall wayvibes-tui
```

## No Keyboard Is Available

Check the current login session, not only `/etc/group`:

```sh
id -nG
ls -l /dev/input/event*
```

If `input` is missing:

```sh
sudo usermod -aG input "$USER"
```

Log out completely and back in. If the group is present but devices remain unreadable, inspect your distribution's udev rules and rerun `wayvibes-tui --diagnose`.

## Keyboard Configuration Is Invalid

Open the TUI, press `d`, and select a readable keyboard. The selection is written using WayVibes' native format at:

```text
~/.config/wayvibes/input_device
```

If hardware changed and no previous device is usable, remove that single file and select again. Do not delete the whole configuration directory unless you intend to reset it.

## WayVibes Starts But There Is No Sound

Run a known bundled WAV soundpack outside the TUI and keep its output visible:

```sh
wayvibes "$HOME/wayvibes/soundpacks/cherrymx-red-abs" -v 1
```

Successful keyboard initialization prints `Listening for key events`. If it exits before that line, investigate keyboard selection and permissions first.

Test system playback independently:

```sh
pw-play "$HOME/wayvibes/soundpacks/cherrymx-red-abs/1.wav"
```

Use `paplay` or `aplay` if `pw-play` is unavailable.

Inspect PipeWire/PulseAudio routing:

```sh
pactl get-default-sink
pactl list sink-inputs short
wpctl status
```

Inside the TUI, press `o` to select a best-effort sink override. WayVibes does not yet expose native output-device selection, so `PULSE_SINK` cannot control every miniaudio backend.

## TUI Reports A Process Failure

Read the retained log:

```sh
cat "${XDG_STATE_HOME:-$HOME/.local/state}/wayvibes-tui/wayvibes.log"
```

The TUI waits for WayVibes to print its readiness message and terminates it if startup stalls. Common causes are a stale keyboard path, missing evdev permission, malformed soundpack configuration, or an unavailable audio backend.

## Another TUI Instance Is Already Open

Only one TUI may own the runtime record at a time. Find the existing process:

```sh
pgrep -a wayvibes-tui
```

Close that interface normally. Do not delete runtime files while a real instance is active.

## Invalid Or Silent Soundpack

Every pack needs a readable `config.json` with a non-empty `defines` object and valid referenced audio files. The TUI keeps invalid packs visible in red.

Some upstream packs contain missing files or unsupported Ogg encodings. Start with `cherrymx-red-abs` or another bundled WAV pack to separate pack errors from system audio errors.

## Icons Render As Squares

Install a Nerd Font and select it in the terminal emulator. Restart the terminal after changing its font. The application remains usable without it, but the sampler-deck icons will be incorrect.

## Build Fails During Installation

Confirm the toolchain and locked build:

```sh
rustc --version
cargo --version
cargo build --release --locked
```

Rust 1.88 or newer is required. For WayVibes C++ build errors, reinstall the distribution packages listed in [Installation](INSTALLATION.md#system-dependencies).
