#!/usr/bin/env bash
# release-smoke.sh — C82's acceptance check on one release archive, run
# by `.github/workflows/release.yml` on every archive it makes and
# runnable by hand on any of them:
#
#   1. Extracted into an empty directory, the archive holds `acq`, `acqd`,
#      `acq-mcp` and `acq-desktop` (`.exe` on Windows), both licences and
#      the notices, and a `.tar.gz` lists no AppleDouble `._` entry.
#   2. `acq version --json` names the `acqd` beside it — the extracted
#      one, by file, not by spelling — and the version `acq` and
#      `acq-desktop` report is the one the archive's name carries
#      (`acquisition-<version>-<target>`, as the packager names it).
#   2b. The archive is a released build (C88, the build decides its
#      world): with no provider and no store named, the extracted `acq`
#      wants the real provider, and on macOS and Linux, under a scratch
#      home, it looks for its store in that home's data directory, at
#      the path the live drivers name it by (`users_store` in
#      `tools/preflight.sh`, so the two cannot drift apart unseen). Read
#      from two verbs that observe only: no daemon is started and
#      nothing is sent. An archive packed from a build without
#      `ACQ_RELEASE_BUILD` set at compile time fails here. Not the root
#      on Windows, whose data directory no variable moves.
#   3. On macOS and Linux, `acq` symlinked from another directory names
#      the same `acqd` (the locator canonicalises first). Not on Windows:
#      a standard user's symlink is an untrusted mount point there
#      (`PLATFORMS-SLICE.md` at `b6197a82`, "What the runs taught").
#   4. A mock login, the daemon's status, and a stop, through the
#      extracted binaries: the login completes, the daemon that answers
#      is the extracted `acqd` and is compatible, and the stop stops it.
#   5. Before the stop, the extracted `acq-mcp` run over stdio: it
#      answers `initialize` and a `daemon_status` call, reports that same
#      daemon running, compatible and mock, and exits when its stdin
#      closes.
#   6. Before the stop too, the extracted `acq-desktop --no-window` on the
#      account the login made, no browser started: the address it prints
#      first answers with the window's page, and an interrupt, its Ctrl-C,
#      ends it with success and closes the address. On Windows, where Git
#      Bash's kill has delivered no Ctrl-C to a Windows program, a window
#      the interrupt has not ended is killed as cleanup and its end is not
#      checked: the line says so.
#
# Mock only (C88): ACQ_PROVIDER=mock, ACQ_NO_KEYRING=1, and a scratch
# store and log directory — never the real provider, never a keychain.
# Needs bash, curl and jq, and python3 for a `.tar.gz` (all on GitHub's
# runners; Git Bash on Windows).
#
#   tools/release-smoke.sh <archive.tar.gz | archive.zip>
set -euo pipefail

[ $# -eq 1 ] || { echo "usage: $0 <archive>" >&2; exit 2; }
archive=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
[ -f "$archive" ] || { echo "release-smoke: no archive at $1" >&2; exit 2; }

windows=
case "${OSTYPE:-}" in msys* | cygwin*) windows=1 ;; esac
exe=${windows:+.exe}
# A path as acq prints it, in this shell's spelling.
native() { if [ -n "$windows" ]; then cygpath -u "$1"; else printf '%s\n' "$1"; fi; }
fail() { echo "release-smoke: FAIL — $*" >&2; exit 1; }

# What the cleanup reads, the daemon's world among it: each set here,
# before the trap, so a value the caller's environment holds never
# reaches it, and assigned after only from what the smoke itself makes
# or starts.
dir=
desktop=
work=$(mktemp -d)
unset ACQ_GGG ACQ_MAX_SENDS ACQ_IDLE_SHUTDOWN ACQ_NO_SPAWN
export ACQ_PROVIDER=mock ACQ_NO_KEYRING=1
export ACQ_STORE_DIR=$work/store ACQ_LOG_DIR=$work/logs
cleanup() {
    # an acq-desktop the smoke started and has not seen end, killed and
    # given 5 s to be gone before its files are removed
    if [ -n "$desktop" ]; then
        kill -9 "$desktop" 2>/dev/null || true
        for _ in $(seq 50); do kill -0 "$desktop" 2>/dev/null || break; sleep 0.1; done
    fi
    "${dir:-/nonexistent}/acq$exe" daemon stop >/dev/null 2>&1 || true
    rm -rf "$work"
}
trap cleanup EXIT

# The version the archive's name carries: acquisition-<version>-<target>,
# the target a triple as release.yml names one.
base=$(basename "$archive")
base=${base%.tar.gz}
base=${base%.zip}
built=$(sed -E -n 's/^acquisition-(.+)-[a-z0-9_]+-(apple|pc|unknown)-[a-z0-9]+(-[a-z0-9]+)?$/\1/p' <<<"$base")
[ -n "$built" ] || fail "$(basename "$archive") is not named as the packager names an archive, acquisition-<version>-<target>"

# 1. The archive's contents, under one top-level directory.
mkdir "$work/x"
case "$archive" in
    *.zip)
        if [ -n "$windows" ]; then
            powershell -NoProfile -Command \
                "Expand-Archive -LiteralPath '$(cygpath -w "$archive")' -DestinationPath '$(cygpath -w "$work/x")'"
        else
            unzip -q "$archive" -d "$work/x"
        fi
        ;;
    *.tar.gz)
        tar -xzf "$archive" -C "$work/x"
        # No AppleDouble `._` entry: macOS's `tar` merges them into the
        # file they describe and never shows them, but a `tar` elsewhere
        # and Python's `tarfile` unpack them as files of their own. A
        # macOS `tar` writes them unless COPYFILE_DISABLE=1 is set.
        appledouble=$(python3 -I -c '
import sys, tarfile
with tarfile.open(sys.argv[1]) as t:
    print(" ".join(m.name for m in t if m.name.rsplit("/", 1)[-1].startswith("._")))
' "$archive") || fail "python3 could not list $archive"
        [ -z "$appledouble" ] || fail "the archive holds AppleDouble entries (a macOS tar without COPYFILE_DISABLE=1): $appledouble"
        ;;
    *) fail "not a .zip or .tar.gz: $archive" ;;
esac
tops=("$work/x"/*)
[ ${#tops[@]} -eq 1 ] && [ -d "${tops[0]}" ] || fail "the archive does not hold one top-level directory"
dir=${tops[0]}
for f in "acq$exe" "acqd$exe" "acq-mcp$exe" "acq-desktop$exe"; do
    [ -x "$dir/$f" ] || fail "no executable $f in $(basename "$dir")"
done
for f in LICENSE-MIT LICENSE-APACHE THIRD-PARTY-NOTICES.md; do
    [ -s "$dir/$f" ] || fail "no $f in $(basename "$dir")"
done
echo "release-smoke: contents ok ($(basename "$dir"))"

# 2. The sibling, as the extracted acq names it.
version=$("$dir/acq$exe" version --json) || fail "acq version: $version"
named=$(jq -r '.acqd.path // empty' <<<"$version")
[ -n "$named" ] || fail "acq version names no acqd: $version"
[ "$(native "$named")" -ef "$dir/acqd$exe" ] || fail "acq names $named, not the acqd beside it"
[ "$(jq -r .version <<<"$version" | tr -d '\r')" = "$built" ] \
    || fail "acq version reports another version than the archive's name, $built: $version"
echo "release-smoke: sibling ok ($built, contract $(jq -r .contract <<<"$version"))"
desktop_version=$("$dir/acq-desktop$exe" --version) || fail "acq-desktop --version: $desktop_version"
desktop_version=$(tr -d '\r' <<<"$desktop_version")
[ "$desktop_version" = "acq-desktop $built" ] \
    || fail "acq-desktop --version says \"$desktop_version\", not the archive's version, $built"
echo "release-smoke: acq-desktop's version ok ($desktop_version)"

# 2b. A released build's defaults, read by verbs that observe only.
mkdir "$work/home"
bare() { (unset ACQ_PROVIDER ACQ_STORE_DIR ACQ_LOG_DIR XDG_DATA_HOME; HOME=$work/home ACQ_NO_SPAWN=1 "$dir/acq$exe" "$@"); }
wants=$(bare version --json | jq -r .provider | tr -d '\r')
[ "$wants" = ggg ] || fail "with no provider named the extracted acq wants \"$wants\", not the real provider: the build was not stamped a release (ACQ_RELEASE_BUILD at compile time)"
looked=$(bare store status --account nobody --json | jq -r .error | tr -d '\r') || true
case "$looked" in
    *dev-world*) fail "with no store named the extracted acq looks in a development world: $looked" ;;
esac
if [ -z "$windows" ]; then
    expected=$(unset XDG_DATA_HOME; HOME=$work/home; . "$(dirname "$0")/preflight.sh"; users_store)/ggg
    case "$looked" in
        *"$expected (provider ggg)"*) ;;
        *) fail "with no store named the extracted acq does not look in its user's data directory, $expected: $looked" ;;
    esac
fi
echo "release-smoke: a released build's defaults ok (provider ggg${windows:+, root not read on Windows})"

# 3. A symlinked acq resolves the same acqd.
if [ -z "$windows" ]; then
    mkdir "$work/bin"
    ln -s "$dir/acq" "$work/bin/acq"
    named=$("$work/bin/acq" version --json | jq -r '.acqd.path // empty')
    [ -n "$named" ] && [ "$named" -ef "$dir/acqd" ] || fail "a symlinked acq names ${named:-no acqd}, not $dir/acqd"
    echo "release-smoke: symlinked acq ok"
fi

# 4. Mock login → status → stop. The login prints its URL and waits for
# the mock's approval, which redirects to the daemon's callback (-L).
"$dir/acq$exe" auth --no-browser --json >"$work/auth.out" 2>"$work/auth.err" &
auth=$!
url=
for _ in $(seq 100); do
    url=$(head -n 1 "$work/auth.out" 2>/dev/null | jq -r '.authorize_url // empty' 2>/dev/null || true)
    [ -n "$url" ] && break
    kill -0 "$auth" 2>/dev/null || break
    sleep 0.1
done
[ -n "$url" ] || fail "acq auth printed no authorize_url: $(cat "$work/auth.out" "$work/auth.err")"
approve=$(sed 's#/authorize?#/approve?#' <<<"$url")
curl -sfL --max-time 20 "$approve" >/dev/null || fail "the mock's approval did not complete"
wait "$auth" || fail "acq auth exited non-zero: $(cat "$work/auth.out" "$work/auth.err")"
status=$("$dir/acq$exe" daemon status --json)
jq -e '.running == true and .compatible == true and .provider == "mock"' >/dev/null <<<"$status" \
    || fail "after the login the daemon is not a running, compatible mock: $status"
ran=$(jq -r '.artifact.path // empty' <<<"$status")
[ -n "$ran" ] && [ "$(native "$ran")" -ef "$dir/acqd$exe" ] || fail "the daemon runs ${ran:-nothing}, not the extracted acqd"
# 5. The extracted acq-mcp, with the daemon up: `initialize`, the
# `notifications/initialized` notification and a `tools/call` of
# `daemon_status`, one JSON-RPC message per line on its stdin. Its stdin
# stays open until the call's answer is out (bounded), so the server is
# never asked to answer after its input closed; then it must exit on the
# close, and a server still running when the bound runs out is killed
# and fails the smoke. The daemon it reports must be the running,
# compatible mock daemon the login started — the extracted acqd.
mcp_out=$work/mcp.out
answered() { grep -q '"id":2' "$mcp_out" 2>/dev/null; }
{
    printf '%s\n' \
        '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"release-smoke","version":"0"}}}' \
        '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
        '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"daemon_status","arguments":{}}}'
    for _ in $(seq 200); do answered && break; sleep 0.1; done
} | "$dir/acq-mcp$exe" >"$mcp_out" 2>"$work/mcp.err" &
mcp=$!
for _ in $(seq 300); do kill -0 "$mcp" 2>/dev/null || break; sleep 0.1; done
if kill -0 "$mcp" 2>/dev/null; then
    kill "$mcp" 2>/dev/null || true
    fail "acq-mcp did not exit when its stdin closed: $(cat "$mcp_out" "$work/mcp.err")"
fi
wait "$mcp" || fail "acq-mcp exited non-zero: $(cat "$mcp_out" "$work/mcp.err")"
answered || fail "acq-mcp never answered the daemon_status call: $(cat "$mcp_out" "$work/mcp.err")"
reported=$(grep '"id":2' "$mcp_out" | jq -c '.result.content[0].text | fromjson')
jq -e '.running == true and .compatible == true and .provider == "mock"' >/dev/null <<<"$reported" \
    || fail "acq-mcp does not report a running, compatible mock daemon: $(cat "$mcp_out")"
ran=$(jq -r '.artifact.path // empty' <<<"$reported")
[ -n "$ran" ] && [ "$(native "$ran")" -ef "$dir/acqd$exe" ] || fail "acq-mcp reports a daemon running ${ran:-nothing}, not the extracted acqd"
echo "release-smoke: acq-mcp ok (daemon_status over stdio)"
# 6. The extracted acq-desktop, the daemon up as a user's is after a
# login, on the account that login made (`acq auth`'s answer, after the
# URL, names it), with --no-window: no browser is started. The first
# line it prints is the window's address, which must answer with the
# window's page (by the asker it loads, `assets/ask.js`, which no other
# page here serves). Then the Ctrl-C its own words say stops it, sent as
# an interrupt: a program that ends by itself within the wait, on any
# system, must exit with success, and its address must answer no more.
# One that does not end fails the smoke, except on Windows: Git Bash's
# kill, the builtin's and `kill -f`'s, delivered no Ctrl-C to a Windows
# program under Git for Windows 2.56.1, so there a window still running
# 5 s after the interrupt is left to the cleanup, which kills it; nothing
# of its end is checked, and the line says the page was served and its
# end by Ctrl-C not checked. Each wait is bounded, and a program still
# running when the smoke fails is killed by the cleanup.
account=$(sed 1d "$work/auth.out" | jq -r '.username // empty' 2>/dev/null | tr -d '\r') || account=
[ -n "$account" ] || fail "acq auth named no account: $(cat "$work/auth.out")"
"$dir/acq-desktop$exe" --no-window --account "$account" >"$work/desktop.out" 2>"$work/desktop.err" &
desktop=$!
address=
for _ in $(seq 300); do
    address=$(head -n 1 "$work/desktop.out" 2>/dev/null | tr -d '\r' || true)
    case "$address" in http://127.0.0.1:*) break ;; esac
    address=
    kill -0 "$desktop" 2>/dev/null || break
    sleep 0.1
done
[ -n "$address" ] || fail "acq-desktop printed no loopback address: $(cat "$work/desktop.out" "$work/desktop.err")"
address=${address%%#*}
page=$(curl -sf --max-time 20 "$address") || fail "the window's address $address answered with no page"
grep -qF 'src="assets/ask.js"' <<<"$page" || fail "$address answers with another page than the window's: $page"
grep -qF 'Ctrl-C' "$work/desktop.out" || fail "acq-desktop does not say Ctrl-C stops it: $(cat "$work/desktop.out")"
kill -INT "$desktop" || fail "acq-desktop could not be sent its Ctrl-C"
bound=100
[ -z "$windows" ] || bound=50
for _ in $(seq "$bound"); do kill -0 "$desktop" 2>/dev/null || break; sleep 0.1; done
if ! kill -0 "$desktop" 2>/dev/null; then
    wait "$desktop" || fail "acq-desktop exited non-zero at its Ctrl-C: $(cat "$work/desktop.out" "$work/desktop.err")"
    desktop=
    if curl -s --max-time 5 -o /dev/null "$address"; then
        fail "the window's address $address still answers after its program ended"
    fi
    echo "release-smoke: acq-desktop ok ($account's window served at its address with no browser, ended by its Ctrl-C)"
elif [ -n "$windows" ]; then
    # left to the cleanup, which kills it: a killed program's closed
    # address would show nothing of its end
    echo "release-smoke: acq-desktop served $account's window at its address with no browser; its end by Ctrl-C is not checked on this system: Git Bash's interrupt did not end it within 5 s, and the cleanup kills it"
else
    fail "acq-desktop did not end within 10 s of its Ctrl-C: $(cat "$work/desktop.out" "$work/desktop.err")"
fi
stopped=$("$dir/acq$exe" daemon stop --json)
jq -e '.stopped == true' >/dev/null <<<"$stopped" || fail "the stop did not stop it: $stopped"
echo "release-smoke: mock login, status and stop ok"
echo "release-smoke: ok — $(basename "$archive")"
