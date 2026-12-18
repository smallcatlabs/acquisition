#!/usr/bin/env bash
# as-dev.sh: run a command in this checkout as the non-root user `dev`.
#
# A cloud container runs a session as root. As root, the tests that
# take a file's permissions away still read the file, and headless
# Chromium refuses to start sandboxed, so the gate fails for reasons
# that are the container's and not the code's. Run as root, from
# anywhere inside the checkout:
#
#   as-dev.sh tools/gate.sh            the full gate
#   as-dev.sh tools/gate.sh --docs     the five stages that build no Rust
#   as-dev.sh cargo nextest run -p acquisition-search --all-targets
#   as-dev.sh env SOME_SWITCH=1 cargo nextest run ...
#
# Each call: (1) one-time setup, idempotent: user `dev`, a hard-linked
# copy of root's rustup home, a copy of root's cargo home, system git
# safe.directory '*'; (2) refreshes the proxy CA copy and syncs any new
# crates from root's registry; (3) chowns to dev whatever in the
# checkout (target/ and .git included) is not dev's; (4) runs the
# command as dev with a clean, curated environment and exits with its
# status. Install cargo tools as root first (`cargo install
# cargo-nextest --locked`); the first call copies them.
set -u
REPO=$(git rev-parse --show-toplevel 2>/dev/null) || { echo "as-dev: run me inside the checkout" >&2; exit 2; }
[ $# -gt 0 ] || { echo "as-dev: give me a command to run" >&2; exit 2; }
U=dev
H=/home/$U

[ "$(id -u)" = 0 ] || { echo "as-dev: run me as root" >&2; exit 2; }

# --- one-time setup -------------------------------------------------------
id "$U" >/dev/null 2>&1 || useradd -m -s /bin/bash "$U"
git config --system --get-all safe.directory 2>/dev/null | grep -qx '\*' \
  || git config --system --add safe.directory '*'
if [ ! -d "$H/.rustup/toolchains" ]; then
  # Hard links: no disk cost; the toolchain is only read.
  cp -al /root/.rustup "$H/.rustup.tmp" && mv "$H/.rustup.tmp" "$H/.rustup"
  cp /root/.rustup/settings.toml "$H/.rustup/settings.toml.new" \
    && mv "$H/.rustup/settings.toml.new" "$H/.rustup/settings.toml"
  chown "$U:" "$H/.rustup" "$H/.rustup/settings.toml"
  mkdir -p "$H/.rustup/tmp" "$H/.rustup/downloads"
  chown "$U:" "$H/.rustup/tmp" "$H/.rustup/downloads"
fi
mkdir -p "$H/.cargo/bin"
# Cargo tools root installed since the last call (copy only what is missing).
cp -an /root/.cargo/bin/. "$H/.cargo/bin/" 2>/dev/null
# Crates root fetched since the last call (copy only what is missing).
if [ -d /root/.cargo/registry ]; then
  mkdir -p "$H/.cargo/registry"
  cp -an /root/.cargo/registry/. "$H/.cargo/registry/" 2>/dev/null
fi
find "$H/.cargo" ! -user "$U" -exec chown -h "$U:" {} + 2>/dev/null
# The proxy CA bundle lives under /root (mode 700); dev gets a fresh copy.
install -o "$U" -m 644 /root/.ccr/ca-bundle.crt "$H/ca-bundle.crt"
mkdir -p "$H/tmp" && chown "$U:" "$H/tmp"

# Chromium: probe once whether it starts sandboxed as dev; else a wrapper.
CHROME=$(ls -d /opt/pw-browsers/chromium-*/chrome-linux64/chrome 2>/dev/null | sort -V | tail -1)
BROWSER_ENV=()
if [ -n "$CHROME" ]; then
  if [ ! -f "$H/.chrome-probe" ]; then
    if runuser -u "$U" -- timeout 30 "$CHROME" --headless --disable-gpu \
         --user-data-dir="$H/tmp/chrome-probe" --dump-dom about:blank >/dev/null 2>&1; then
      echo sandboxed >"$H/.chrome-probe"
    else
      echo nosandbox >"$H/.chrome-probe"
    fi
    rm -rf "$H/tmp/chrome-probe"
  fi
  if [ "$(cat "$H/.chrome-probe")" = nosandbox ]; then
    mkdir -p "$H/bin"
    printf '#!/bin/sh\nexec %s --no-sandbox "$@"\n' "$CHROME" >"$H/bin/chrome"
    chmod 755 "$H/bin/chrome"; chown -R "$U:" "$H/bin"
    BROWSER_ENV=(ACQ_TEST_BROWSER="$H/bin/chrome")
  else
    BROWSER_ENV=(ACQ_TEST_BROWSER="$CHROME")
  fi
fi

# --- ownership fix-up -----------------------------------------------------
t0=$(date +%s)
find "$REPO" ! -user "$U" -exec chown -h "$U:" {} +
echo "as-dev: ownership fix-up took $(( $(date +%s) - t0 ))s" >&2

# --- run the command as dev --------------------------------------------------
P=
for v in HTTPS_PROXY https_proxy HTTP_PROXY http_proxy NO_PROXY no_proxy; do
  [ -n "${!v-}" ] && P="$P $v=${!v}"
done
CA=$H/ca-bundle.crt
cd "$REPO" || exit 2
# shellcheck disable=SC2086
exec runuser -u "$U" -- env -i \
  HOME="$H" USER="$U" LOGNAME="$U" SHELL=/bin/bash \
  LANG="${LANG:-C.UTF-8}" TERM="${TERM:-dumb}" TMPDIR="$H/tmp" \
  PATH="$H/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin" \
  CARGO_HOME="$H/.cargo" RUSTUP_HOME="$H/.rustup" \
  SSL_CERT_FILE="$CA" CARGO_HTTP_CAINFO="$CA" GIT_SSL_CAINFO="$CA" \
  CURL_CA_BUNDLE="$CA" REQUESTS_CA_BUNDLE="$CA" \
  $P "${BROWSER_ENV[@]}" \
  "$@"
