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
# passes and each it stops on (`first_stop`); the ceiling's bounds; the
# launcher and the end of a lifetime against a stand-in `acqd` (it
# writes its header and the lines a case gives it, and records each
# signal it gets) and a stand-in `acq` (it answers `daemon status --json`
# with that pid, records each `daemon stop` and carries it to the
# stand-in, and reads a case's queue); the queue a run's first
# daemon would resume; and what other work left in the shell
# (`refuse_leftovers`). CI runs this (breakers.yml); a few seconds.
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
# expect_rule <name> <pass|stop> <needle in the output> <journal> [offset]
expect_rule() {
    local name=$1 want=$2 needle=$3 journal=$4 out rc=0
    out=$(first_stop "$journal" "${5:-0}") || rc=$?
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
expect_rule "two stopping lines: the first named" stop '"route":"first"' "$work/two.jsonl"
expect_rule "two stopping lines: the first's reason" stop "reason: a 429" "$work/two.jsonl"
{ header; send 200 ',"ok":true'; printf '{"pid":7,"method":"GET","status":4'; } >"$work/torn.jsonl"
expect_rule "a last line its daemon never finished" stop "reason: a line its daemon never finished" "$work/torn.jsonl"
{ header; send 429 ',"block":false'; } >"$work/before.jsonl"
before=$(wc -c <"$work/before.jsonl" | tr -d ' ')
{ header 8; send 200 ',"ok":true'; } >>"$work/before.jsonl"
expect_rule "a stop line before the offset" pass "" "$work/before.jsonl" "$before"
expect_rule "the same line read from byte 0" stop "reason: a 429" "$work/before.jsonl"
expect_rule "a missing journal" stop "reason: the journal cannot be read" "$work/missing.jsonl"

# ---- C218: the launcher and the end of a lifetime -------------------------------

mkdir -p "$work/bin"
# The stand-in daemon: its own pid and ceiling into $STANDIN/, then each
# line of $STANDIN/script (`header [pid]`, `line <json>`, `torn <text>`,
# `sleep <s>`, `exit`), then it waits, ten seconds at most, for its exit
# to begin: a signal, or a stop request ($STANDIN/stop-request, which
# the stand-in `acq daemon stop` makes). Then it runs each line of
# $STANDIN/drain. Every signal is a line of $STANDIN/signals.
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
    with open(f"{d}/signals", "a") as f:
        f.write(signal.Signals(sig).name + "\n")
for sig in (signal.SIGTERM, signal.SIGINT):
    signal.signal(sig, record)
def begun():
    return bool(got) or os.path.exists(f"{d}/stop-request")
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
    if begun():
        break
    step(cmd)
waited = 0
while not begun() and waited < 500:
    time.sleep(0.02)
    waited += 1
if begun() and os.path.exists(f"{d}/drain"):
    for cmd in open(f"{d}/drain").read().splitlines():
        step(cmd)
PY
# The stand-in acq: `daemon status --json` names the stand-in daemon's pid
# while it runs, as the real one names the daemon on the world's socket;
# `daemon stop` records the request, asks the stand-in to begin its exit,
# and waits for it to be gone, as the real one does, unless
# $STANDIN/deaf makes it reach no daemon; `jobs --json` is
# $STANDIN/jobs.json, and fails where there is none.
cat >"$ACQ" <<'SH'
#!/bin/bash
gone() { case "$(ps -p "${1:-0}" -o stat= 2>/dev/null)" in '' | *Z*) return 0 ;; esac; return 1; }
pid=$(cat "$STANDIN/pid" 2>/dev/null)
case "$*" in
"daemon status --json")
    if gone "$pid"; then echo '{}'; else printf '{"pid":%s,"socket":"s"}\n' "$pid"; fi ;;
"daemon stop")
    echo stop >>"$STANDIN/requests"
    if [ -e "$STANDIN/deaf" ]; then echo '{"stopped":false,"running":false}'; exit 0; fi
    : >"$STANDIN/stop-request"
    for _ in $(seq 1 400); do gone "$pid" && exit 0; sleep 0.05; done
    exit 1 ;;
"jobs --json") cat "$STANDIN/jobs.json" ;;
jobs) echo "the stand-in's queue" ;;
*) echo "the stand-in acq answers daemon status and stop, and jobs, alone" >&2; exit 2 ;;
esac
SH
chmod +x "$ACQD" "$ACQ"

# A fresh run for each case: its own bundle, journal and stand-in.
fresh() { # <name>
    RUN_DIR="$work/run-$1"; JOURNAL="$RUN_DIR/sends.jsonl"; STANDIN="$RUN_DIR/standin"
    export STANDIN
    mkdir -p "$STANDIN"; : >"$STANDIN/script"
    DAEMON_PID=; DAEMONS=0
}
count() { if [ -f "$STANDIN/$1" ]; then grep -c . "$STANDIN/$1"; else echo 0; fi; }
signals() { count signals; }
requests() { count requests; }
started() { [ -f "$STANDIN/pid" ]; }
verdict() { # <name> <ok?> <what was seen>
    if [ "$2" = yes ]; then echo "ok   $1"; else echo "FAIL $1: $3"; echo "$OUT" | sed 's/^/     /'; fails=$((fails+1)); fi
}
is() { if eval "$1"; then echo yes; else echo no; fi; }
# A lifetime in this shell, never `$(...)`: the pid is this shell's to
# end. Its output goes to $RUN_DIR/case.out, and OUT holds it.
lifetime() { # <commands...>: each a function, run in turn while they pass
    local cmd
    : >"$RUN_DIR/case.out"
    for cmd in "$@"; do $cmd >>"$RUN_DIR/case.out" 2>&1 || { OUT=$(cat "$RUN_DIR/case.out"); return 1; }; done
    OUT=$(cat "$RUN_DIR/case.out")
}
launch() { launch_daemon 3 daemon.out; }
successor() { STANDIN="$RUN_DIR/successor"; mkdir -p "$STANDIN"; printf '%s\n' header >"$STANDIN/script"; launch_daemon 3 daemon2.out; }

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
fresh ten
rc=0; OUT=$( (launch_daemon ten daemon.out) 2>&1) || rc=$?
verdict "a launch under a ceiling of ten: refused, its daemon never started" \
    "$(is '[ $rc = 2 ] && ! started && [[ $OUT == *"from 1 to 999999"* ]]')" "rc $rc"

# ---- C218: a lifetime ------------------------------------------------------------

fresh whole
printf '%s\n' header 'line {"pid":0,"method":"GET","status":200,"ok":true}' >"$STANDIN/script"
rc=0; lifetime launch stop_daemon || rc=$?
verdict "a lifetime that journals no stop: launched under its ceiling, asked to stop once, no signal, passed" \
    "$(is '[ $rc = 0 ] && [ "$(requests)" = 1 ] && [ "$(signals)" = 0 ] && [ ! -e "$RUN_DIR/stop.txt" ] && [ "$(cat "$STANDIN/ceiling")" = 3 ]')" \
    "rc $rc, $(requests) request(s), $(signals) signal(s), ceiling $(cat "$STANDIN/ceiling" 2>/dev/null)"

fresh other-pid
printf '%s\n' 'header 1' >"$STANDIN/script"
rc=0; lifetime launch || rc=$?
verdict "a header naming another pid: the launch fails, its daemon asked to stop once" \
    "$(is '[ $rc = 1 ] && [ "$(requests)" = 1 ] && [ "$(signals)" = 0 ] && [[ $OUT == *"names pid 1, not"* ]] && [ -z "$DAEMON_PID" ]')" \
    "rc $rc, $(requests) request(s), $(signals) signal(s)"

fresh no-journal
JOURNAL="$RUN_DIR/no-such-directory/sends.jsonl"
printf '%s\n' header >"$STANDIN/script"
rc=0; lifetime launch || rc=$?
verdict "a journal its daemon cannot write: the launch fails and the run stops" \
    "$(is '[ $rc = 1 ] && [[ $OUT == *"exited before it was up"* ]] && [[ $OUT == *"the journal cannot be read"* ]]')" "rc $rc"

fresh a-429
printf '%s\n' header 'line {"pid":0,"method":"GET","route":"first","status":429,"block":false}' >"$STANDIN/script"
rc=0; lifetime launch stop_daemon || rc=$?
verdict "a 429 in a lifetime: its end fails saying the line and why, in stop.txt too, and the run counts its daemon" \
    "$(is '[ $rc = 1 ] && [[ $OUT == *"\"route\":\"first\""* ]] && [[ $OUT == *"reason: a 429"* ]] && grep -q "\"route\":\"first\"" "$RUN_DIR/stop.txt" && [ "$(signals)" = 0 ] && [ -z "$DAEMON_PID" ] && [ "$DAEMONS" = 1 ]')" \
    "rc $rc, $(signals) signal(s)"
rc=0; lifetime successor || rc=$?
verdict "after a stop: refused, its successor never started" \
    "$(is '[ $rc = 1 ] && ! started && [[ $OUT == *"this run stopped"* ]]')" "rc $rc"

fresh drained
printf '%s\n' header >"$STANDIN/script"
printf '%s\n' 'line {"pid":0,"method":"GET","route":"draining","status":429,"block":false}' >"$STANDIN/drain"
rc=0; lifetime launch stop_daemon || rc=$?
verdict "a 429 journaled in the drain the stop began: the run stops" \
    "$(is '[ $rc = 1 ] && grep -q draining "$RUN_DIR/stop.txt" && [ "$(signals)" = 0 ]')" "rc $rc, $(signals) signal(s)"

fresh killed
printf '%s\n' header >"$STANDIN/script"
rc=0; lifetime launch || rc=$?
printf '%s\n' '{"pid":0,"method":"GET","status":429,"block":false}' >>"$JOURNAL"
kill -9 "$DAEMON_PID"
rc2=0; lifetime end_lifetime || rc2=$?
verdict "a daemon killed, a 429 its last line: the end of its lifetime stops the run" \
    "$(is '[ $rc = 0 ] && [ $rc2 = 1 ] && [ -e "$RUN_DIR/stop.txt" ]')" "launch $rc, end $rc2"

fresh held
printf '%s\n' header >"$STANDIN/script"
rc=0; lifetime launch || rc=$?
first=$STANDIN
rc2=0; lifetime successor || rc2=$?
refusal=$OUT
started_second=no; started && started_second=yes
STANDIN=$first
rc3=0; lifetime stop_daemon || rc3=$?
verdict "a launch while a daemon still runs: refused, its daemon never started" \
    "$(is '[ $rc = 0 ] && [ $rc2 = 1 ] && [[ $refusal == *"has not ended"* ]] && [ $started_second = no ] && [ $rc3 = 0 ]')" \
    "launch $rc, the second $rc2 (started: $started_second), stop $rc3"

# A daemon the request cannot reach, though it runs: one SIGTERM.
fresh deaf
: >"$STANDIN/deaf"
printf '%s\n' header >"$STANDIN/script"
rc=0; lifetime launch stop_daemon || rc=$?
verdict "a daemon the request cannot reach: one SIGTERM, and its lifetime ends" \
    "$(is '[ $rc = 0 ] && [ "$(requests)" = 1 ] && [ "$(cat "$STANDIN/signals" 2>/dev/null)" = SIGTERM ]')" \
    "rc $rc, $(requests) request(s), signals: $(tr '\n' ' ' <"$STANDIN/signals" 2>/dev/null)"

fresh torn-exit
printf '%s\n' header 'torn {"pid":0,"method":"GET","sta' exit >"$STANDIN/script"
rc=0; lifetime launch end_lifetime || rc=$?
verdict "a torn line its daemon leaves at its exit: the run stops" \
    "$(is '[ $rc = 1 ] && [[ $OUT == *"never finished"* ]] && [ "$(signals)" = 0 ]')" "rc $rc, $(signals) signal(s)"

# ---- the queue a run's first daemon would resume -------------------------------

queue_case() { # <name> <jobs.json, or none> <0|2> <needle>
    fresh "queue-$3-$RANDOM"
    if [ "$2" != none ]; then printf '%s\n' "$2" >"$STANDIN/jobs.json"; fi
    local rc=0 want=$3 needle=$4
    OUT=$( (refuse_queue) 2>&1) || rc=$?
    verdict "$1" "$(is '[ $rc = $want ] && [[ $OUT == *"$needle"* ]]')" "rc $rc"
}
queue_case "no queue on disk: the run goes on" '{"running":false,"persisted":null}' 0 ""
queue_case "an empty queue on disk: the run goes on" '{"running":false,"persisted":{"total":0}}' 0 ""
queue_case "work left on disk: refused" '{"running":false,"persisted":{"total":2}}' 2 "2 job(s) an earlier daemon left on disk"
queue_case "a queue that cannot be read: refused" none 2 "could not be read"
queue_case "a daemon's live answer, which names no queue on disk: refused" '{"running":true,"total":0,"rows":[]}' 2 "could not be read"

# ---- what other work left in the shell -----------------------------------------

leftover_case() { # <name> <0|2> <needle> <NAME=value>...
    local name=$1 want=$2 needle=$3 rc=0
    shift 3
    OUT=$(env "$@" bash -c 'here=$1; . "$2/tools/preflight.sh"; refuse_leftovers; echo "went on with ${ACQ_MAX_SENDS:-no ceiling}"' bash "${SAID_BY:-$here}" "$here" 2>&1) || rc=$?
    verdict "$name" "$(is '[ $rc = $want ] && [[ $OUT == *"$needle"* ]]')" "rc $rc"
}
left=$(python3 -I "$here/tools/mock_world.py" leftovers) || exit 1
for v in $left; do unset "$v"; done
leftover_case "a shell with nothing left over: the run goes on" 0 "went on" ZZ=1
leftover_case "a mock world's store left set: refused" 2 "refusing: ACQ_STORE_DIR is set" ACQ_STORE_DIR=/x
leftover_case "a knob no list here names left set: refused" 2 "refusing: ACQ_ZZ_NOT_YET is set" ACQ_ZZ_NOT_YET=1
leftover_case "the keyring turned off by a knob set to nothing: refused" 2 "refusing: ACQ_NO_KEYRING is set" ACQ_NO_KEYRING=
leftover_case "a knob set to nothing, which turns some on: refused" 2 "refusing: ACQ_JOURNAL is set" ACQ_JOURNAL=
leftover_case "the signing identity: the run goes on" 0 "went on" ACQ_CODESIGN_IDENTITY=x
leftover_case "an earlier run's ceiling: dropped" 0 "went on with no ceiling" ACQ_MAX_SENDS=9
SAID_BY=$work leftover_case "nothing that can say what is left over: refused" 2 "could not say" ZZ=1

if [ $fails -eq 0 ]; then echo "breakers green"; else echo "breakers RED ($fails)"; exit 1; fi
