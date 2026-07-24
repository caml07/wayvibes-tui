# Installation

This guide covers a clean Linux installation, an existing WayVibes setup, manual package installation, updates, and removal.

## Supported Systems

The automatic dependency installer supports:

- Arch Linux and derivatives such as CachyOS.
- Debian and Ubuntu derivatives.
- Fedora.

The TUI can work on other Linux distributions, but their WayVibes packages must be installed manually. WayVibes depends on Linux evdev and is not currently supported on macOS or Windows.

## Automatic Installation

Interactive installation:

```sh
curl --proto '=https' --tlsv1.2 -sSf \
  https://raw.githubusercontent.com/caml07/wayvibes-tui/main/install.sh | bash
```

Accept all prompts:

```sh
curl --proto '=https' --tlsv1.2 -sSf \
  https://raw.githubusercontent.com/caml07/wayvibes-tui/main/install.sh \
  | bash -s -- --yes
```

Available options:

```text
-y, --yes                 Accept installer prompts
    --skip-wayvibes       Install the TUI even when WayVibes is missing
    --wayvibes-dir PATH   Clone/build WayVibes in a custom directory
-h, --help                Show help
```

`--skip-wayvibes` is intended for users who install WayVibes through Nix or another package manager. The TUI cannot produce keyboard sounds until a `wayvibes` executable is available on `PATH`.

The installer must run as the normal desktop user. It asks for `sudo` only when changing system packages, `/usr/local/bin`, or group membership.

## System Dependencies

Install the matching packages if you are not using `install.sh`.

### Arch Linux / CachyOS

```sh
sudo pacman -S --needed \
  base-devel git curl libevdev nlohmann-json alsa-lib libpulse
```

### Debian / Ubuntu

```sh
sudo apt update
sudo apt install \
  build-essential git curl libevdev-dev nlohmann-json3-dev \
  libasound2 pulseaudio-utils
```

### Fedora

```sh
sudo dnf install \
  gcc-c++ make git curl libevdev-devel nlohmann-json-devel \
  alsa-lib pulseaudio-utils
```

`pactl` is used only for listing PulseAudio/PipeWire sinks. The core TUI still runs if it is unavailable.

## Install WayVibes Manually

Clone, build, and install the upstream audio engine:

```sh
git clone https://github.com/sahaj-b/wayvibes "$HOME/wayvibes"
make -C "$HOME/wayvibes"
sudo make -C "$HOME/wayvibes" install
```

The repository includes ready-to-use soundpacks under `~/wayvibes/soundpacks`.

Grant keyboard access:

```sh
sudo usermod -aG input "$USER"
```

Log out completely and back in after changing group membership. Opening another terminal is not sufficient. Do not run WayVibes or the TUI with `sudo`.

Confirm the engine is installed:

```sh
wayvibes --help
```

You can let the TUI configure the input device with `d`. Upstream WayVibes can also prompt directly with:

```sh
wayvibes --device
```

## Install Rust

The minimum supported compiler is Rust 1.88. The official Unix installer is rustup:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Restart the shell or load Cargo immediately:

```sh
source "$HOME/.cargo/env"
```

Verify the version:

```sh
rustc --version
cargo --version
```

An existing rustup installation can be updated with:

```sh
rustup update stable
```

## Install The TUI

Directly from GitHub:

```sh
cargo install \
  --git https://github.com/caml07/wayvibes-tui \
  --branch main \
  --locked \
  wayvibes-tui
```

Or from a local checkout:

```sh
git clone https://github.com/caml07/wayvibes-tui
cd wayvibes-tui
cargo install --path . --locked
```

`--locked` uses the committed dependency versions for a reproducible build. Add `--force` when reinstalling the same version from modified local source.

## Cargo PATH

Cargo installs user binaries in `~/.cargo/bin` by default.

Bash and Zsh:

```sh
source "$HOME/.cargo/env"
```

Fish:

```fish
source "$HOME/.cargo/env.fish"
```

Rustup normally configures future shell sessions automatically. If needed, add the directory manually:

```fish
fish_add_path "$HOME/.cargo/bin"
```

Check which executable will run:

```sh
command -v wayvibes-tui
```

It should resolve to `~/.cargo/bin/wayvibes-tui`.

## Nerd Font

The sampler-deck interface uses Nerd Font symbols. Install any current Nerd Font and select it in the terminal emulator. On Arch-based systems, one option is:

```sh
sudo pacman -S ttf-jetbrains-mono-nerd
```

Other distributions can use packages from their repositories or downloads from [nerdfonts.com](https://www.nerdfonts.com/). Missing fonts affect icons only, not WayVibes behavior.

## Verify The Installation

```sh
wayvibes-tui --diagnose
wayvibes-tui
```

A healthy report should find the WayVibes executable, at least one valid soundpack, a valid keyboard configuration after selection, and any available audio sinks.

## Upgrade

Rerun `install.sh`, or force a rebuild from `main`:

```sh
cargo install \
  --git https://github.com/caml07/wayvibes-tui \
  --branch main \
  --locked \
  --force \
  wayvibes-tui
```

Update an existing WayVibes checkout separately:

```sh
git -C "$HOME/wayvibes" pull --ff-only
make -C "$HOME/wayvibes"
sudo make -C "$HOME/wayvibes" install
```

## Remove The Python Legacy Version

Users of versions earlier than `0.2.0` may still have the Textual package installed with pipx:

```sh
pipx uninstall wayvibes-tui
hash -r 2>/dev/null || true
```

Install the Rust version afterward and verify `command -v wayvibes-tui` points at `~/.cargo/bin`.

## Uninstall

Remove the Rust TUI:

```sh
cargo uninstall wayvibes-tui
```

Remove the upstream executable:

```sh
sudo make -C "$HOME/wayvibes" uninstall
```

Optionally remove source, soundpacks, configuration, logs, and runtime state:

```text
~/wayvibes
~/.config/wayvibes
~/.config/wayvibes-tui
~/.local/state/wayvibes-tui
```

Those directories are intentionally not deleted by either uninstaller because they may contain custom soundpacks and user settings.
