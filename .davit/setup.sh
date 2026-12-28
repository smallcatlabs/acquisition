#!/usr/bin/env bash
# The setup of this repository's davit project image: what `tools/gate.sh`
# needs on Ubuntu, and a warm target directory, so a new box starts
# compiled. davit (https://github.com/jayleaton/davit) runs a worktree's
# commands in a VM on a machine of your own. Where `davit box ls` answers,
# the gate or any build may run in a box instead of on the machine:
#
#   davit box image build --cpus 4 --memory 9GiB --disk 60GiB   # once; runs this file
#   davit box run --cpus 8 --memory 14GiB --git full -- tools/gate.sh
#
# A box is one branch's, and keeps its disk and its build between runs.
# Without `--git full` it holds no history, and the docs check fails. A
# file deleted or renamed on the machine stays in the box: `davit box rm
# --yes` clears it, and the next run starts from the image. `davit box
# image update` follows a moved toolchain or lockfile. A green gate there
# is Linux's: it runs no macOS code.
#
# davit runs this file in the synced tree when the image
# is built, and again on top of it at `davit box image update`, so every
# step here can be repeated.
set -euo pipefail
# davit starts this at the top of the tree, and as text (`bash -c`), so
# `$0` names no path to find the tree by.
[[ -f rust-toolchain.toml ]] || { echo "setup: $PWD is not the top of the tree" >&2; exit 1; }

# davit's default shape is 8 GiB of disk and 2 GiB of memory, which the
# builds below outgrow; said now, not by a linker out of space later.
free_gib=$(df --output=avail -BG . | tail -1 | tr -dc 0-9)
mem_gib=$(awk '/^MemTotal/ { print int($2 / 1048576) }' /proc/meminfo)
if ((free_gib < 30 || mem_gib < 7)); then
  echo "setup: ${free_gib} GiB of disk free and ${mem_gib} GiB of memory is too small a builder: davit box image rm --yes && davit box image build --cpus 4 --memory 9GiB --disk 60GiB" >&2
  exit 1
fi

export DEBIAN_FRONTEND=noninteractive
sudo apt-get update -qq
# The compiler and linker, the checks' tools (jq; perl for shasum), and
# the Secret Service the keyring round trip runs against, as
# `.github/workflows/gate-linux.yml` installs it.
sudo apt-get install -y -qq build-essential pkg-config jq perl python3 curl \
  gnome-keyring dbus dbus-user-session >/dev/null

# The browser the window's tests drive.
if ! command -v google-chrome >/dev/null; then
  deb=$(mktemp --suffix=.deb)
  curl --proto '=https' -fsSL -o "$deb" https://dl.google.com/linux/direct/google-chrome-stable_current_amd64.deb
  chmod 644 "$deb"
  sudo apt-get install -y -qq "$deb" >/dev/null
  rm -f "$deb"
fi

# The toolchain `rust-toolchain.toml` pins, and the test runner at the
# version the Linux gate's workflow pins.
command -v rustup >/dev/null || [[ -x $HOME/.cargo/bin/rustup ]] ||
  curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs | sh -s -- -y -q --profile minimal --default-toolchain none
. "$HOME/.cargo/env"
rustup toolchain install
nextest=$(sed -n 's/^ *tool: cargo-nextest@//p' .github/workflows/gate-linux.yml)
[[ $nextest =~ ^[0-9.]+$ ]] || { echo "setup: gate-linux.yml pins no cargo-nextest version" >&2; exit 1; }
if [[ $(cargo nextest --version 2>/dev/null) != "cargo-nextest $nextest"* ]]; then
  curl --proto '=https' -fsSL "https://get.nexte.st/$nextest/linux" | tar xzf - -C "$HOME/.cargo/bin"
fi

# The gate's compiled stages, its tests built and not run.
cargo build --workspace --locked
cargo nextest run --workspace --all-targets --locked --no-run
for stage in clippy winclippy doc; do tools/gate.sh --only "$stage"; done
