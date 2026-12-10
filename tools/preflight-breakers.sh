#!/bin/bash
# preflight-breakers.sh — stages every refusal of provenance_matches_journal
# (tools/preflight.sh, C84) and requires each: a journal that passes, then a
# header removed, a send whose pid has no header, no header at all, a
# header naming another acqd, another contract, a pid the OS reused for
# the successor (a second lifetime: passes), and a provenance.json
# without the hashes; and every path in preflight's dirty-file list
# exists, staged with a deleted document added to a copy. Each case runs the
# function in a subshell (it exits 2 on refusal) and names the property it
# expects in the refusal.
#
# Then C218, the driver's stop: each form of a journal line the rule
# passes and each it stops on (`first_stop`); the launcher, its watcher
# and `run_watched` against a stand-in `acqd` (it writes its header and
# the lines a case gives it, and records each signal it gets) and a
# stand-in `acq` (it answers `daemon status --json` with that pid); and
# `first-contact.sh`'s entry checks. CI runs this (gate-linux.yml); a few
# seconds.
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
RUN_DIR="$work"; MODE=mock; ACQ="$work/bin/acq"; ACQD="$work/bin/acqd"
. "$here/tools/preflight.sh"

good() {
    cat <<'J'
{"event":"open","pid":1,"contract":"cccccccccccc","daemon":"dddd","clock":"system","ts":"t"}
{"pid":1,"method":"POST","route":"oauth-token","status":200}
{"pid":1,"method":"GET","route":"profile@A#1","status":200}
{"event":"open","pid":2,"contract":"cccccccccccc","daemon":"dddd","clock":"system","ts":"t"}
{"pid":2,"method":"POST","route":"oauth-token","status":200}
{"pid":2,"method":"HEAD","route":"stash@A#1","status":204}
{"pid":2,"method":"GET","route":"stash@A#1","status":200}
J
}
echo '{"contract":"cccccccccccc","acqd_sha256":"dddd"}' >"$work/provenance.json"

fails=0
expect() { # <name> <pass|fail> <needle in the refusal> <journal file>
    local name=$1 want=$2 needle=$3 journal=$4 out rc
    out=$( (provenance_matches_journal "$journal") 2>&1 ); rc=$?
    if [ "$want" = pass ] && [ $rc -eq 0 ]; then echo "ok   $name: passed"; return; fi
    if [ "$want" = fail ] && [ $rc -ne 0 ] && [[ $out == *"$needle"* ]]; then echo "ok   $name: refused, naming: $needle"; return; fi
    echo "FAIL $name: rc $rc, wanted $want${needle:+ naming \"$needle\"}:"; echo "$out" | sed 's/^/     /'; fails=$((fails+1))
}

good >"$work/good.jsonl"
expect "a whole journal" pass "" "$work/good.jsonl"
good | grep -v '"open","pid":2' >"$work/header-removed.jsonl"
expect "the second lifetime's header removed" fail "pid 2: POST oauth-token under pid 1's header, not its own" "$work/header-removed.jsonl"
good | sed -n '2,$p' >"$work/first-header-removed.jsonl"
expect "the first lifetime's header removed" fail "pid 1: POST oauth-token with no open header before it" "$work/first-header-removed.jsonl"
good | sed 's/{"pid":2,"method":"GET"/{"pid":3,"method":"GET"/' >"$work/unmatched.jsonl"
expect "a send whose pid has no header" fail "pid 3: GET stash@A#1 under pid 2's header, not its own" "$work/unmatched.jsonl"
good | grep -v '"event":"open"' >"$work/no-headers.jsonl"
expect "no header at all" fail "no open header in the journal at all" "$work/no-headers.jsonl"
good | sed '4s/"daemon":"dddd"/"daemon":"eeee"/' >"$work/other-daemon.jsonl"
expect "a header naming another acqd" fail "pid 2: header names contract cccccccccccc daemon eeee" "$work/other-daemon.jsonl"
good | sed '1s/"contract":"cccccccccccc"/"contract":"bbbbbbbbbbbb"/' >"$work/other-contract.jsonl"
expect "a header naming another contract" fail "pid 1: header names contract bbbbbbbbbbbb" "$work/other-contract.jsonl"
good | sed 's/"pid":2/"pid":1/' >"$work/reused.jsonl"
expect "a pid the OS reused for the successor lifetime" pass "" "$work/reused.jsonl"
: >"$work/empty.jsonl"
expect "an empty journal" fail "no open header in the journal at all" "$work/empty.jsonl"
echo '{"contract":"cccccccccccc"}' >"$work/provenance.json"
expect "a provenance.json without the acqd hash" fail "names no contract or acqd hash" "$work/good.jsonl"

# The dirty-file list: `git status -- <path>` names nothing for a path
# that is gone, so a deleted one there watches nothing and says so
# nowhere.
missing_paths() { # <preflight file>: each path its list names that is not in the tree
    local list p
    list=$(sed -n 's/.*git -C "$here" status --porcelain -- \(.*\))$/\1/p' "$1")
    [ -n "$list" ] || { echo "no dirty-file list in $1"; return 1; }
    for p in $list; do [ -e "$here/$p" ] || echo "a listed path is not in the tree: $p"; done
}
expect_paths() { # <name> <pass|fail> <needle> <preflight file>
    local name=$1 want=$2 needle=$3 out rc
    out=$(missing_paths "$4"); rc=$?
    [ -n "$out" ] && [ $rc -eq 0 ] && rc=1
    if [ "$want" = pass ] && [ $rc -eq 0 ]; then echo "ok   $name: passed"; return; fi
    if [ "$want" = fail ] && [ $rc -ne 0 ] && [[ $out == *"$needle"* ]]; then echo "ok   $name: refused, naming: $needle"; return; fi
    echo "FAIL $name: rc $rc, wanted $want${needle:+ naming \"$needle\"}:"; echo "$out" | sed 's/^/     /'; fails=$((fails+1))
}
expect_paths "the dirty-file list, every path in the tree" pass "" "$here/tools/preflight.sh"
sed 's/ RUN-LEDGER.md AGENTS.md / RUN-LEDGER.md LIVE-TESTING.md AGENTS.md /' "$here/tools/preflight.sh" >"$work/preflight-deleted.sh"
expect_paths "a deleted document in the dirty-file list" fail "a listed path is not in the tree: LIVE-TESTING.md" "$work/preflight-deleted.sh"
grep -v 'status --porcelain' "$here/tools/preflight.sh" >"$work/preflight-no-list.sh"
expect_paths "no dirty-file list to read" fail "no dirty-file list" "$work/preflight-no-list.sh"

# ---- C218: the rule ----------------------------------------------------------

header() { printf '{"clock":"system","contract":"c","daemon":"d","event":"open","pid":%s,"ts":"t"}\n' "${1:-7}"; }
send() { # <status json> [extra fields]: a send line as the journal writes one
    printf '{"pid":7,"method":"GET","route":"r","path":"/p","status":%s,"error":null,"ok":false,"counted":true,"rate":{},"wait_ms":0%s}\n' "$1" "${2:-}"
}
# expect_rule <name> <pass|stop> <needle in the output> <journal> [offset] [final]
expect_rule() {
    local name=$1 want=$2 needle=$3 journal=$4 out rc=0
    out=$(first_stop "$journal" "${5:-0}" ${6:+final}) || rc=$?
    if [ "$want" = pass ] && [ $rc -eq 0 ] && [ -z "$out" ]; then echo "ok   $name: passes"; return; fi
    if [ "$want" = stop ] && [ $rc -eq 1 ] && [[ $out == *"$needle"* ]]; then echo "ok   $name: stops, naming: $needle"; return; fi
    echo "FAIL $name: rc $rc, wanted $want${needle:+ naming \"$needle\"}:"; echo "$out" | sed 's/^/     /'; fails=$((fails+1))
}
{
    header
    send null ',"error":"connection reset"'
    send 200 ',"ok":true'
    send 204
    send 403 ',"shape":"unclassified","block":false'
    send 401 ',"shape":"unclassified","block":false'
    send 503 ',"shape":"origin","block":false'
    send 522 ',"shape":"cloudflare","block":false'
} >"$work/passes.jsonl"
expect_rule "the header, and sends of no answer, a 2xx and non-2xx answers that are no block" pass "" "$work/passes.jsonl"
expect_rule "the same once its daemon is gone" pass "" "$work/passes.jsonl" 0 final
{ header; send 429 ',"shape":"unclassified","block":false'; } >"$work/429.jsonl"
expect_rule "GGG's 429" stop "reason: a 429" "$work/429.jsonl"
{ header; send 403 ',"shape":"unclassified","block":true'; } >"$work/block.jsonl"
expect_rule "a block" stop "reason: a block" "$work/block.jsonl"
{ header; send 429 ',"shape":"unclassified","block":true'; } >"$work/block-429.jsonl"
expect_rule "Cloudflare's 429, a block" stop "reason: a block" "$work/block-429.jsonl"
{ header; send 403 ',"shape":"unclassified"'; } >"$work/no-block.jsonl"
expect_rule "a 403 with no block" stop "reason: a 403 whose block is not the boolean false" "$work/no-block.jsonl"
{ header; send 403 ',"shape":"unclassified","block":"false"'; } >"$work/text-block.jsonl"
expect_rule "a 403 whose block is the text \"false\"" stop "reason: a 403 whose block is not the boolean false" "$work/text-block.jsonl"
{ header; echo '{"pid":7,"method":"GET","route":"r","ok":false}'; } >"$work/no-status.jsonl"
expect_rule "a send with no status key" stop "reason: a send with no status" "$work/no-status.jsonl"
{ header; send '"429"' ',"block":false'; } >"$work/text-status.jsonl"
expect_rule "a send whose status is text" stop "reason: a send whose status is not a number" "$work/text-status.jsonl"
{ header; echo 'not json'; } >"$work/not-json.jsonl"
expect_rule "a line that is not JSON" stop "reason: a line that is not JSON" "$work/not-json.jsonl"
{ header; echo '{"event":"close","pid":7}'; } >"$work/other-event.jsonl"
expect_rule "a line neither the header nor a send" stop "reason: a line that is neither" "$work/other-event.jsonl"
{ header; send 200 ',"ok":true'; send 429 ',"route":"first","block":false'; send 403 ',"block":true'; } >"$work/two.jsonl"
expect_rule "two stopping lines in one read: the first named" stop '"route":"first"' "$work/two.jsonl"
expect_rule "two stopping lines in one read: the first's reason" stop "reason: a 429" "$work/two.jsonl"
{ header; send 200 ',"ok":true'; printf '{"pid":7,"method":"GET","status":4'; } >"$work/torn.jsonl"
expect_rule "a torn last line while its daemon lives" pass "" "$work/torn.jsonl"
expect_rule "a torn last line once its daemon is gone" stop "reason: a line its daemon never finished" "$work/torn.jsonl" 0 final
{ header; send 429 ',"block":false'; } >"$work/before.jsonl"
before=$(wc -c <"$work/before.jsonl" | tr -d ' ')
{ header 8; send 200 ',"ok":true'; } >>"$work/before.jsonl"
expect_rule "a stop line before the offset" pass "" "$work/before.jsonl" "$before"
expect_rule "the same line read from byte 0" stop "reason: a 429" "$work/before.jsonl"
expect_rule "a missing journal while its daemon lives" pass "" "$work/missing.jsonl"
expect_rule "a missing journal once its daemon is gone" stop "reason: the journal cannot be read" "$work/missing.jsonl" 0 final

# ---- C218: the launcher and its watcher ----------------------------------------

mkdir -p "$work/bin"
# The stand-in daemon: its own pid and ceiling into $STANDIN/, then each
# line of $STANDIN/script (`header [pid]`, `line <json>`, `torn <text>`,
# `sleep <s>`, `exit`), then it waits for a signal, ten seconds at most;
# at the first, it says it is stopping (as `acqd` does, C133), then each
# line of $STANDIN/drain, then a second's drain. Every
# signal is a line of $STANDIN/signals, written as it is delivered: a
# shell's trap runs once for two signals that land in one `sleep`.
cat >"$ACQD" <<'PY'
#!/usr/bin/env python3
import os, signal, sys, time
d, journal = os.environ["STANDIN"], os.environ["ACQ_JOURNAL"]
with open(f"{d}/pid", "w") as f:
    f.write(f"{os.getpid()}\n")
with open(f"{d}/ceiling", "w") as f:
    f.write(os.environ.get("ACQ_MAX_SENDS", "") + "\n")
got = []
def record(sig, _frame):
    got.append(sig)
    open(f"{d}/stopping", "w").close()
    with open(f"{d}/signals", "a") as f:
        f.write(signal.Signals(sig).name + "\n")
for sig in (signal.SIGTERM, signal.SIGINT):
    signal.signal(sig, record)
def write(text):
    try:
        with open(journal, "a") as f:
            f.write(text)
    except OSError:
        sys.exit(1)
def step(cmd):
    verb, _, rest = cmd.partition(" ")
    if verb == "header":
        write('{"clock":"system","contract":"c","daemon":"d","event":"open","pid":%s,"ts":"t"}\n' % (rest or os.getpid()))
    elif verb == "line":
        write(rest + "\n")
    elif verb == "torn":
        write(rest)
    elif verb == "sleep":
        time.sleep(float(rest))
    elif verb == "exit":
        sys.exit(0)
for cmd in open(f"{d}/script").read().splitlines():
    if got:
        break
    step(cmd)
waited = 0
while not got and waited < 500:
    time.sleep(0.02)
    waited += 1
if got and os.path.exists(f"{d}/drain"):
    for cmd in open(f"{d}/drain").read().splitlines():
        step(cmd)
if got:
    time.sleep(1)
PY
# The stand-in acq: `daemon status --json` names the stand-in daemon's pid
# while it runs, and whether it is stopping, as the real one names the
# daemon on the world's socket; `jobs --json` is $STANDIN/jobs.json, and
# fails where there is none.
cat >"$ACQ" <<'SH'
#!/bin/bash
case "$*" in
"daemon status --json")
    pid=$(cat "$STANDIN/pid" 2>/dev/null)
    stopping=false; [ -e "$STANDIN/stopping" ] && stopping=true
    state=$(ps -p "${pid:-0}" -o stat= 2>/dev/null)
    case "$state" in '' | *Z*) echo '{}' ;; *) printf '{"pid":%s,"socket":"s","rails":{"stopping":%s}}\n' "$pid" "$stopping" ;; esac ;;
"jobs --json") cat "$STANDIN/jobs.json" ;;
jobs) echo "the stand-in's queue" ;;
*) echo "the stand-in acq answers daemon status --json and jobs alone" >&2; exit 2 ;;
esac
SH
chmod +x "$ACQD" "$ACQ"

# A fresh run for each case: its own bundle, journal and stand-in.
fresh() { # <name>
    RUN_DIR="$work/run-$1"; JOURNAL="$RUN_DIR/sends.jsonl"; STANDIN="$RUN_DIR/standin"
    export STANDIN
    mkdir -p "$STANDIN"; : >"$STANDIN/script"
    DAEMON_PID=; WATCH_PID=
}
signals() { if [ -f "$STANDIN/signals" ]; then grep -c . "$STANDIN/signals"; else echo 0; fi; }
started() { [ -f "$STANDIN/pid" ]; }
verdict() { # <name> <ok?> <what was seen>
    if [ "$2" = yes ]; then echo "ok   $1"; else echo "FAIL $1: $3"; echo "$OUT" | sed 's/^/     /'; fails=$((fails+1)); fi
}
is() { if eval "$1"; then echo yes; else echo no; fi; }

# ---- C218: the ceiling ---------------------------------------------------------

for n in 1 999999; do
    rc=0; OUT=$(ceiling_ok "$n" 2>&1) || rc=$?
    verdict "a ceiling of $n: taken" "$(is '[ $rc = 0 ]')" "rc $rc"
done
# The last two: the largest 64-bit number, and one past it, which the
# daemon would read as no ceiling at all.
for n in ten 0 -3 1000000 18446744073709551615 18446744073709551616; do
    rc=0; OUT=$(ceiling_ok "$n" 2>&1) || rc=$?
    verdict "a ceiling of $n: refused" "$(is '[ $rc = 1 ] && [[ $OUT == *"from 1 to 999999"* ]]')" "rc $rc"
done

fresh whole
printf '%s\n' header 'line {"pid":0,"method":"GET","status":200,"ok":true}' >"$STANDIN/script"
rc=0; OUT=$(run_watched 3 daemon.out true 2>&1) || rc=$?
verdict "a lifetime that journals no stop: launched, stopped by one signal, passed" \
    "$(is '[ $rc = 0 ] && [ "$(signals)" = 1 ] && [ ! -e "$RUN_DIR/stop.txt" ] && [ "$(cat "$STANDIN/ceiling")" = 3 ]')" \
    "rc $rc, $(signals) signal(s), ceiling $(cat "$STANDIN/ceiling" 2>/dev/null)"

fresh ten
rc=0; OUT=$(run_watched ten daemon.out true 2>&1) || rc=$?
verdict "a ceiling of ten: refused, its daemon never started" \
    "$(is '[ $rc = 2 ] && ! started && [[ $OUT == *"from 1 to 999999"* ]]')" "rc $rc"

fresh other-pid
printf '%s\n' 'header 1' >"$STANDIN/script"
rc=0; OUT=$( (launch_daemon 3 daemon.out) 2>&1) || rc=$?
verdict "a header naming another pid: the launch fails, its daemon stopped by one signal" \
    "$(is '[ $rc = 1 ] && [ "$(signals)" = 1 ] && [[ $OUT == *"names pid 1, not"* ]]')" "rc $rc, $(signals) signal(s)"

fresh no-journal
JOURNAL="$RUN_DIR/no-such-directory/sends.jsonl"
printf '%s\n' header >"$STANDIN/script"
rc=0; OUT=$( (launch_daemon 3 daemon.out) 2>&1) || rc=$?
verdict "a journal its daemon cannot write: the launch fails and the run stops" \
    "$(is '[ $rc = 1 ] && [[ $OUT == *"exited before it was up"* ]] && [[ $OUT == *"the journal cannot be read"* ]]')" "rc $rc"

fresh mid-command
printf '%s\n' header 'sleep 0.5' 'line {"pid":0,"method":"GET","route":"first","status":429,"block":false}' >"$STANDIN/script"
printf '%s\n' 'line {"pid":0,"method":"GET","route":"draining","status":429,"block":false}' >"$STANDIN/drain"
# A client that ends, and says it did well, as soon as the run stops,
# while its daemon still drains: the driver's stop comes in the drain.
# Ten seconds at most, so a watch that never stops fails the case.
client() { local n=0; while [ ! -e "$RUN_DIR/stop.txt" ] && [ $n -lt 500 ]; do sleep 0.02; n=$((n + 1)); done; return 0; }
rc=0; OUT=$(run_watched 3 daemon.out client 2>&1) || rc=$?
verdict "a stop under a command still running: it fails, says the line and why, and its daemon gets one signal" \
    "$(is '[ $rc != 0 ] && [[ $OUT == *"\"route\":\"first\""* ]] && [[ $OUT == *"reason: a 429"* ]] && [ "$(signals)" = 1 ] && grep -q "\"route\":\"first\"" "$RUN_DIR/stop.txt"')" \
    "rc $rc, $(signals) signal(s)"
STANDIN="$RUN_DIR/successor"; mkdir -p "$STANDIN"; printf '%s\n' header >"$STANDIN/script"
rc=0; OUT=$(launch_daemon 3 daemon2.out 2>&1) || rc=$?
verdict "after a stop: refused, its successor never started" \
    "$(is '[ $rc = 2 ] && ! started && [[ $OUT == *"this run stopped"* ]]')" "rc $rc"

fresh dies
printf '%s\n' header 'sleep 0.5' 'line {"pid":0,"method":"GET","status":403,"block":true}' exit >"$STANDIN/script"
rc=0; launch_daemon 3 daemon.out >"$RUN_DIR/launch.out" 2>&1 || rc=$?
first=$STANDIN
while alive "$DAEMON_PID"; do sleep 0.05; done
STANDIN="$RUN_DIR/successor"; mkdir -p "$STANDIN"; printf '%s\n' header >"$STANDIN/script"
# In this shell, never `$(...)`: the lifetime is this shell's to end.
rc2=0; launch_daemon 3 daemon2.out >>"$RUN_DIR/after.out" 2>&1 || rc2=$?
rc3=0; end_lifetime >>"$RUN_DIR/after.out" 2>&1 || rc3=$?
rc4=0; launch_daemon 3 daemon2.out >>"$RUN_DIR/after.out" 2>&1 || rc4=$?
OUT=$(cat "$RUN_DIR/after.out")
verdict "a daemon that journals a block and exits, then a launch at once: refused, its successor never started" \
    "$(is '[ $rc = 0 ] && [ $rc2 = 2 ] && [ $rc3 = 1 ] && [ $rc4 = 2 ] && ! started && [ -e "$RUN_DIR/stop.txt" ] && [[ $OUT == *"this run stopped"* ]]')" \
    "launch $rc, at once $rc2, end $rc3, after $rc4, successor $(started && echo started || echo 'not started')"
STANDIN=$first

# The refusal at once above may name either reason, as the watcher's
# last scan is or is not made yet; this one is held to the lifetime's.
fresh held
printf '%s\n' header >"$STANDIN/script"
rc=0; launch_daemon 3 daemon.out >"$RUN_DIR/held.out" 2>&1 || rc=$?
first=$STANDIN
STANDIN="$RUN_DIR/successor"; mkdir -p "$STANDIN"; printf '%s\n' header >"$STANDIN/script"
rc2=0; launch_daemon 3 daemon2.out >>"$RUN_DIR/held.out" 2>&1 || rc2=$?
started_second=no; started && started_second=yes
STANDIN=$first
rc3=0; stop_daemon >>"$RUN_DIR/held.out" 2>&1 || rc3=$?
OUT=$(cat "$RUN_DIR/held.out")
verdict "a launch while a lifetime is still open: refused, its daemon never started" \
    "$(is '[ $rc = 0 ] && [ $rc2 = 2 ] && [ $started_second = no ] && [ $rc3 = 0 ] && [[ $OUT == *"has not ended"* ]]')" \
    "launch $rc, the second $rc2 (started: $started_second), stop $rc3"

# A Ctrl-C at the terminal reaches the daemon itself: it begins its one
# exit, and a stop line it journals while it drains gets no signal more.
fresh interrupted
printf '%s\n' header >"$STANDIN/script"
printf '%s\n' 'sleep 0.3' 'line {"pid":0,"method":"GET","route":"draining","status":429,"block":false}' >"$STANDIN/drain"
rc=0; launch_daemon 3 daemon.out >"$RUN_DIR/int.out" 2>&1 || rc=$?
kill -INT "$DAEMON_PID"
rc2=0; end_lifetime >>"$RUN_DIR/int.out" 2>&1 || rc2=$?
OUT=$(cat "$RUN_DIR/int.out")
verdict "a 429 journaled in a Ctrl-C's drain: the run stops, and the daemon gets no signal but the terminal's" \
    "$(is '[ $rc = 0 ] && [ $rc2 = 1 ] && [ "$(cat "$STANDIN/signals")" = SIGINT ] && grep -q draining "$RUN_DIR/stop.txt"')" \
    "launch $rc, end $rc2, signals: $(tr '\n' ' ' <"$STANDIN/signals" 2>/dev/null)"

fresh torn-exit
printf '%s\n' header 'sleep 0.5' 'torn {"pid":0,"method":"GET","sta' exit >"$STANDIN/script"
rc=0; OUT=$( (launch_daemon 3 daemon.out && end_lifetime) 2>&1) || rc=$?
verdict "a torn line its daemon leaves at its exit: the run stops" \
    "$(is '[ $rc = 1 ] && [[ $OUT == *"never finished"* ]] && [ "$(signals)" = 0 ]')" "rc $rc, $(signals) signal(s)"

fresh past-u64
rc=0; OUT=$(run_watched 18446744073709551616 daemon.out true 2>&1) || rc=$?
verdict "a ceiling past 64 bits: refused, its daemon never started" "$(is '[ $rc = 2 ] && ! started')" "rc $rc"

# ---- the queue a run's first daemon would resume -------------------------------

queue_case() { # <name> <jobs.json, or none> <0|2> <needle>
    fresh "queue-$3-$RANDOM"
    if [ "$2" != none ]; then printf '%s\n' "$2" >"$STANDIN/jobs.json"; fi
    local rc=0 want=$3 needle=$4
    OUT=$( (refuse_queue) 2>&1) || rc=$?
    verdict "$1" "$(is '[ $rc = $want ] && [[ $OUT == *"$needle"* ]]')" "rc $rc"
}
queue_case "no queue on disk: the run goes on" '{"persisted":null}' 0 ""
queue_case "an empty queue on disk: the run goes on" '{"persisted":{"total":0}}' 0 ""
queue_case "work left on disk: refused" '{"persisted":{"total":2}}' 2 "2 job(s) an earlier daemon left on disk"
queue_case "a queue that cannot be read: refused" none 2 "could not be read"

# ---- C218: first contact's entry checks ------------------------------------------

# A leftover log directory refuses the run too, after these checks: one
# missing, the driver is still refused before its preflight, with other
# words, and the case fails.
contact_case() { # <name> <needle> <args...>
    local name=$1 needle=$2 rc=0
    shift 2
    OUT=$(cd "$work" && ACQ_LOG_DIR=/nonexistent "$here/tools/first-contact.sh" "$@" </dev/null 2>&1) || rc=$?
    verdict "$name" "$(is '[ $rc = 2 ] && [[ $OUT == *"$needle"* ]] && [[ $OUT != *bundle:* ]]')" "rc $rc"
}
contact_case "first contact piped, live: refused before the preflight" "stdin is not a terminal" 3 leagues
contact_case "first contact with a ceiling of ten: refused before the preflight" "from 1 to 999999" --mock ten leagues
contact_case "first contact with \`web\`, which runs until Ctrl-C: refused before the preflight" "runs until Ctrl-C" --mock 3 --account someone web

if [ $fails -eq 0 ]; then echo "breakers green"; else echo "breakers RED ($fails)"; exit 1; fi
