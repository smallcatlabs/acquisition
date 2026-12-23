#!/bin/bash
# tracer-rung.sh — the evidence run of the refresh loop: the stored sync
# policy applied cycle by cycle (plan → apply → replan) until the plan is
# empty, each cycle on a fresh daemon under an exact send ceiling, which
# also stops the daemon's sends at its first 429 or block (C218: no daemon
# starts after one), the journal verified after (tools/tracer-verify.py).
#
# This is a live run's driver (C189): for a change to the path a send
# takes, or a first start on a platform. Refreshing a store is `acq
# refresh` or the desktop window's Update, never this.
#
#   tools/tracer-rung.sh --account SEL [--realm R] [--league L] [--cycles K]               # live, a person at a terminal
#   tools/tracer-rung.sh --account SEL --at-most N [--realm R] [--league L] [--cycles K]   # live, a session (C228)
#   tools/tracer-rung.sh --mock [--at-most N] [--realm R] [--league L] [--cycles K]        # rehearsal, any shell
#
# A person at a terminal reads each cycle's plan and answers Enter. A
# session has no terminal, so it states the bound first: `--at-most N` is
# the most the run's cycles may send together, and a cycle whose ceiling
# would pass it stops the run before that cycle's daemon starts (C228).
# With no terminal a live run needs the bound; with one it is optional.
#
# It applies the stored sync policy as it stands and writes none: what a
# run covers is `acq policy set`'s to say, before the run, and a run
# leaves stored intent as it found it. Live, it logs nobody in (`acq
# auth`). Mock, it makes a scratch world under runs/mock/, logs a mock
# account in, stores a policy covering every tab and character of the
# league, and logs out.
#
# The terminal gets what a person at it needs: the plan as `acq` renders
# it, one question per cycle, the apply's own progress line, one line of
# result. Everything else is the bundle, runs/<date>-tracer/, which the
# ledger row is written from:
#   provenance.json            HEAD, the contract revision, both executables' hashes (C84)
#   plan-cN-offline.json       the plan compiled with no daemon: the ceiling's source
#   plan-cN.json               the same plan with the daemon's quote: the file applied
#                              (each the document `--plan --json` prints, the envelope its `plan`)
#   apply-cN.txt, apply-cN.err the apply's report, and its progress lines and any refusal
#   jobs-cN.json               every job of the lifetime, saved once as the apply returns
#   result-cN.json             the apply job's result, where a request was skipped: their names
#   daemon-cN-status.json      the daemon's own report after the cycle's sends, a halt in force or not
#   cycles.tsv                 per cycle: lifetime, requests, probes, ceiling, token POSTs,
#                              skipped, stash fetches planned, quote
#   sends.jsonl, daemon.log    the run's journal and log
#   stop.txt                   when the run stopped: the journal's line and why
#   summary.txt, verify.sh     the verifier's per-send verdict, and the command that reproduces it
#
# What a cycle holds, and stops the run when it does not:
# - The ceiling is exact: one HEAD probe per route the plan touches, one
#   GET per action, and one token POST only when the access token the
#   daemon restores would not outlast the cycle (C135). A token that
#   would lapse mid-cycle is waited out first, so the refresh is the
#   cycle's first send and never a guess.
# - The plan applied is the plan the ceiling was derived from, plus the
#   quote; compiling it and quoting it send nothing.
# - The apply exits 0 and its job is done, none of its requests failed
#   or cancelled, each done or skipped (C231, a moot job ends skipped),
#   each skipped one named. One sentence per cycle says the requests by
#   state and the sends, before either is judged.
# - Every send is accounted for (C234): the cycle's sends are its
#   ceiling less what its skipped fetches would have sent, as the
#   verifier's function judges them (`tracer-verify.py --cycle`, the
#   one a saved bundle's verify.sh asks again), and one send more or
#   fewer stops the run, judged once the cycle's daemon is gone so that
#   nothing it sends goes unjudged, and before any later daemon starts;
#   and the daemon's stop adds no send to the count the rails read, nor
#   leaves a job on disk for the next daemon to resume.
#   The daemon's count agrees with the journal; a cycle whose sends
#   reached its ceiling ends halted on it, and one that skipped ends
#   under it with no halt, its line naming what it skipped.
# - An empty plan's apply runs with no daemon and contacts nothing.
set -euo pipefail

here=$(cd "$(dirname "$0")/.." && pwd)
ACQ="$here/target/debug/acq"
ACQD="$here/target/debug/acqd"   # the daemon beside acq (C82); the driver starts it and owns the pid

usage="usage: tracer-rung.sh [--mock] [--account SEL] [--at-most N] [--realm R] [--league L] [--cycles K]"
MODE=live
ACCOUNT=
REALM=pc
LEAGUE=Standard
CYCLES=4
AT_MOST=
while [ $# -gt 0 ]; do
    case "$1" in
    --mock) MODE=mock; shift ;;
    --account) ACCOUNT=${2:?--account needs a value}; shift 2 ;;
    --realm) REALM=${2:?--realm needs a value}; shift 2 ;;
    --league) LEAGUE=${2:?--league needs a value}; shift 2 ;;
    --cycles) CYCLES=${2:?--cycles needs a value}; shift 2 ;;
    --at-most) AT_MOST=${2:?--at-most needs a value}; shift 2 ;;
    --tabs | --characters | --max-age)
        echo "refusing: $1 names coverage, and this driver writes no policy: it applies the stored one. Narrow it first with \`acq policy set\`, whose \`--json\` answer carries the command that puts the prior policy back (\`.undo.request\`)." >&2
        exit 2 ;;
    -*) echo "$usage" >&2; exit 2 ;;
    *)
        echo "refusing: '$1' is no flag. This driver takes no selection and writes no policy: it applies the stored one (\`acq policy set\` narrows it)." >&2
        exit 2 ;;
    esac
done
command -v jq >/dev/null || { echo "jq is required" >&2; exit 2; }
command -v python3 >/dev/null || { echo "python3 is required" >&2; exit 2; }
INTERACTIVE=0
if [ -t 0 ]; then INTERACTIVE=1; fi
if [ "$MODE" = live ] && [ "$INTERACTIVE" = 0 ] && [ -z "$AT_MOST" ]; then
    echo "refusing: stdin is not a terminal, so nobody reads each cycle's plan before it is applied. Say the most the run may send: --at-most N (read \`acq refresh --plan\` first)." >&2
    exit 2
fi

# ---- before any daemon ------------------------------------------------------

# The shared preflight, the launcher and the stop (tools/preflight.sh).
. "$here/tools/preflight.sh"
# No leftover isolation knob; the ceiling is set per daemon below.
refuse_leftovers
if [ -n "$AT_MOST" ]; then ceiling_ok "$AT_MOST" || exit 2; fi

RUN_START=$(date +%s)
RUN_DIR="$here/runs/$(date -u +%F)-tracer"
# rehearsals live apart from the evidence the ledger cites
if [ "$MODE" = mock ]; then RUN_DIR="$here/runs/mock/$(date -u +%F)-tracer"; fi
# one directory per attempt
if [ -d "$RUN_DIR" ] && [ -n "$(ls -A "$RUN_DIR")" ]; then
    RUN_DIR="$RUN_DIR-$(date -u +%H%M%S)"
fi
mkdir -p "$RUN_DIR"

# The socket derives from the world (C83): the owner's in live mode, the
# run's scratch store in mock. The run's journal and log are written
# into the bundle, so both are this run's alone.
if [ "$MODE" = live ]; then
    name_the_live_world   # the real provider and the owner's store, each named (C88: the tree's build defaults to neither)
else
    export ACQ_PROVIDER=mock
    export ACQ_STORE_DIR="$RUN_DIR/store"
fi
JOURNAL="$RUN_DIR/sends.jsonl"
export ACQ_LOG_DIR="$RUN_DIR/log"
daemon_log() { find "$RUN_DIR/log" -name daemon.log -type f 2>/dev/null | head -1; }

# No spawn, a clean tree, no daemon, a locked build, and provenance.json
# (tools/preflight.sh). With no daemon up and no spawn, none can appear.
preflight

ACCT=()
if [ -n "$ACCOUNT" ]; then ACCT=(--account "$ACCOUNT"); fi
acq() { "$ACQ" ${ACCT[@]+"${ACCT[@]}"} "$@"; }
status_json() { "$ACQ" daemon status --json 2>/dev/null || echo '{}'; }
daemon_up() { [ "$(status_json | jq -r '.pid // empty')" != "" ]; }
# Sends journaled since a byte offset (event lines excluded).
sends_since() { tail -c +$(($1 + 1)) "$JOURNAL" 2>/dev/null | grep -c '"method"' || true; }
span() { if [ "$1" -lt 90 ]; then echo "$1 s"; else echo "$((($1 + 30) / 60)) min"; fi; }
some() { if [ "$1" = 1 ]; then echo "1 $2"; else echo "$1 $2s"; fi; }
stop() { echo "*** $*" >&2; exit 1; }

COMPLETED=0
# The sends the last rails check read (check_rails, added_after_rails).
RAILS_SENT=
cleanup() {
    [ "$COMPLETED" = 1 ] && return 0
    echo ""
    if [ "$DAEMONS" = 0 ]; then
        echo "*** stopped before any daemon started; nothing was sent."
    else
        # A Ctrl-C reaches the daemon too, which then drains and leaves by
        # itself (C133), and the stop request joins that exit.
        if [ -n "$DAEMON_PID" ]; then echo "*** stopping daemon $DAEMON_PID: it drains and leaves within 18 s."; fi
        stop_daemon || true
        echo "*** stopped; no daemon is up."
    fi
    echo "*** the queue is on disk: \`acq jobs --all\` reads it (the live-run skill, \"If a run stops\")."
    if [ -e "$RUN_DIR/stop.txt" ]; then echo "*** the run stopped at a line its daemons journaled: $RUN_DIR/stop.txt"; fi
    if [ "$MODE" = mock ]; then echo "*** this run's world: ACQ_PROVIDER=mock ACQ_STORE_DIR=$ACQ_STORE_DIR"; fi
    echo "*** what was written is in $RUN_DIR"
    return 0
}
trap cleanup EXIT

# The daemon's own report, saved per lifetime after its sends: the socket
# it was reached on, its world, contract and artifact (C83, C84), the
# rails as read before the daemon's stop, a halt in force or not. A
# report that names no socket is no daemon's.
save_status() { # <tag>
    status_json >"$RUN_DIR/daemon-$1-status.json"
    [ -n "$(jq -r '.socket // empty' "$RUN_DIR/daemon-$1-status.json")" ] ||
        stop "$1: no daemon reported on this world's socket (daemon-$1-status.json)"
}

# The rails after a lifetime's sends, as only the daemon that sent them
# can say: the ceiling it was started under the plan's, its count of
# sends the journal's, and the ceiling's halt in force where the sends
# reached the ceiling and none where they are fewer (a cycle that
# skipped ends under it). How many sends a cycle owes is the verifier's
# function's to judge, once the daemon is gone; a journal count that merely
# matches is no evidence the ceiling was there.
check_rails() { # <what> <journal offset at its start> <ceiling>
    local st max sends halted journaled ok=1
    st=$(status_json)
    max=$(jq -r '.rails.max_sends // "none"' <<<"$st")
    sends=$(jq -r '.rails.sends // "unknown"' <<<"$st")
    halted=$(jq -r '.rails.halted // empty' <<<"$st")
    journaled=$(sends_since "$2")
    [ "$max" = "$3" ] || { echo "*** $1: the daemon's ceiling is $max, the plan's is $3" >&2; ok=0; }
    [ "$sends" = "$journaled" ] || { echo "*** $1: the daemon counted $sends send(s), $journaled journaled" >&2; ok=0; }
    if [ "$journaled" = "$3" ]; then
        case "$halted" in
        ceiling:*) ;;
        "") echo "*** $1: its sends reached the ceiling of $3 and no halt is in force" >&2; ok=0 ;;
        *) echo "*** $1: the daemon halted, and not on its ceiling: $halted" >&2; ok=0 ;;
        esac
    elif [ -n "$halted" ]; then
        echo "*** $1: the daemon halted at $journaled send(s) of its ceiling of $3: $halted" >&2; ok=0
    fi
    [ "$ok" = 1 ] || { echo "*** $1: the daemon's rails do not agree with its sends; read $JOURNAL, and \`acq jobs\` for what was refused" >&2; return 1; }
    RAILS_SENT=$journaled
}

# The daemon's stop adds no send: once it is gone, the sends journaled
# since the offset are the count the rails check read (RAILS_SENT). A
# send made after the driver last looked (another client's, while the
# daemon drained) is said by how many were added, and fails.
added_after_rails() { # <what> <journal offset at its start>
    local now
    now=$(sends_since "$2")
    [ "$now" = "$RAILS_SENT" ] && return 0
    echo "*** $1: $(some $((now - RAILS_SENT)) send) added after its rails were read ($RAILS_SENT journaled then, $now once its daemon was gone); a lifetime passes where its daemon's stop adds no send" >&2
    return 1
}

# nothing_waiting <what>: with its daemon gone, the queue on disk holds
# no open row, which may hold work the next daemon would resume: another
# client's job, submitted while the daemon was up and unsent at its
# stop, would go out under a ceiling planned for none of it (a row
# recorded running is failed at restore, not replayed, and is counted
# all the same). The read says what the departing daemon left at the
# instant it is made, and no more: a job another client leaves in the
# gap before the next launch (its own daemon started and stopped there)
# is inherited by that launch and sent under its cycle's ceiling, and
# closing that needs the run to own the world through each launch
# (#590). The same read is refuse_queue's in tools/preflight.sh, which
# this is to become when the preflight is next open.
nothing_waiting() { # <what>
    local open
    open=$("$ACQ" jobs --json 2>/dev/null | jq -e 'if .running == false and has("persisted") then (.persisted.total // 0) else error("no offline answer") end' 2>/dev/null) || {
        echo "*** $1: the queue on disk could not be read with its daemon gone, so it may hold work the next daemon would resume; \`acq jobs --all\` says why" >&2
        return 1
    }
    [ "$open" = 0 ] && return 0
    echo "*** $1: $open open row(s) left on disk may hold work the next daemon would resume, under a ceiling planned for none of it; a lifetime passes where its stop leaves no open row:" >&2
    "$ACQ" jobs >&2 || true
    return 1
}

# A failed apply ends the run with what a passing one keeps: the jobs
# (the list saved as the apply returned, the one judged: no later read
# shows another state), the daemon's report, its log. Then the daemon is
# stopped: the queue is on disk (C45), and a daemon left up would only
# refuse the next run.
fail_apply() { # <tag> <journal offset at cycle start> <ceiling>
    check_rails "cycle ${1#c}" "$2" "$3" || true
    status_json >"$RUN_DIR/daemon-$1-status.json"
    stop_daemon || true
    if [ -n "$(daemon_log)" ]; then cp "$(daemon_log)" "$RUN_DIR/daemon.log"; fi
    stop "cycle ${1#c} failed; the daemon is stopped and its evidence is in $RUN_DIR"
}

echo "tracer rung ($MODE): $ver at $tip, $REALM $LEAGUE, up to $(some "$CYCLES" cycle)"
echo "bundle: $RUN_DIR"

# No queue left on disk to resume under no plan of the run's.
refuse_queue

# ---- mock only: a login and a stored policy in the scratch world -------------

LOGIN_LIFETIME=0
if [ "$MODE" = mock ]; then
    login_offset=$(journal_size)
    launch_daemon 2 daemon-login.out
    mock_login tracer-rung || stop "the mock login failed"
    check_rails "the login" "$login_offset" 2
    save_status login
    stop_daemon || stop "the login's lifetime stopped the run"
    # Its count over its whole lifetime, the daemon gone.
    added_after_rails "the login" "$login_offset" || stop "the run stops at the login; its evidence is in $RUN_DIR"
    nothing_waiting "the login" || stop "the run stops at the login; its evidence is in $RUN_DIR"
    [ "$(sends_since "$login_offset")" = 2 ] || stop "the login: $(sends_since "$login_offset") send(s) journaled, not its 2"
    LOGIN_LIFETIME=1
    # stashes are PoE1 only: a poe2 entry covers characters alone
    facets='{"tabs": "all", "characters": "all"}'
    if [ "$REALM" = poe2 ]; then facets='{"characters": "all"}'; fi
    POLICY=$(jq -nc --arg r "$REALM" --arg l "$LEAGUE" --argjson f "$facets" \
        '{version: 3, realms: {($r): {leagues: {($l): ({max_age_seconds: 3600} + $f)}}}}')
    acq policy set "$POLICY" --json >"$RUN_DIR/policy-mock.json"
fi

# ---- the cycles ---------------------------------------------------------------

# What two envelopes must agree on to be the same plan: everything but
# the quote, the two timestamps a compile stamps afresh, and the ages
# inside reasons, which advance with the clock (the reason's kind stays).
plan_identity() {
    jq -S '.plan | del(.quote, .generated_at, .basis.snapshot_taken_at)
           | walk(if type == "object" then del(.age_seconds) else . end)' "$1"
}
count() { jq --arg k "$2" '[.plan.actions[] | select(.action == $k)] | length' "$1"; }
TTY=0
if [ -t 1 ] && [ -t 2 ]; then TTY=1; fi
progress() { # <file>: stderr lines, kept, and transient on a terminal
    local line
    while IFS= read -r line; do
        printf '%s\n' "$line" >>"$1"
        if [ "$TTY" = 1 ]; then printf '\r\033[2K%s' "$line" >&2; else printf '%s\n' "$line" >&2; fi
    done
}
report() { # stdout lines, over whatever transient line stands
    local line
    while IFS= read -r line; do
        if [ "$TTY" = 1 ]; then printf '\r\033[2K%s\n' "$line"; else printf '%s\n' "$line"; fi
    done
}
# The seconds a restored access token must have left beyond the cycle's
# estimate to be trusted through it (C135). A send refreshes a token with
# 5 s or less left, so one that would lapse inside the cycle refreshes at
# a send no plan can name; the driver waits it out instead.
TOKEN_MARGIN=30
# The acting account's access token, its seconds left as the daemon
# reports them once the start's keyring restore is over; empty when the
# daemon holds none for it.
token_seconds() {
    local st=
    for _ in $(seq 1 600); do
        st=$("$ACQ" auth status --json 2>/dev/null || echo '{}')
        [ "$(jq -r '.keyring // empty' <<<"$st")" = restoring ] || break
        sleep 0.1
    done
    jq -r --arg id "$ACTING_ID" '
        [.accounts[]? | select(.uuid == $id)]
        | if length == 1 then (.[0].access_expires_in_seconds // empty) else empty end' <<<"$st"
}

# One row per cycle for the verifier: cycle, lifetime index in the
# journal, requests, probes, ceiling, token POSTs planned, requests
# skipped (the daemon's rows), stash fetches planned, quote outcome.
CYCLE_ROWS="$RUN_DIR/cycles.tsv"
: >"$CYCLE_ROWS"
LIFETIMES=$LOGIN_LIFETIME
CLOSED=0
# The ceilings of the cycles applied so far, and the stated bound's check
# (C228): asked before a cycle's daemon starts, and again when a token
# refresh joins its ceiling, each time with no daemon up.
SPENT=0
SKIPPED=0
within_bound() { # <cycle> <its ceiling>
    [ -z "$AT_MOST" ] && return 0
    [ $((SPENT + $2)) -le "$AT_MOST" ] && return 0
    stop "cycle $1 needs a ceiling of $2 sends, which with the $SPENT sends the earlier cycles reserved passes the run's bound of $AT_MOST (--at-most); no daemon is up, and nothing of this cycle was sent"
}
for c in $(seq 1 "$CYCLES"); do
    tag="c$c"
    offline="$RUN_DIR/plan-$tag-offline.json"
    plan="$RUN_DIR/plan-$tag.json"

    # The plan with no daemon: the ceiling's source.
    daemon_up && stop "a daemon is up before cycle $c's plan"
    acq refresh --plan --realm "$REALM" --league "$LEAGUE" --json >"$offline" 2>"$RUN_DIR/plan-$tag-offline.note" || {
        cat "$RUN_DIR/plan-$tag-offline.note" >&2; exit 1; }
    daemon_up && stop "a daemon appeared while cycle $c's plan compiled: the plan spawned one"
    [ "$(jq -r '.plan.quote == null' "$offline")" = true ] || stop "cycle $c's plan carries a quote with no daemon up"
    ACTING_ID=$(jq -r '.plan.account_uuid' "$offline")
    logical=$(jq -r '.plan.logical_requests' "$offline")

    if [ "$logical" = 0 ]; then
        if [ "$c" = 1 ]; then
            acq refresh --plan="$offline"
            echo "refusing: the stored policy asks for nothing in $REALM $LEAGUE that is not fresh, so there is no run." >&2
            echo "\`acq policy show\` says what it covers; \`acq policy set\` changes it." >&2
            exit 2
        fi
        # The closed loop: an empty plan applies as a no-op that contacts nothing.
        acq refresh --apply --realm "$REALM" --league "$LEAGUE" --json >"$RUN_DIR/apply-$tag-noop.json"
        [ "$(jq -r '.requests' "$RUN_DIR/apply-$tag-noop.json")" = 0 ] || stop "the empty plan's apply reported requests"
        daemon_up && stop "the empty plan's apply spawned a daemon"
        echo ""
        echo "cycle $c: nothing left to fetch; the empty plan's apply started no daemon"
        CLOSED=$c
        break
    fi

    lists=$(count "$offline" list_stashes)
    stashes=$(($(count "$offline" fetch_tab) + $(count "$offline" fetch_substash)))
    clists=$(count "$offline" list_characters)
    chars=$(count "$offline" fetch_character)
    [ $((lists + stashes + clists + chars)) = "$logical" ] || stop "cycle $c's plan carries an action kind this driver does not count"
    [ "$(jq -r '.plan.wire_sends.min' "$offline")" = "$logical" ] || stop "cycle $c's plan: its wire minimum is not its request count"
    # One HEAD per route a lifetime first touches: the stash list, the
    # stash fetch, the character list, the character fetch.
    probes=0
    for n in "$lists" "$stashes" "$clists" "$chars"; do
        if [ "$n" -gt 0 ]; then probes=$((probes + 1)); fi
    done
    # The cycle's seconds on the wire, over-estimated on purpose: a ~343 s
    # hold per 30 GETs on one policy and a ~15 s hold per 15, a minute of
    # slack. The stash and character policies pace side by side, so the
    # cycle lasts the longer one.
    est=5
    if [ "$MODE" = live ]; then
        gets=$stashes
        if [ "$chars" -gt "$gets" ]; then gets=$chars; fi
        est=$(((gets / 30) * 343 + (gets / 15) * 15 + 60))
    fi
    # What a cycle lands at its start is the oldest fact when the next
    # plan compiles, so the window must outlive the cycle with margin, or
    # the next plan fetches it all again and the loop cannot close.
    window=$(jq -r '.plan.max_age_seconds' "$offline")
    if [ $((est * 2)) -gt "$window" ]; then
        echo "refusing: cycle $c would take about $(span "$est") and the policy's window is $(span "$window"): what it lands would be stale before the next plan." >&2
        echo "A window of at least $((est * 2)) s lets the loop close: the league's max_age_seconds, which \`acq policy set\` writes." >&2
        exit 2
    fi
    need=$((est + TOKEN_MARGIN))

    # The daemon, under the ceiling its token calls for.
    posts=0
    ceiling=$((probes + logical))
    within_bound "$c" "$ceiling"
    cycle_offset=$(journal_size)
    launch_daemon "$ceiling" "daemon-$tag.out"
    LIFETIMES=$((LIFETIMES + 1))
    left=$(token_seconds)
    if [ -z "$left" ] || [ "$left" -lt "$need" ]; then
        # Stopped before it sent anything, and replaced by one whose
        # ceiling carries the refresh's POST: a token read, its own
        # lifetime in the journal.
        stop_daemon || stop "cycle $c: the token read's lifetime stopped the run"
        [ "$(sends_since "$cycle_offset")" = 0 ] || stop "the token read sent something"
        nothing_waiting "cycle $c's token read" || stop "the run stops at cycle $c's token read; its evidence is in $RUN_DIR"
        mv "$RUN_DIR/daemon-$tag.out" "$RUN_DIR/daemon-$tag-read.out"
        if [ -n "$left" ] && [ "$left" -gt 3 ]; then
            echo ""
            echo "cycle $c: the access token has $(span "$left") left and the cycle needs $(span "$need")."
            echo "Waiting until $(date -v "+$((left - 3))S" +%H:%M:%S 2>/dev/null || date -d "+$((left - 3)) seconds" +%H:%M:%S) for it to lapse, so the cycle's first send is its refresh."
            sleep $((left - 3))
        fi
        posts=1
        ceiling=$((1 + probes + logical))
        within_bound "$c" "$ceiling"
        launch_daemon "$ceiling" "daemon-$tag.out"
        LIFETIMES=$((LIFETIMES + 1))
    fi

    # The same plan with the daemon's quote: the file that is applied.
    acq refresh --plan --realm "$REALM" --league "$LEAGUE" --json >"$plan" 2>"$RUN_DIR/plan-$tag.note" || {
        cat "$RUN_DIR/plan-$tag.note" >&2; stop_daemon || true; exit 1; }
    if [ "$(plan_identity "$offline")" != "$(plan_identity "$plan")" ]; then
        echo "*** cycle $c: the plan compiled with the daemon up is not the offline plan plus a quote:" >&2
        diff <(plan_identity "$offline") <(plan_identity "$plan") >&2 || true
        stop_daemon || true
        exit 1
    fi
    [ "$(sends_since "$cycle_offset")" = 0 ] || { stop_daemon || true; stop "cycle $c: the quote sent something"; }
    if [ "$(jq -r '.plan.quote != null' "$plan")" = true ]; then
        quote="quoted"
    else
        quote="unquoted: $(jq -r '.quote_note // "no note"' "$plan" | tr -d '\n')"
    fi

    echo ""
    echo "cycle $c: the plan"
    echo ""
    # the plan's own `next:` line names a command this driver is about to run
    acq refresh --plan="$plan" | grep -v '^next: ' | sed 's/^/    /'
    echo ""
    refresh_words="no token refresh"
    if [ "$posts" = 1 ]; then refresh_words="1 token refresh"; fi
    echo "cycle $c: $(some "$logical" request) under a ceiling of $ceiling sends ($(some "$probes" probe), $refresh_words), about $(span "$est")."
    if [ "$INTERACTIVE" = 1 ]; then
        read -r -p "Enter to apply, Ctrl-C to stop: "
    fi

    # The apply's stdout is its report and its stderr its progress line
    # and, when it fails, its reason: both are kept, line by line. On a
    # terminal a stderr line is drawn in place and a stdout line over it.
    : >"$RUN_DIR/apply-$tag.err"
    mkfifo "$RUN_DIR/apply.fifo"
    progress "$RUN_DIR/apply-$tag.err" <"$RUN_DIR/apply.fifo" &
    progress_pid=$!
    applied=0
    acq refresh --apply="$plan" 2>"$RUN_DIR/apply.fifo" | tee "$RUN_DIR/apply-$tag.txt" | report || applied=$?
    wait "$progress_pid" || true
    rm -f "$RUN_DIR/apply.fifo"
    if [ "$TTY" = 1 ]; then printf '\r\033[2K' >&2; fi

    # The cycle's requests, by its jobs' states (C234, a cycle's every
    # request accounted for): every job of the lifetime (`--all`: the
    # default lists ten of each), read once as the apply returns, and the
    # rows under the newest parentless apply counted by state. With no
    # such row, or no list, there are no states to count, and no count is
    # said: a zero would be a measurement.
    states=
    why="the job list could not be read (jobs-$tag.json)"
    if "$ACQ" jobs --all --json >"$RUN_DIR/jobs-$tag.json" 2>/dev/null; then
        why="the job list holds no apply job (jobs-$tag.json)"
        states=$(jq -r '([.rows[] | select(.kind == "apply" and .parent == null)] | max_by(.id)) as $p
            | select($p != null)
            | [.rows[] | select(.parent == $p.id) | .state] as $s
            | [$p.id, $p.state] + [("done", "skipped", "failed", "cancelled") as $k | $s | map(select(. == $k)) | length]
            | @tsv' "$RUN_DIR/jobs-$tag.json" 2>/dev/null) || states=
    fi
    counted="no states to count"
    if [ -n "$states" ]; then
        IFS=$'\t' read -r job job_state done_n skipped_n failed_n cancelled_n <<<"$states"
        # Each skipped request by name: a target, not empty, as the apply
        # job's result gives it, the protocol's form (it details the first
        # ten). The sentence's names and their count are one list; a result
        # that cannot be read names none.
        names=
        named=0
        if [ "$skipped_n" != 0 ]; then
            "$ACQ" result "$job" --json >"$RUN_DIR/result-$tag.json" 2>/dev/null || true
            while IFS= read -r name; do
                names="${names:+$names, }$name"
                named=$((named + 1))
            done < <(jq -r '.skipped_children[]?.target | strings | select(. != "")' "$RUN_DIR/result-$tag.json" 2>/dev/null || true)
        fi
        unnamed=$((skipped_n - named))
        skipped_words="$skipped_n skipped"
        if [ "$named" != 0 ] && [ "$unnamed" -gt 0 ]; then
            skipped_words="$skipped_n skipped ($names; $unnamed not named)"
        elif [ "$named" != 0 ]; then
            skipped_words="$skipped_n skipped ($names)"
        elif [ "$unnamed" -gt 0 ]; then
            skipped_words="$skipped_n skipped ($unnamed not named)"
        fi
        counted="$done_n done, $skipped_words, $failed_n failed, $cancelled_n cancelled"
    fi
    # Said before the requests and the sends are judged, so a stop at
    # either stands under it.
    echo "cycle $c: $(some "$logical" request): $counted; $(some "$(sends_since "$cycle_offset")" send) under a ceiling of $ceiling"
    if [ "$applied" != 0 ]; then
        echo "*** cycle $c: the apply failed. Its own words (apply-$tag.err):" >&2
        tail -n 20 "$RUN_DIR/apply-$tag.err" >&2
    fi
    if [ -z "$states" ]; then
        echo "*** cycle $c: no states to count: $why" >&2
        fail_apply "$tag" "$cycle_offset" "$ceiling"
    fi
    # Each judgment of the requests that fails says so, and then the run
    # stops: a shortfall of names is said where a request also failed.
    judged=pass
    if [ "$applied" != 0 ] || [ "$job_state" != done ] || [ "$failed_n" != 0 ] || [ "$cancelled_n" != 0 ] ||
        [ $((done_n + skipped_n)) != "$logical" ]; then
        echo "*** cycle $c: the apply exited $applied and job $job's state is $job_state; a cycle passes where the apply exits 0, its job is done, none failed, none cancelled, done plus skipped equal the requests, and every send is accounted for" >&2
        judged=stop
    fi
    if [ "$named" != "$skipped_n" ]; then
        echo "*** cycle $c: the apply job's result names $named of its $skipped_n skipped (result-$tag.json); a cycle passes where its line names each" >&2
        judged=stop
    fi
    [ "$judged" = pass ] || fail_apply "$tag" "$cycle_offset" "$ceiling"
    # What only the daemon can say, asked while it is up; then it stops.
    check_rails "cycle $c" "$cycle_offset" "$ceiling"
    save_status "$tag"
    stop_daemon || stop "cycle $c: its lifetime stopped the run"
    # Three judgments, the daemon gone, and no row is kept and no daemon
    # starts before each passes. Its stop added no send to what the rails
    # read, and left no job on disk for the next daemon; and its sends
    # over its whole lifetime are the plan's, by the verifier's function
    # (C234). The function alone cannot tell a
    # late send from a planned one where it moves the sum: a stash HEAD
    # sent after every stash fetch was skipped raises what is observed
    # and what is expected alike. The row is built once, its skipped
    # counted from the daemon's own rows, and kept as judged.
    added_after_rails "cycle $c" "$cycle_offset" || judged=stop
    nothing_waiting "cycle $c" || judged=stop
    row=$(printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s' "$c" "$LIFETIMES" "$logical" "$probes" "$ceiling" "$posts" "$skipped_n" "$stashes" "$quote")
    if ! sends_judged=$(python3 "$here/tools/tracer-verify.py" --cycle "$JOURNAL" "$cycle_offset" "$row"); then
        printf '%s\n' "$sends_judged" >&2
        echo "*** cycle $c: a cycle passes where every send is accounted for: its sends are its ceiling less what its skipped fetches would have sent" >&2
        judged=stop
    fi
    if [ "$judged" != pass ]; then
        if [ -n "$(daemon_log)" ]; then cp "$(daemon_log)" "$RUN_DIR/daemon.log"; fi
        stop "cycle $c failed; the daemon is stopped and its evidence is in $RUN_DIR"
    fi
    SPENT=$((SPENT + ceiling))
    SKIPPED=$((SKIPPED + skipped_n))
    printf '%s\n' "$row" >>"$CYCLE_ROWS"
done
if [ "$CLOSED" = 0 ]; then
    echo ""
    echo "the plan is not empty after $(some "$CYCLES" cycle): \`acq refresh --plan\` says what is left. Recorded as such, not as a failure."
fi

# ---- the store, read back (no daemon) -------------------------------------------

# Since the run started, plus an hour of margin. The default lists ten
# events, so the limit is explicit, and reaching it stops the run: the
# evidence would be cut short.
hours=$(python3 -c "import time; print((time.time() - $RUN_START) / 3600 + 1)")
acq store status >"$RUN_DIR/store-status.txt" 2>&1
acq store events --hours "$hours" --limit 1000000 --summary --expand >"$RUN_DIR/store-events.txt"
[ "$(acq store events --hours "$hours" --limit 1000000 --json | jq '.limit_reached')" = false ] ||
    stop "the item events since the run started reached the readback's limit: store-events.txt is cut short"
if [ "$MODE" = mock ]; then
    launch_daemon 2 daemon-logout.out
    acq auth logout >/dev/null 2>&1 || true
    stop_daemon || stop "the logout's lifetime stopped the run"
fi
# No daemon is left; what remains is reading.
COMPLETED=1

# ---- the verdict ------------------------------------------------------------------

# The verification runs on the bundle's journal from byte 0 through the
# bundle's own copy of the verifier, so verify.sh reproduces the verdict
# wherever the bundle lives and whatever the tree's verifier becomes.
[ -f "$JOURNAL" ] || stop "no journal was written at $JOURNAL"
if [ -n "$(daemon_log)" ]; then cp "$(daemon_log)" "$RUN_DIR/daemon.log"; fi
# Which daemon sent: every lifetime's header against provenance.json (C84).
provenance_matches_journal "$JOURNAL" >"$RUN_DIR/provenance.txt"
cp "$here/tools/tracer-verify.py" "$RUN_DIR/tracer-verify.py"
(cd "$RUN_DIR" && shasum -a 256 tracer-verify.py sends.jsonl cycles.tsv provenance.json >checksums.sha256)
cat >"$RUN_DIR/verify.sh" <<EOS
#!/bin/sh
# Re-verify this bundle: $(basename "$RUN_DIR"), $ver, tip $tip (provenance.json).
# Uses the verifier copied into the bundle, never the working tree's.
cd "\$(dirname "\$0")" && shasum -a 256 -c checksums.sha256 >/dev/null &&
    python3 ./tracer-verify.py sends.jsonl 0 cycles.tsv $LOGIN_LIFETIME $CLOSED $MODE $REALM
EOS
chmod +x "$RUN_DIR/verify.sh"

echo ""
if ! "$RUN_DIR/verify.sh" >"$RUN_DIR/summary.txt"; then
    cat "$RUN_DIR/summary.txt"
    stop "the journal does not verify; evidence in $RUN_DIR"
fi
python3 "$RUN_DIR/tracer-verify.py" "$JOURNAL" 0 "$CYCLE_ROWS" "$LOGIN_LIFETIME" "$CLOSED" "$MODE" "$REALM" brief |
    sed -n '/^lifetime /,/^$/p'
skips=
if [ "$SKIPPED" != 0 ]; then skips="; $(some "$SKIPPED" request) skipped, none sent"; fi
if [ "$CLOSED" != 0 ]; then
    echo "pass: the loop closed at cycle $CLOSED, every send verified against its plan$skips."
else
    echo "pass on the wire: every send verified against its plan; the loop did not close in $(some "$CYCLES" cycle)$skips."
fi
echo "bundle: $RUN_DIR (summary.txt is the verdict per send; ./verify.sh reproduces it)"
if [ "$MODE" = live ] && [ "$INTERACTIVE" = 1 ]; then
    echo "next: tell the session the run is done; it writes the RUN-LEDGER.md row from the bundle."
fi
