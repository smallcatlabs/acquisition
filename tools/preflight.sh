#!/bin/bash
# preflight.sh — the live drivers' shared preflight (the live-run skill,
# "Before", step 3). Sourced, not run:
#
#   . "$here/tools/preflight.sh"
#   preflight            # after MODE and RUN_DIR are chosen, before any
#                        # acq binary runs
#
# Needs `here` (the workspace root), `ACQ` (the binary path), `ACQD` (the
# daemon beside it, which the driver starts and owns), `MODE`
# (live|mock) and `RUN_DIR` (exists); leaves `head`, `tip`, `ver` set
# and `$RUN_DIR/provenance.json` written. A driver starts, watches and
# stops its daemons through `launch_daemon`, `stop_daemon`,
# `end_lifetime` and `run_watched` below (C218, the driver's stop), which
# also need `JOURNAL`. The socket is derived from the
# world (C83) and never named here. Neither binary carries a
# commit (C84: the identity is the shared-contract revision both are
# compiled against and, for `acqd`, the hash of its file), so a stale
# binary is prevented rather than detected, and the pairing of what ran
# with what was checked out is recorded where the evidence is — both
# executables take part in a run (acq compiles and submits the plan,
# acqd sends), so provenance hashes both, separately named, and after the
# run `provenance_matches_journal` holds the journal's `daemon` to the
# acqd hash specifically (the owner's ruling; C84 names the artifact).

preflight() {
    # 1. No binary this run starts may spawn or replace a daemon: the only
    #    daemons here are the ones the driver starts, with the rails it
    #    says, and with no daemon up nothing can appear (C10, C3).
    export ACQ_NO_SPAWN=1

    # 2. The ledger cites a tip; the tip must identify the rung that ran —
    #    the driver, the verifier, the control documents, the crates and
    #    the lock — not only the binary. Live refuses working-tree changes
    #    there; mock notes them and continues (a rehearsal of a change is
    #    the point).
    head=$(git -C "$here" rev-parse HEAD)
    tip=${head:0:12}
    dirty=$(git -C "$here" status --porcelain -- tools .claude/skills/live-run RUN-LEDGER.md AGENTS.md decisions crates Cargo.toml Cargo.lock)
    if [ -n "$dirty" ]; then
        echo "working tree differs from $tip in the rung's own files:" >&2
        echo "$dirty" >&2
        if [ "$MODE" = live ]; then
            echo "refusing: commit first — the ledger's tip must name what ran" >&2
            exit 2
        fi
        echo "(mock mode: continuing anyway)"
    fi

    # 3. Refuse any daemon on this world's socket, this revision's or
    #    another's (`daemon status` reports both without touching either),
    #    before the build: never rebuild under a live daemon.
    if [ -x "$ACQ" ]; then preflight_refuse_daemon "before the build"; fi

    # 4. Build, locked: the build must not rewrite the lock the check in
    #    step 2 just read. Cheap when fresh.
    (cd "$here" && cargo build --workspace --locked --quiet) || { echo "refusing: cargo build failed" >&2; exit 2; }
    ver=$("$ACQ" --version)
    [ -x "$ACQD" ] || { echo "refusing: no daemon at $ACQD beside $ACQ (C82) — cargo build --workspace" >&2; exit 2; }
    #    Then the daemon's code identity, so a rebuilt acqd is not a stranger
    #    to the keychain (tools/sign-acqd.sh: a no-op without
    #    ACQ_CODESIGN_IDENTITY); before step 6 hashes the file.
    "$here/tools/sign-acqd.sh" "$ACQD"

    # 5. Again, with the binary that will run.
    preflight_refuse_daemon "after the build"

    # 6. What ran, beside what was checked out: the run record maps the
    #    journal's contract revision and daemon hash to HEAD. `acq version
    #    --json` names the sibling acqd it found (path, length, mtime);
    #    the hash of that file is taken here, and the journal header's
    #    `daemon` must equal it (checked after the run). Written before
    #    any wire phase; a bundle that checksums its evidence includes
    #    this file.
    "$ACQ" version --json | jq \
        --arg head "$head" \
        --arg tree "$([ -z "$dirty" ] && echo clean || echo dirty)" \
        --arg dirty "$dirty" \
        --arg mode "$MODE" \
        --arg exe "$ACQ" \
        --arg exe_sha256 "$(shasum -a 256 "$ACQ" | cut -d' ' -f1)" \
        --arg acqd "$ACQD" \
        --arg acqd_sha256 "$(shasum -a 256 "$ACQD" | cut -d' ' -f1)" \
        --arg rustc "$(rustc -Vv)" \
        --arg cargo "$(cargo -V)" \
        --arg at "$(date -u +%FT%TZ)" \
        '. + {head: $head, tree: $tree, dirty_files: ($dirty | split("\n") | map(select(. != ""))),
              mode: $mode, exe: $exe, exe_sha256: $exe_sha256, acqd: $acqd, acqd_sha256: $acqd_sha256,
              rustc: $rustc, cargo: $cargo, recorded_at: $at}' \
        >"$RUN_DIR/provenance.json"
}

# provenance_matches_journal <journal file>: which daemon sent, held to
# provenance.json (C84). A lifetime is an `open` header and the sends
# after it up to the next header — the journal readers' model — so the
# journal must hold at least one header, every send must carry the pid
# of the latest header before it (a send under no header, or under
# another daemon's header, is a daemon that never said who it was — a
# check that read the headers alone would pass a journal with none), and
# every header must carry the contract revision and the
# acqd hash recorded before the run (a header naming another daemon is
# a daemon the run did not start, made visible). A pid the OS reuses for
# a successor is a second lifetime, not a fault. Exits 2 on any
# problem, naming each; `tools/preflight-breakers.sh` stages every
# refusal.
provenance_matches_journal() {
    local journal=$1 want_contract want_daemon bad
    want_contract=$(jq -r '.contract' "$RUN_DIR/provenance.json")
    want_daemon=$(jq -r '.acqd_sha256' "$RUN_DIR/provenance.json")
    [ -n "$want_contract" ] && [ "$want_contract" != null ] && [ -n "$want_daemon" ] && [ "$want_daemon" != null ] \
        || { echo "*** provenance.json names no contract or acqd hash" >&2; exit 2; }
    bad=$(jq -rn --arg c "$want_contract" --arg d "$want_daemon" '
        reduce inputs as $l ({ headers: 0, current: null, problems: [] };
          if $l.event == "open" then
              .headers += 1 | .current = $l.pid
              | if $l.contract != $c or $l.daemon != $d
                then .problems += ["pid \($l.pid): header names contract \($l.contract) daemon \($l.daemon)"] else . end
            elif $l.method != null then
              if .current == null
              then .problems += ["pid \($l.pid): \($l.method) \($l.route) with no open header before it"]
              elif .current != $l.pid
              then .problems += ["pid \($l.pid): \($l.method) \($l.route) under pid \(.current)\u0027s header, not its own"]
              else . end
            else . end)
        | if .headers == 0 then .problems += ["no open header in the journal at all"] else . end
        | .problems[]' "$journal") || { echo "*** could not read $journal" >&2; exit 2; }
    if [ -n "$bad" ]; then
        echo "*** the journal does not name the daemon provenance.json recorded" >&2
        echo "*** (contract $want_contract, acqd sha256 $want_daemon):" >&2
        echo "$bad" >&2
        exit 2
    fi
    echo "provenance: every lifetime in the journal is contract $want_contract, acqd sha256 ${want_daemon:0:12}…, and every send has its header (provenance.json)"
}

preflight_refuse_daemon() { # <when>
    local pid socket
    pid=$("$ACQ" daemon status --json 2>/dev/null | jq -r '.pid // empty')
    if [ -n "$pid" ]; then
        socket=$("$ACQ" daemon status --json 2>/dev/null | jq -r '.socket // "its socket"')
        echo "refusing: a daemon (pid $pid) is running on $socket $1 — acq daemon stop first" >&2
        exit 2
    fi
}

# ---- the drivers' entry ------------------------------------------------------

# refuse_leftovers: isolation knobs left over from other work would
# silently redirect a run, so a set one refuses it; the knobs the driver
# sets per daemon are dropped. Before the preflight.
refuse_leftovers() {
    local v
    for v in ACQ_STORE_DIR ACQ_LOG_DIR ACQ_NO_KEYRING ACQ_NO_SPAWN ACQ_JOURNAL; do
        if [ -n "${!v:-}" ]; then
            echo "refusing: $v is set in this shell (leftover from other work); unset it first" >&2
            exit 2
        fi
    done
    unset ACQ_GGG ACQ_PROVIDER ACQ_MAX_SENDS ACQ_IDLE_SHUTDOWN   # ACQ_GGG is refused by every binary (C88)
}

# ceiling_ok <n>: a send ceiling is a whole number from 1 to 999999. The
# daemon reads any value that is no 64-bit number as no ceiling at all
# (`rails.rs`), so the launcher and the drivers' arguments refuse every
# other value first, a number past what a run could ask among them.
ceiling_ok() {
    case "${1:-}" in
    '' | 0* | *[!0-9]* | ???????*)
        echo "refusing: a send ceiling is a whole number from 1 to 999999, and '${1:-}' is not" >&2
        return 1 ;;
    esac
}

# refuse_queue: a queue an earlier daemon left on disk resumes in the
# first daemon a run starts, under nothing the run asked, and spends its
# ceiling; a queue that cannot be read may hold such work. `acq jobs`
# reads it with no daemon (C45). Before the first launch.
refuse_queue() {
    local open
    # Read with no daemon up: a live answer (`running`) carries no
    # `persisted`, and says nothing of the queue on disk.
    if ! open=$("$ACQ" jobs --json 2>/dev/null | jq -e 'if .running == false and has("persisted") then (.persisted.total // 0) else error("no offline answer") end' 2>/dev/null); then
        echo "refusing: the queue on disk could not be read with no daemon up, so it may hold work this run's first daemon would resume; \`acq jobs --all\` and \`acq daemon status\` say why" >&2
        exit 2
    fi
    if [ "$open" != 0 ]; then
        echo "refusing: $open job(s) an earlier daemon left on disk would resume in this run's first daemon:" >&2
        "$ACQ" jobs >&2 || true
        echo "the run ends here, and the queue is the owner's (the live-run skill, \"If a run stops\")" >&2
        exit 2
    fi
}

# ---- C218: the driver's stop -------------------------------------------------
#
# A run ends at the first 429 or block its daemons journal, and starts no
# daemon after it. One watcher per lifetime reads the journal from the
# lifetime's offset, and is the only thing that ends its daemon: it asks
# once, on a line that stops the run or on the driver's request, through
# `acq daemon stop`, the daemon's one exit (C133), which drains. A stop
# request joins an exit already begun, a Ctrl-C at the terminal
# included, and a signal that finds the exit begun by one is only
# logged: a second signal would cut the drain, so nothing in a driver
# ever sends one to a daemon it could ask. The stop acts when the line is
# read, so a send already started is not recalled.
# `tools/preflight-breakers.sh` stages each form of the rule and each
# refusal of the launcher.

# first_stop <journal> <offset> [final]: the one reader of the rule.
# Prints the first finished line after byte <offset> that stops the run,
# then its reason, and exits 1; exits 0 when none does. A line passes
# only as the lifetime's `open` header, or as a send (`method` a string)
# whose `status` key is present and is null (no answer landed), a 2xx,
# or a non-2xx other than 429 whose `"block"` is false. Every other line
# stops: a 429, a block, a non-2xx whose block is absent or not the
# boolean false, a send with no `status`, a line that is not JSON. A
# torn last line is still being written while the daemon lives; with
# `final` (its daemon is gone, so nothing more will be written) a
# fragment, or a journal that cannot be read, stops.
first_stop() {
    python3 -I - "$@" <<'PY'
import json, sys

path, offset = sys.argv[1], int(sys.argv[2])
final = len(sys.argv) > 3

def stop(line, reason):
    print(line)
    print("reason: " + reason)
    sys.exit(1)

try:
    with open(path, "rb") as journal:
        journal.seek(offset)
        data = journal.read()
except OSError as error:
    if final:
        stop(path, f"the journal cannot be read ({error.strerror}), and its daemon is gone")
    sys.exit(0)

*finished, torn = data.split(b"\n")

def judge(line):
    try:
        l = json.loads(line)
    except ValueError:
        return "a line that is not JSON"
    if not isinstance(l, dict):
        return "a line that is not a JSON object"
    if l.get("event") == "open" and "method" not in l:
        return None
    if not isinstance(l.get("method"), str):
        return "a line that is neither the lifetime's header nor a send"
    if "status" not in l:
        return "a send with no status: the watch cannot judge it"
    status = l["status"]
    if status is None:
        return None
    if isinstance(status, bool) or not isinstance(status, int):
        return "a send whose status is not a number: the watch cannot judge it"
    if 200 <= status < 300:
        return None
    block = l.get("block")
    if block is True:
        return f"a block: Cloudflare answered the {status} in GGG's place"
    if status == 429:
        return "a 429: GGG limited the send"
    if block is not False:
        return f"a {status} whose block is not the boolean false: the watch cannot judge it"
    return None

for raw in finished:
    reason = judge(raw)
    if reason:
        stop(raw.decode("utf-8", "replace"), reason)
if torn and final:
    stop(torn.decode("utf-8", "replace"), "a line its daemon never finished, and its daemon is gone")
PY
}

# The run's stop, the line and its reason, is `$RUN_DIR/stop.txt`; the
# driver's request to stop a lifetime is `$RUN_DIR/.stop-requested`.
DAEMON_PID=
WATCH_PID=

journal_size() { if [ -f "$JOURNAL" ]; then wc -c <"$JOURNAL" | tr -d ' '; else echo 0; fi; }

# alive <pid>: the process runs. A daemon that exited before the driver
# reaped it is a zombie, which `kill -0` still finds.
alive() {
    local state
    state=$(ps -p "$1" -o stat= 2>/dev/null) || return 1
    case "$state" in '' | *Z*) return 1 ;; esac
}

# ask_stop <pid>: the watcher's one request, `acq daemon stop` in the
# background (it waits for the exit), so the journal is read meanwhile.
# A daemon that is not the one on the world's socket cannot be asked,
# and gets SIGTERM; so does one the request could not see gone.
ask_stop() {
    if [ "$("$ACQ" daemon status --json 2>/dev/null | jq -r '.pid // empty' 2>/dev/null)" = "$1" ]; then
        "$ACQ" daemon stop >/dev/null 2>&1 &
        stopper=$!
    else
        kill -TERM "$1" 2>/dev/null || true
    fi
}

# watch_daemon <pid> <offset>: the lifetime's watcher, run in the
# background by `launch_daemon`. Until the run stops, it reads the
# journal whenever it grew, and once more after the pid is gone: that
# scan sees every line the daemon wrote. Its status is 1 when the run
# stopped, else 0.
watch_daemon() {
    # Its own subshell: no failure of a command here ends the watch.
    set +e
    local pid=$1 offset=$2 asked=0 stopped=0 stopper= gone size seen=-1 found rc
    while :; do
        gone=0
        alive "$pid" || gone=1
        size=$(journal_size)
        if [ "$stopped" = 0 ] && { [ "$gone" = 1 ] || [ "$size" != "$seen" ]; }; then
            seen=$size
            rc=0
            if [ "$gone" = 1 ]; then
                found=$(first_stop "$JOURNAL" "$offset" final) || rc=$?
            else
                found=$(first_stop "$JOURNAL" "$offset") || rc=$?
            fi
            if [ "$rc" != 0 ]; then
                if [ "$rc" != 1 ] || [ -z "$found" ]; then
                    found="$JOURNAL"$'\n'"reason: the watch could not read the journal (status $rc)"
                fi
                printf '%s\n' "$found" >"$RUN_DIR/stop.txt"
                {
                    echo ""
                    echo "*** the run stops at a line daemon $pid journaled:"
                    printf '%s\n' "$found" | sed 's/^/***   /'
                } >&2
                stopped=1
            fi
        fi
        if [ "$gone" = 1 ]; then
            if [ -n "$stopper" ]; then wait "$stopper"; fi
            return "$stopped"
        fi
        if [ "$asked" = 0 ] && { [ "$stopped" = 1 ] || [ -e "$RUN_DIR/.stop-requested" ]; }; then
            ask_stop "$pid"
            asked=1
        fi
        if [ -n "$stopper" ] && ! alive "$stopper"; then
            wait "$stopper" || { alive "$pid" && kill -TERM "$pid" 2>/dev/null; }
            stopper=
        fi
        sleep 0.2
    done
}

# launch_daemon <max_sends> <outfile>: starts a daemon under that send
# ceiling, writing its journal to $JOURNAL and its output to
# $RUN_DIR/<outfile>, with its watcher, and sets DAEMON_PID. Never called
# in `$(...)`: the pids are the driver's. It refuses a ceiling that is no
# positive number, a run that stopped, and a start before the last
# lifetime ended. It returns once the first `open` header after the
# journal's offset names the pid it started and `daemon status` reports
# that pid; otherwise its watcher stops the daemon and it fails.
launch_daemon() {
    local max=$1 out=$2 offset header i
    ceiling_ok "$max" || return 2
    if [ -e "$RUN_DIR/stop.txt" ]; then
        echo "refusing to start a daemon: this run stopped ($RUN_DIR/stop.txt)" >&2
        return 2
    fi
    if [ -n "$WATCH_PID" ]; then
        echo "refusing to start a daemon: daemon $DAEMON_PID's lifetime has not ended" >&2
        return 2
    fi
    offset=$(journal_size)
    rm -f "$RUN_DIR/.stop-requested"
    # `env` execs the daemon, so `$!` is the daemon's own pid.
    env ACQ_MAX_SENDS="$max" ACQ_IDLE_SHUTDOWN=600 ACQ_JOURNAL="$JOURNAL" \
        "$ACQD" >"$RUN_DIR/$out" 2>&1 &
    DAEMON_PID=$!
    watch_daemon "$DAEMON_PID" "$offset" &
    WATCH_PID=$!
    for i in $(seq 1 100); do
        header=$(tail -c +$((offset + 1)) "$JOURNAL" 2>/dev/null | grep -m 1 '"event":"open"' | jq -r '.pid // empty' 2>/dev/null || true)
        if [ -n "$header" ] && [ "$header" != "$DAEMON_PID" ]; then
            echo "the journal's first header after this start names pid $header, not the daemon started ($DAEMON_PID)" >&2
            break
        fi
        if [ -n "$header" ] && [ "$("$ACQ" daemon status --json 2>/dev/null | jq -r '.pid // empty' 2>/dev/null || true)" = "$DAEMON_PID" ]; then
            return 0
        fi
        if ! alive "$DAEMON_PID"; then
            echo "the daemon (pid $DAEMON_PID) exited before it was up; see $RUN_DIR/$out" >&2
            break
        fi
        if [ "$i" = 100 ]; then
            echo "the daemon (pid $DAEMON_PID) did not come up: no header naming it in $JOURNAL, or no status from it; see $RUN_DIR/$out" >&2
        fi
        sleep 0.1
    done
    stop_daemon || true
    return 1
}

# end_lifetime: joins the lifetime's watcher, which returns once its
# daemon is gone and its last scan is made: this is how a lifetime ends.
# It fails on a stop, naming stop.txt.
end_lifetime() {
    local rc=0
    [ -n "$WATCH_PID" ] || return 0
    wait "$WATCH_PID" || rc=$?
    wait "$DAEMON_PID" 2>/dev/null || true
    WATCH_PID=
    rm -f "$RUN_DIR/.stop-requested"
    if [ "$rc" != 0 ] || [ -e "$RUN_DIR/stop.txt" ]; then
        echo "*** the run stopped, and no daemon starts after it: $RUN_DIR/stop.txt (the live-run skill, \"If a run stops\")" >&2
        return 1
    fi
}

# stop_daemon: asks the watcher to stop its daemon, then ends the
# lifetime.
stop_daemon() {
    [ -n "$WATCH_PID" ] || return 0
    : >"$RUN_DIR/.stop-requested"
    end_lifetime
}

# run_watched <max_sends> <outfile> <command...>: one lifetime around one
# command. The command runs to its end (a daemon gone ends its client),
# then the daemon is stopped; a stop fails it whatever the command said,
# and otherwise its status is the command's. The command's status is
# captured, so `set -e` never skips the stop.
run_watched() {
    local max=$1 out=$2 rc=0
    shift 2
    launch_daemon "$max" "$out" || return $?
    "$@" || rc=$?
    stop_daemon || return 1
    return "$rc"
}

# mock_login <user>: the scripted mock login (the mock-session skill), its
# answer in auth.json and auth.err. The caller owns the lifetime it runs
# under.
mock_login() {
    local auth_pid url= approve
    "$ACQ" auth --no-browser --json >"$RUN_DIR/auth.json" 2>"$RUN_DIR/auth.err" &
    auth_pid=$!
    for _ in $(seq 1 50); do
        url=$(jq -r '.authorize_url // empty' "$RUN_DIR/auth.json" 2>/dev/null | head -1 || true)
        [ -n "$url" ] && break
        sleep 0.1
    done
    if [ -z "$url" ]; then
        kill "$auth_pid" 2>/dev/null || true
        echo "the mock login printed no authorize_url (auth.json, auth.err)" >&2
        return 1
    fi
    # unquoted on purpose: bash 3.2 keeps a quoted replacement's backslash
    approve=${url/\/authorize?/\/approve?}
    if ! curl -sL "$approve&user=$1" >/dev/null; then
        kill "$auth_pid" 2>/dev/null || true
        echo "the mock login's approval was refused ($approve)" >&2
        return 1
    fi
    wait "$auth_pid" || { echo "the mock login did not complete (auth.json, auth.err)" >&2; return 1; }
}
