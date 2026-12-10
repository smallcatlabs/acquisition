#!/bin/bash
# first-contact.sh — the first live call on a new endpoint (the live-run
# skill, "A first contact on a new endpoint"): one `acq` command on a
# fresh daemon under an exact send ceiling, the daemon watched for the
# stop (C218: the run ends at the first 429 or block it journals), its
# journal held to provenance.json after (C84).
#
#   tools/first-contact.sh <sends> <acq args...>          # live, from a terminal
#   tools/first-contact.sh --mock <sends> <acq args...>   # rehearsal, any shell
#
# <sends> is the ceiling: 3 for a fresh daemon (a token POST, the HEAD
# probe, the GET), 2 when the access token the daemon restores is still
# fresh (C135, `acq auth status`), one fewer on a route sent with no probe.
# The command must end when its daemon goes away: it gets no stdin, and
# `web`, which runs until Ctrl-C, is refused. Live, it logs nobody in (`acq auth`). Mock,
# it makes a scratch world under runs/mock/, logs a mock account in, and
# logs it out after.
#
# The bundle, runs/<date>-first-contact/, its path printed on every exit
# once it exists:
#   provenance.json, provenance.txt   HEAD and both executables' hashes, and the journal held to them
#   acq.out                           the command's own output, both streams
#   sends.jsonl, daemon.out, log/     the journal, the daemon's output and its log
#   stop.txt                          when the run stopped: the journal's line and why
set -euo pipefail

here=$(cd "$(dirname "$0")/.." && pwd)
ACQ="$here/target/debug/acq"
ACQD="$here/target/debug/acqd"   # the daemon beside acq (C82); the launcher starts it
. "$here/tools/preflight.sh"

usage="usage: first-contact.sh [--mock] <sends> <acq args...>"
MODE=live
if [ "${1:-}" = --mock ]; then MODE=mock; shift; fi
if [ $# -lt 2 ]; then echo "$usage" >&2; exit 2; fi
SENDS=$1
shift

# ---- the entry checks, before the preflight ---------------------------------

ceiling_ok "$SENDS" || exit 2
# The verb: the first word that is neither a flag nor `--account`'s value.
verb=
skip=0
for arg in "$@"; do
    if [ "$skip" = 1 ]; then skip=0; continue; fi
    case "$arg" in
    --account) skip=1 ;;
    -*) ;;
    *) verb=$arg; break ;;
    esac
done
if [ "$verb" = web ]; then
    echo "refusing: \`acq web\` runs until Ctrl-C, and a first contact's command must end when its daemon goes away: name the verb the page would run (\`acq refresh\`, \`acq leagues\`)" >&2
    exit 2
fi
if [ "$MODE" = live ] && [ ! -t 0 ]; then
    echo "refusing: stdin is not a terminal — a live run is a person's (the live-run skill)" >&2
    exit 2
fi
refuse_leftovers
for tool in jq python3 curl; do
    command -v "$tool" >/dev/null || { echo "$tool is required" >&2; exit 2; }
done

RUN_DIR="$here/runs/$(date -u +%F)-first-contact"
# rehearsals live apart from the evidence the ledger cites
if [ "$MODE" = mock ]; then RUN_DIR="$here/runs/mock/$(date -u +%F)-first-contact"; fi
# one directory per attempt
if [ -d "$RUN_DIR" ] && [ -n "$(ls -A "$RUN_DIR")" ]; then
    RUN_DIR="$RUN_DIR-$(date -u +%H%M%S)"
fi
mkdir -p "$RUN_DIR"

finish() {
    if [ -n "$WATCH_PID" ]; then
        # A Ctrl-C reaches the daemon too, which then drains and leaves by
        # itself (C133), and the watcher's stop request joins that exit.
        echo "*** stopping daemon $DAEMON_PID: it drains and leaves within 18 s." >&2
        stop_daemon || true
    fi
    if [ -e "$RUN_DIR/stop.txt" ]; then
        echo "*** the run stopped at a line its daemon journaled: $RUN_DIR/stop.txt (the live-run skill, \"If a run stops\")" >&2
    fi
    echo "bundle: $RUN_DIR"
}
trap finish EXIT

# The socket derives from the world (C83): the owner's in live mode, the
# run's scratch store in mock. The journal and log are this run's alone.
if [ "$MODE" = live ]; then
    export ACQ_PROVIDER=ggg   # the default (C88), said so the run's environment reads whole
else
    export ACQ_PROVIDER=mock
    export ACQ_STORE_DIR="$RUN_DIR/store"
fi
JOURNAL="$RUN_DIR/sends.jsonl"
export ACQ_LOG_DIR="$RUN_DIR/log"

# No spawn, a clean tree, no daemon, a locked build, and provenance.json.
preflight
# No queue left on disk to spend the ceiling before the command's send.
refuse_queue
echo "first contact ($MODE): $ver at $tip, acq $*, under a ceiling of $SENDS sends"

if [ "$MODE" = mock ]; then
    run_watched 2 daemon-login.out mock_login first-contact
fi

# Its stdin is closed: a command that waited on the terminal would
# outlive its daemon.
contact() { "$ACQ" "$@" </dev/null 2>&1 | tee "$RUN_DIR/acq.out"; }
rc=0
run_watched "$SENDS" daemon.out contact "$@" || rc=$?

if [ "$MODE" = mock ] && [ ! -e "$RUN_DIR/stop.txt" ]; then
    run_watched 2 daemon-logout.out "$ACQ" auth logout >/dev/null
fi

# What was sent, and which daemon sent it.
[ -f "$JOURNAL" ] || { echo "*** no journal was written at $JOURNAL" >&2; exit 1; }
echo ""
echo "the journal ($JOURNAL), its sends:"
jq -r 'select(.method != null) | "    \(.method) \(.path) \(.status // "no answer")\(if .block then ", a block" else "" end)"' "$JOURNAL"
provenance_matches_journal "$JOURNAL" >"$RUN_DIR/provenance.txt"
if [ "$rc" != 0 ]; then
    echo "*** acq exited $rc (acq.out)" >&2
    exit "$rc"
fi
if [ "$MODE" = live ]; then
    echo "next: read the journal before anything else (the live-run skill), then the RUN-LEDGER.md row."
fi
