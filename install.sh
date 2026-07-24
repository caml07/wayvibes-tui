#!/usr/bin/env bash

set -Eeuo pipefail

readonly TUI_REPOSITORY="https://github.com/caml07/wayvibes-tui"
readonly WAYVIBES_REPOSITORY="https://github.com/sahaj-b/wayvibes"
readonly MINIMUM_RUST_VERSION="1.88.0"

ASSUME_YES=false
SKIP_WAYVIBES=false
WAYVIBES_DIR="${WAYVIBES_DIR:-$HOME/wayvibes}"
CURRENT_USER="${USER:-$(id -un)}"
RELOGIN_REQUIRED=false

log() {
  printf '\n==> %s\n' "$*"
}

warn() {
  printf '\nwarning: %s\n' "$*" >&2
}

fail() {
  printf '\nerror: %s\n' "$*" >&2
  exit 1
}

usage() {
  cat <<'EOF'
Install WayVibes and wayvibes-tui for the current Linux user.

Usage: install.sh [options]

Options:
  -y, --yes                 Accept installer prompts.
      --skip-wayvibes       Install only the TUI, even if WayVibes is missing.
      --wayvibes-dir PATH   Clone/build WayVibes in PATH (default: ~/wayvibes).
  -h, --help                Show this help.

Environment:
  WAYVIBES_DIR              Alternative WayVibes source and soundpack directory.
EOF
}

confirm() {
  local prompt="$1"
  local answer

  if $ASSUME_YES; then
    return 0
  fi
  if [[ ! -r /dev/tty ]]; then
    fail "interactive input is unavailable; rerun with --yes or use a terminal"
  fi

  printf '%s [y/N] ' "$prompt" >/dev/tty
  read -r answer </dev/tty
  [[ "$answer" =~ ^[Yy]$ ]]
}

require_command() {
  command -v "$1" >/dev/null 2>&1 || fail "$1 is required but was not found"
}

run_as_root() {
  if ((EUID == 0)); then
    "$@"
  else
    require_command sudo
    sudo "$@"
  fi
}

version_at_least() {
  local current="$1"
  local minimum="$2"
  [[ "$(printf '%s\n%s\n' "$minimum" "$current" | sort -V | head -n 1)" == "$minimum" ]]
}

install_wayvibes_dependencies() {
  log "Installing WayVibes build and audio dependencies"

  if command -v pacman >/dev/null 2>&1; then
    run_as_root pacman -S --needed --noconfirm \
      base-devel git curl libevdev nlohmann-json alsa-lib libpulse
  elif command -v apt-get >/dev/null 2>&1; then
    run_as_root apt-get update
    run_as_root apt-get install -y \
      build-essential git curl libevdev-dev nlohmann-json3-dev libasound2 pulseaudio-utils
  elif command -v dnf >/dev/null 2>&1; then
    run_as_root dnf install -y \
      gcc-c++ make git curl libevdev-devel nlohmann-json-devel alsa-lib pulseaudio-utils
  else
    fail "unsupported package manager; install the dependencies from docs/INSTALLATION.md manually"
  fi
}

install_wayvibes() {
  install_wayvibes_dependencies

  if [[ -d "$WAYVIBES_DIR/.git" ]]; then
    log "Using the existing WayVibes checkout at $WAYVIBES_DIR"
  elif [[ -e "$WAYVIBES_DIR" ]]; then
    fail "$WAYVIBES_DIR exists but is not a Git checkout; move it or use --wayvibes-dir"
  else
    log "Cloning WayVibes into $WAYVIBES_DIR"
    git clone "$WAYVIBES_REPOSITORY" "$WAYVIBES_DIR"
  fi

  log "Building WayVibes"
  make -C "$WAYVIBES_DIR"
  run_as_root make -C "$WAYVIBES_DIR" install
}

ensure_input_group() {
  if ! getent group input >/dev/null 2>&1; then
    log "Creating the input group"
    run_as_root groupadd input
  fi
  if ! id -nG "$CURRENT_USER" | tr ' ' '\n' | grep -Fxq input; then
    log "Adding $CURRENT_USER to the input group"
    run_as_root usermod -aG input "$CURRENT_USER"
    RELOGIN_REQUIRED=true
  fi
}

ensure_wayvibes() {
  if command -v wayvibes >/dev/null 2>&1; then
    log "WayVibes is already installed at $(command -v wayvibes)"
    return
  fi
  if $SKIP_WAYVIBES; then
    warn "WayVibes is missing; the TUI will install but cannot play sounds yet"
    return
  fi
  if ! confirm "WayVibes is not installed. Install it and its system dependencies now?"; then
    fail "WayVibes is required; rerun with --skip-wayvibes only if you will install it separately"
  fi
  install_wayvibes
}

load_cargo_environment() {
  if [[ -f "$HOME/.cargo/env" ]]; then
    # shellcheck disable=SC1091
    source "$HOME/.cargo/env"
  fi
}

ensure_rust() {
  load_cargo_environment
  if ! command -v cargo >/dev/null 2>&1 || ! command -v rustc >/dev/null 2>&1; then
    if ! confirm "Rust is not installed. Install the official minimal rustup toolchain now?"; then
      fail "Rust $MINIMUM_RUST_VERSION or newer is required"
    fi
    require_command curl
    log "Installing Rust with rustup"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
      | sh -s -- -y --profile minimal
    load_cargo_environment
  fi

  local current_version
  current_version="$(rustc --version | awk '{print $2}')"
  if ! version_at_least "$current_version" "$MINIMUM_RUST_VERSION"; then
    if command -v rustup >/dev/null 2>&1 \
      && confirm "Rust $current_version is too old. Update the stable toolchain?"; then
      rustup update stable
    else
      fail "Rust $MINIMUM_RUST_VERSION or newer is required (found $current_version)"
    fi
  fi
}

local_source_directory() {
  local source="${BASH_SOURCE[0]:-}"
  local directory
  [[ -n "$source" && -f "$source" ]] || return 1
  directory="$(cd -- "$(dirname -- "$source")" && pwd)"
  [[ -f "$directory/Cargo.toml" ]] || return 1
  printf '%s\n' "$directory"
}

install_tui() {
  local source_directory
  log "Installing wayvibes-tui"

  if source_directory="$(local_source_directory)"; then
    cargo install --path "$source_directory" --locked --force
  else
    cargo install \
      --git "$TUI_REPOSITORY" \
      --branch main \
      --locked \
      --force \
      wayvibes-tui
  fi
}

verify_installation() {
  local binary="$HOME/.cargo/bin/wayvibes-tui"
  [[ -x "$binary" ]] || fail "Cargo completed but $binary was not created"

  log "Running compatibility diagnostics"
  if ! "$binary" --diagnose; then
    warn "installation succeeded, but diagnostics reported a problem"
  fi

  printf '\nInstalled: %s\n' "$binary"
  printf 'Launch:    wayvibes-tui\n'
  printf 'Diagnose:  wayvibes-tui --diagnose\n'
  if [[ ":$PATH:" != *":$HOME/.cargo/bin:"* ]]; then
    printf '\nRestart your shell or load Cargo into PATH:\n'
    printf '  Bash/Zsh: source "$HOME/.cargo/env"\n'
    printf '  Fish:     source "$HOME/.cargo/env.fish"\n'
  fi
  if $RELOGIN_REQUIRED; then
    warn "log out completely and back in before launching; the input group is not active in this session"
  fi
}

while (($# > 0)); do
  case "$1" in
    -y | --yes)
      ASSUME_YES=true
      ;;
    --skip-wayvibes)
      SKIP_WAYVIBES=true
      ;;
    --wayvibes-dir)
      shift
      (($# > 0)) || fail "--wayvibes-dir requires a path"
      WAYVIBES_DIR="$1"
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    *)
      usage >&2
      fail "unknown option: $1"
      ;;
  esac
  shift
done

[[ "$(uname -s)" == "Linux" ]] || fail "wayvibes-tui currently supports Linux only"
((EUID != 0)) || fail "run this installer as your normal user, not with sudo"

ensure_wayvibes
ensure_input_group
ensure_rust
install_tui
verify_installation
