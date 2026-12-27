#!/bin/bash
# tracer-rung-breakers.sh — the tracer driver's promises about what a run
# leaves behind, each staged against the mock and required: the driver
# names no policy outside its comments, so no run, passed or failed,
# changes a stored one; a run stores no sync policy, and says each cycle in one sentence; a run of a request's
# words asks that one request at every compile, a map tab's pages among
# what it fetches, and closes on an empty plan whose apply starts no
# daemon; a selection outside those words, and among them an age, a
# budget, a place, a plan or an apply, is refused before anything is made;
# a failed apply's own words are in the bundle, with no states counted; a
# cycle
# that skipped fetches passes, its sentence naming each, its sends its
# ceiling less what they would have sent and no halt in force, where
# every stash fetch was skipped too (C234, every request and every send
# accounted for); a cycle whose requests are not each done or skipped,
# whose skipped fetches are not each named, or whose ceiling is one too
# high, skip or none, stops, its sentence counting the failed, the
# cancelled or the skipped, and no daemon starts after it; so does a
# send made after the rails were read (a GET, or a stash HEAD alone that
# the verifier's sum cannot tell from a planned one) and a job left
# waiting on disk when the daemon stopped; the verifier's self-test
# holds; and a run
# whose cycle would pass its stated bound starts no daemon for it, while
# a live run with no terminal and no bound is refused before anything is
# made (C228), as is one with no age to close under. A fault is one text changed in a copy of the driver
# (`drift`), never a knob in the driver.
#
#   tools/tracer-rung-breakers.sh
#
# No gate stage runs this: a case starts mock daemons, some seconds
# each. Run it by hand after touching tools/tracer-rung.sh, with no
# daemon up and nothing else building (it builds through the driver's
# preflight). Bundles go to runs/mock/ as a rehearsal's do.
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
ACQ="$here/target/debug/acq"
# The copy runs from tools/, where the driver finds the workspace.
copy="$here/tools/.tracer-rung-case.sh"
trap 'rm -f "$copy"' EXIT
left=$(python3 -I "$here/tools/mock_world.py" leftovers) || exit 1
for v in $left; do unset "$v"; done

fails=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; echo "$OUT" | grep -v '^    ' | tail -n 12 | sed 's/^/     /'; fails=$((fails + 1)); }

# drift [<old> <new>]...: the driver with each text replaced, each of
# which must occur exactly once; no arguments is the driver as it is.
drift() {
    python3 -I - "$here/tools/tracer-rung.sh" "$copy" "$@" <<'PY' || { echo "FAIL the drift found no single place for: ${1:-}"; exit 1; }
import sys
src, dst, *pairs = sys.argv[1:]
text = open(src).read()
for old, new in zip(pairs[::2], pairs[1::2]):
    if text.count(old) != 1:
        sys.exit(1)
    text = text.replace(old, new)
open(dst, "w").write(text)
PY
    chmod +x "$copy"
}

# run <driver args...>: sets OUT (both streams), RC and B (the bundle, or
# empty where the driver named none).
run() {
    OUT=$("$copy" --mock "$@" </dev/null 2>&1)
    RC=$?
    B=$(printf '%s\n' "$OUT" | sed -n 's/^bundle: \([^ ]*\).*/\1/p' | head -1)
}
world() { ACQ_PROVIDER=mock ACQ_NO_SPAWN=1 ACQ_STORE_DIR="$B/store" ACQ_LOG_DIR="$B/log" "$@"; }
# Whether the run's world holds no sync policy.
no_policy() { world "$ACQ" --account tracer-rung policy show --json | jq -e 'has("policy") and .policy == null' >/dev/null; }
passed() { printf '%s\n' "$OUT" | grep -q '^pass'; }
# halt_free <cycle>: its daemon's saved report has its rails and no halt.
halt_free() { jq -e '.rails.max_sends != null and (.rails.halted // "") == ""' "$B/daemon-c$1-status.json" >/dev/null 2>&1; }

# said <regex>: the bundle's run said a line matching it (an ERE).
said() { printf '%s\n' "$OUT" | grep -Eq -- "$1"; }
# after_stop <cycle>: no daemon started after the cycle the run stopped
# at, the next cycle's and the mock's logout alike.
after_stop() { [ -n "$B" ] && ! compgen -G "$B/daemon-c$(($1 + 1))*.out" >/dev/null && [ ! -e "$B/daemon-logout.out" ]; }
# stopped_at: the cycle whose sentence is the run's last.
stopped_at() { printf '%s\n' "$OUT" | sed -n 's/^cycle \([0-9]*\): .*; [0-9]* sends* under a ceiling of [0-9]*$/\1/p' | tail -1; }

name="the verifier's self-test holds"
OUT=$(python3 -I "$here/tools/tracer-verify.py" --self-test 2>&1)
if [ "$(printf '%s\n' "$OUT" | tail -1)" = "self-test green" ]; then ok "$name"; else bad "$name"; fi

# Read from the driver's text and not from a run's end, so it holds of a
# run that fails as of one that passes, and of a policy stored before it.
name="the driver names no policy verb"
# policy_lines <file>: its lines that name a policy, comment lines aside.
policy_lines() { grep -vE '^[[:space:]]*#' "$1" | grep -iE 'policy'; }
OUT=$(policy_lines "$here/tools/tracer-rung.sh")
if [ -s "$here/tools/tracer-rung.sh" ] && [ -z "$OUT" ]; then ok "$name"; else bad "$name"; fi
drift '# ---- before any daemon ------------------------------------------------------' '"$ACQ" --account "$ACCOUNT" policy clear --if-revision 1'
OUT=$(policy_lines "$copy")
if [ "$(printf '%s\n' "$OUT" | grep -c 'policy clear')" = 1 ]; then ok "$name (the case tells a driver that clears one)"; else bad "$name (the case tells a driver that clears one)"; fi

name="a run stores no sync policy"
drift
run
if [ "$RC" = 0 ] && passed && [ -d "$B" ] && no_policy; then ok "$name"; else bad "$name"; fi

name="a passing run says each cycle in one sentence: its requests by state, its sends under its ceiling"
lines=0
while IFS=$'\t' read -r c _ requests _ ceiling _; do
    word=requests; [ "$requests" = 1 ] && word=request
    said "^cycle $c: $requests $word: $requests done, 0 skipped, 0 failed, 0 cancelled; $ceiling sends under a ceiling of $ceiling\$" && lines=$((lines + 1))
done <"$B/cycles.tsv"
if [ "$RC" = 0 ] && [ "$lines" -gt 1 ] && [ "$lines" = "$(wc -l <"$B/cycles.tsv" | tr -d ' ')" ]; then ok "$name"; else bad "$name"; fi

name="a run of a request's words asks one request at every compile, fetches a map tab's pages, and closes with no daemon"
run --older-than 2h -- tabs maps --pages
# what each compile of the run asked, the offline and the quoted alike
asked=$(jq -Sc '[.plan.basis.request, .plan.max_age_seconds]' "$B"/plan-c*.json | sort | uniq -c | sed 's/^ *//')
# the closing cycle applied its empty plan and started no daemon for it
closed=$(printf '%s\n' "$OUT" | sed -n 's/^cycle \([0-9]*\): nothing left to fetch; .* started no daemon$/\1/p')
if [ "$RC" = 0 ] && passed && [ "$(printf '%s\n' "$asked" | wc -l | tr -d ' ')" = 1 ] &&
    jq -e '.plan.basis.request | .tabs.ids == ["maps"] and .pages == true and (has("characters") | not)' "$B/plan-c1.json" >/dev/null &&
    [ "$(jq .plan.max_age_seconds "$B/plan-c1.json")" = 7200 ] &&
    jq -se 'any(.[].plan.actions[]; .action == "fetch_substash" and .parent == "maps")' "$B"/plan-c?.json >/dev/null &&
    [ -n "$closed" ] && [ ! -e "$B/daemon-c$closed.out" ] && [ "$(jq .requests "$B/apply-c$closed-noop.json")" = 0 ]; then ok "$name"; else bad "$name"; fi

# The apply's line in the driver: a case edits the plan's file before
# it, or cancels its job beside it.
APPLY='    acq refresh --apply="$plan" 2>"$RUN_DIR/apply.fifo" | tee "$RUN_DIR/apply-$tag.txt" | report || applied=$?'
# rewrite <jq on each action> [<old> <new>]...: a drift that rewrites the
# plan's file before its apply, as apply_loop.rs's tests do: each action
# edited (the jq sees the cycle's number as $c), the quote (which names
# each job it priced) removed with the edit, and any further drift beside
# it. A cycle the edit leaves as it was applies as compiled.
rewrite() {
    local edit
    edit=$(cat <<EOF
    if ! jq -e --arg c "\$c" '.plan.actions == (.plan.actions | map($1))' "\$plan" >/dev/null; then
        jq --arg c "\$c" '.plan |= (del(.quote) | .actions |= map($1))' "\$plan" >"\$plan.edit" && mv "\$plan.edit" "\$plan"
    fi
EOF
    )
    shift
    drift "$APPLY" "$edit"$'\n'"$APPLY" "$@"
}
# A fetch the stored listing does not name, skipped (C231); and one of a
# substash of a plain tab, which the stored rows cannot refuse (C164)
# and the mock answers 404: sent, and failed.
GONE='.id = "gone"'
SUBSTASH='.action = "fetch_substash" | .parent = .id | .id = "no-such-substash"'
# The rehearsal's cycle 2 fetches the tabs (`dump` among them) and the
# characters; asked for `tabs --pages`, its cycle 2 fetches the tabs and
# cycle 3 the substashes (`m001`, under `maps`, among them).
DUMP_GONE="if .id == \"dump\" and \$c == \"2\" then $GONE else . end"
# A ceiling one more than the plan's, in every cycle or in cycle 2 alone,
# with a token refresh or without one.
ONE_MORE=('ceiling=$((probes + logical))' 'ceiling=$((probes + logical + 1))'
    'ceiling=$((1 + probes + logical))' 'ceiling=$((1 + probes + logical + 1))')
ONE_MORE_C2=('ceiling=$((probes + logical))' 'ceiling=$((probes + logical + (c == 2)))'
    'ceiling=$((1 + probes + logical))' 'ceiling=$((1 + probes + logical + (c == 2)))')
# skipped_one <target> [<short>]: the cycle whose sentence names that one
# fetch skipped, its done one short of its requests and its sends <short>
# short of its ceiling (one, unless told).
skipped_one() {
    local line re="^cycle ([0-9]+): ([0-9]+) requests: ([0-9]+) done, 1 skipped \($1\), 0 failed, 0 cancelled; ([0-9]+) sends under a ceiling of ([0-9]+)\$"
    line=$(printf '%s\n' "$OUT" | grep -E "$re" | tail -1)
    [[ $line =~ $re ]] && [ $((BASH_REMATCH[3] + 1)) = "${BASH_REMATCH[2]}" ] &&
        [ $((BASH_REMATCH[4] + ${2:-1})) = "${BASH_REMATCH[5]}" ] && echo "${BASH_REMATCH[1]}"
}
# accounted_stop: the stop is the sends' judgment, the verifier's line
# above it: no judgment of the requests refused the cycle, and the
# daemon's rails agreed with its sends.
accounted_stop() {
    said "a cycle passes where every send is accounted for" && said "  <-- MISMATCH$" &&
        ! said "a cycle passes where the apply exits 0" && ! said "rails do not agree"
}

name="a cycle with a failed request stops, its sentence saying so, and no daemon starts after it (C234)"
# a substash of the plain tab, which the stored rows cannot refuse (C164)
# and the mock answers 404: sent, and failed
rewrite "if .id == \"dump\" then $SUBSTASH else . end"
run
n=$(stopped_at)
if [ "$RC" = 1 ] && ! passed && said "^cycle $n: [0-9]+ requests: [0-9]+ done, 0 skipped, 1 failed, 0 cancelled; " &&
    said "none failed, none cancelled, done plus skipped equal the requests, and every send is accounted for" && after_stop "$n"; then ok "$name"; else bad "$name"; fi

name="a cycle with a cancelled request stops, its sentence saying so, and no daemon starts after it (C234)"
# a loop beside the apply cancels its job once the job list holds it
# (the cancel cascades to the children still waiting), gives up after ten
# seconds, and is ended and waited for when the apply returns
cancel=$(cat <<'EOF'
    ( end=$((SECONDS + 10))
      while [ "$SECONDS" -lt "$end" ]; do
          id=$("$ACQ" jobs --json 2>/dev/null | jq -r '[.rows[]? | select(.kind == "apply" and .parent == null)] | max_by(.id) | .id // empty' 2>/dev/null) || id=
          if [ -n "$id" ]; then "$ACQ" cancel "$id" >"$RUN_DIR/cancel-$tag.txt" 2>&1; exit 0; fi
          sleep 0.05
      done ) &
    canceller=$!
EOF
)
drift "$APPLY" "$cancel"$'\n'"$APPLY"$'\n''    kill "$canceller" 2>/dev/null || true; wait "$canceller" 2>/dev/null || true'
run
n=$(stopped_at)
if [ "$RC" = 1 ] && ! passed && said "^cycle $n: [0-9]+ requests: [0-9]+ done, [0-9]+ skipped, [0-9]+ failed, [1-9][0-9]* cancelled; " &&
    said "none failed, none cancelled, done plus skipped equal the requests, and every send is accounted for" && after_stop "$n"; then ok "$name"; else bad "$name"; fi

name="a run whose cycles each skipped a fetch passes, each line naming it, one send under its ceiling and no halt (C234)"
# a tab the account's stored listing does not name in cycle 2, and a
# substash the map tab's stored row does not name in cycle 3: each
# skipped, never sent (C231); each fetched as itself a cycle later, so
# the loop closes at cycle 5
rewrite "if .id == \"dump\" and \$c == \"2\" then $GONE elif .id == \"m001\" and \$c == \"3\" then .id = \"m-gone\" else . end"
run --cycles 5 -- tabs --pages
gone=$(skipped_one Standard/gone)
m_gone=$(skipped_one Standard/maps/m-gone)
if [ "$RC" = 0 ] && passed && [ -n "$gone" ] && [ -n "$m_gone" ] && [ "$m_gone" -gt "$gone" ] &&
    halt_free "$gone" && halt_free "$m_gone" && said '^pass: the loop closed at cycle 5, .*; 2 requests skipped, none sent\.$' &&
    [ "$(cut -f7 "$B/cycles.tsv" | tr '\n' ' ')" = "0 1 1 0 " ]; then ok "$name"; else bad "$name"; fi

name="a cycle whose every stash fetch was skipped passes: no stash HEAD, its characters fetched, its sends its ceiling less the skipped and one (C234)"
# every tab of cycle 2 renamed to one the stored listing does not name;
# the run stops after it, so no later cycle fetches them as themselves
rewrite 'if .action == "fetch_tab" then .id = "gone-" + .id else . end'
run --cycles 2
line=$(printf '%s\n' "$OUT" | grep -E '^cycle 2: ' | tail -1)
re='^cycle 2: ([0-9]+) requests: ([0-9]+) done, ([0-9]+) skipped \((Standard/gone-[^,]*(, Standard/gone-[^,]*)*)\), 0 failed, 0 cancelled; ([0-9]+) sends under a ceiling of ([0-9]+)$'
pid=$(jq -r '.pid // empty' "$B/daemon-c2-status.json" 2>/dev/null)
on_route() { jq -c --argjson p "${pid:-0}" --arg m "$1" --arg r "$2" 'select(.pid == $p and .method == $m and (.route | startswith($r)))' "$B/sends.jsonl" | wc -l | tr -d ' '; }
if [ "$RC" = 0 ] && passed && [[ $line =~ $re ]] && [ $((BASH_REMATCH[2] + BASH_REMATCH[3])) = "${BASH_REMATCH[1]}" ] &&
    [ "$(tr -cd ',' <<<"${BASH_REMATCH[4]}" | wc -c | tr -d ' ')" = $((BASH_REMATCH[3] - 1)) ] &&
    [ "${BASH_REMATCH[3]}" = "$(jq '[.plan.actions[] | select(.action == "fetch_tab" or .action == "fetch_substash")] | length' "$B/plan-c2-offline.json")" ] &&
    [ $((BASH_REMATCH[6] + BASH_REMATCH[3] + 1)) = "${BASH_REMATCH[7]}" ] && [ -n "$pid" ] &&
    [ "$(on_route HEAD stash@)" = 0 ] && [ "$(on_route GET stash@)" = 0 ] && [ "$(on_route HEAD character@)" = 1 ] &&
    [ "$(on_route GET character@)" = "$(jq '[.plan.actions[] | select(.action == "fetch_character")] | length' "$B/plan-c2-offline.json")" ] &&
    [ "$(on_route GET character@)" != 0 ] && halt_free 2; then ok "$name"; else bad "$name"; fi

name="a ceiling one too high stops the cycle that skipped, its sends two short, and no daemon starts after it (C234)"
rewrite "$DUMP_GONE" "${ONE_MORE_C2[@]}"
run --cycles 5
n=$(skipped_one Standard/gone 2)
if [ "$RC" = 1 ] && ! passed && [ "$n" = 2 ] && [ "$(stopped_at)" = 2 ] && accounted_stop &&
    said "^  - ceiling [0-9]+ is not " && after_stop 2; then ok "$name"; else bad "$name"; fi

name="a send made after the rails were read, before the daemon stops, stops the run at that cycle, and no daemon starts after it (C234)"
# in the cycle that skipped `dump`, one more fetch, of `cur1`, submitted
# through the mock after the rails and the status were read and before
# the stop: a frontend beside the run, its send a 2xx the daemon had
# room for; the cycle's journal is judged whole, once the daemon is gone
STOP_LINE='    stop_daemon || stop "cycle $c: its lifetime stopped the run"'
EXTRA='    if [ "$c" = 2 ]; then "$ACQ" stash cur1 --league Standard >"$RUN_DIR/extra-send.txt" 2>&1; fi'
rewrite "$DUMP_GONE" "$STOP_LINE" "$EXTRA"$'\n'"$STOP_LINE"
run --cycles 5
n=$(skipped_one Standard/gone)
# the verifier's count is one more than the cycle's sentence said
line=$(printf '%s\n' "$OUT" | grep -E '^  - [0-9]+ send\(s\), not [0-9]+ = ceiling ' | tail -1)
re='^  - ([0-9]+) send\(s\), not ([0-9]+) = ceiling [0-9]+ .* less 1 skipped$'
if [ "$RC" = 1 ] && ! passed && [ "$n" = 2 ] && [ "$(stopped_at)" = 2 ] && accounted_stop &&
    said '^\*\*\* cycle 2: 1 send added after its rails were read ' &&
    [[ $line =~ $re ]] && [ $((BASH_REMATCH[2] + 1)) = "${BASH_REMATCH[1]}" ] && after_stop 2; then ok "$name"; else bad "$name"; fi

name="a stash HEAD alone, made after the rails were read in a cycle whose every stash fetch was skipped, stops the run there, the function alone passing it (C234)"
# every tab of cycle 2 renamed, so no stash HEAD goes in the apply; then,
# the rails read, a fetch of `cur1` submitted through the mock, and the
# daemon told to stop (SIGTERM: it drains) as soon as that fetch's
# opening HEAD is journaled, before its GET may start (no two starts
# within 200 ms): the HEAD raises what the function observes and what it
# expects alike, so only the count the rails read can tell it was late
LATE_HEAD=$(cat <<'EOF'
    late=
    if [ "$c" = 2 ]; then
        "$ACQ" stash cur1 --league Standard >"$RUN_DIR/late-send.txt" 2>&1 &
        late=$!
        for _ in $(seq 1 1000); do
            j=$(tail -c +$((cycle_offset + 1)) "$JOURNAL")
            if [[ $j == *'"method":"HEAD","route":"stash@'* ]]; then kill -TERM "$DAEMON_PID" || true; break; fi
            sleep 0.005
        done
    fi
EOF
)
rewrite 'if .action == "fetch_tab" then .id = "gone-" + .id else . end' "$STOP_LINE" \
    "$LATE_HEAD"$'\n'"$STOP_LINE"$'\n''    if [ -n "$late" ]; then kill "$late" 2>/dev/null || true; wait "$late" 2>/dev/null || true; fi'
# The staging misses where the late fetch's GET started before the stop
# (a loaded machine can let the 200 ms pass before the TERM lands): the
# cycle's journal then holds a stash GET, and the case stages again, three
# times at most. It fails as unstaged only where none held, and as the
# driver's fault only where one held and the run did not stop there.
staged=
for attempt in 1 2 3; do
    run --cycles 2
    pid=$(jq -r '.pid // empty' "$B/daemon-c2-status.json" 2>/dev/null)
    if [ -n "$pid" ] && [ "$(on_route GET stash@)" != 0 ]; then
        echo "     (staging $attempt missed: the late fetch's GET started before the stop; staging again)"
        continue
    fi
    staged=$attempt
    break
done
if [ -z "$staged" ]; then
    echo "FAIL $name: could not be staged (in 3 attempts the late fetch's GET started before the stop each time)"
    fails=$((fails + 1))
elif [ "$RC" = 1 ] && ! passed && [ "$(stopped_at)" = 2 ] && [ -n "$pid" ] &&
    [ "$(on_route HEAD stash@)" = 1 ] && [ "$(on_route GET stash@)" = 0 ] &&
    said '^\*\*\* cycle 2: 1 send added after its rails were read \([0-9]+ journaled then, [0-9]+ once its daemon was gone\)' &&
    ! said "  <-- MISMATCH" && said "cycle 2 failed; the daemon is stopped" && after_stop 2; then ok "$name"; else bad "$name"; fi

name="a job another client left waiting when a cycle's daemon stopped stops the run before the next daemon resumes it"
# cycle 1 ends halted on its ceiling; then, the rails read, a fetch of
# `cur1` submitted through the mock, which the halted daemon cannot send,
# so it waits on disk when the daemon stops
LATE_JOB='    if [ "$c" = 1 ]; then "$ACQ" submit stash --params '"'"'{"id": "cur1"}'"'"' --detach >"$RUN_DIR/late-job.txt" 2>&1; fi'
drift "$STOP_LINE" "$LATE_JOB"$'\n'"$STOP_LINE"
run
if [ "$RC" = 1 ] && ! passed && [ "$(stopped_at)" = 1 ] && [ -s "$B/late-job.txt" ] &&
    said '^\*\*\* cycle 1: 1 open row\(s\) left on disk may hold work the next daemon would resume' && ! said "added after its rails were read" &&
    ! said "  <-- MISMATCH" && said "cycle 1 failed; the daemon is stopped" && after_stop 1; then ok "$name"; else bad "$name"; fi

name="a ceiling one too high stops a run that skipped nothing, at its first cycle, and no daemon starts after it (C234)"
drift "${ONE_MORE[@]}"
run
if [ "$RC" = 1 ] && ! passed && [ "$(stopped_at)" = 1 ] && accounted_stop &&
    said '^cycle 1: [0-9]+ requests: [0-9]+ done, 0 skipped, 0 failed, 0 cancelled; ' &&
    said "^  - ceiling [0-9]+ is not " && after_stop 1; then ok "$name"; else bad "$name"; fi

name="a skipped fetch whose result gives an empty target is not named, and the cycle stops before the rails"
# the result's one row carries an empty target: a name is a target, not empty
RESULT='"$ACQ" result "$job" --json >'
rewrite "if .id == \"dump\" then $GONE else . end" "$RESULT" "echo '{\"skipped_children\": [{\"target\": \"\"}]}' >"
run
n=$(stopped_at)
if [ "$RC" = 1 ] && ! passed && said "^cycle $n: [0-9]+ requests: [0-9]+ done, 1 skipped \(1 not named\), 0 failed, 0 cancelled; " &&
    said "result names 0 of its 1 skipped" && said "cycle $n failed; the daemon is stopped" && after_stop "$n"; then ok "$name"; else bad "$name"; fi

name="an unreadable result names none, and the shortfall is said beside a failed request"
# the result file left empty, and the fetch of cur1 failing beside the skip
rewrite "if .id == \"dump\" then $GONE elif .id == \"cur1\" then $SUBSTASH else . end" "$RESULT" ': >'
run
n=$(stopped_at)
if [ "$RC" = 1 ] && ! passed && said "^cycle $n: [0-9]+ requests: [0-9]+ done, 1 skipped \(1 not named\), 1 failed, 0 cancelled; " &&
    said "result names 0 of its 1 skipped" && said "none failed, none cancelled, done plus skipped equal the requests, and every send is accounted for" &&
    after_stop "$n"; then ok "$name"; else bad "$name"; fi

name="a selection asked of the driver is refused before anything is made"
for flag in --tabs --characters --max-age; do
    run "$flag" cur1
    if [ "$RC" = 2 ] && [ -z "$B" ] && [[ $OUT == *"refusing: '$flag'. What a run fetches is one refresh request's words"* ]]; then ok "$name ($flag)"; else bad "$name ($flag)"; fi
done

name="a word the request does not choose by is refused before anything is made, named with its reason"
# word <the word refused> <a phrase of its reason> <words...>
word() {
    local refused=$1 why=$2
    shift 2
    run -- "$@"
    if [ "$RC" = 2 ] && [ -z "$B" ] && [[ $OUT == "refusing: '$refused' among the request's words: "*"$why"* ]]; then ok "$name ($*)"; else bad "$name ($*)"; fi
}
word --older-than=2h "the age is the run's own" tabs maps --older-than=2h
word --older-than "the age is the run's own" --older-than 2h
word --never-fetched "the age is the run's own" tabs --never-fetched
word --max-requests "--at-most N" tabs --max-requests 5
word --plan "the driver compiles each cycle's plan" characters --plan
word --expand "the driver compiles each cycle's plan" tabs --expand
word --apply=p.json "the driver compiles each cycle's plan" --apply=p.json
word --realm "the driver's own option" tabs --realm pc
word --league=Hardcore "the driver's own option" tabs --league=Hardcore
word --account "the driver's own option" tabs --account x
word --json "in the form it reads" tabs --json
word -- "read as ids" tabs -- maps
word maps "they begin with" maps --pages
word --pages "they begin with" --pages

name="an age that is none is refused before anything is made"
run --older-than 90
if [ "$RC" = 2 ] && [ -z "$B" ] && [[ $OUT == *"'90' is no age"* ]]; then ok "$name"; else bad "$name"; fi

name="an age a cycle would outlive stops the run before that cycle's daemon"
run --older-than 0m
if [ "$RC" = 2 ] && ! passed && [[ $OUT == *"the run's age is 0m"* ]] && [ ! -e "$B/daemon-c1.out" ]; then ok "$name"; else bad "$name"; fi

name="a failed apply's own words are in the bundle, and no states are counted"
# the injected fault is a league the plan is not of, refused before any
# job or send: the bundle's words must name it, not merely be there, and
# with no job there is no count, not a zero
drift '--apply="$plan" 2>' '--apply="$plan" --league NoSuchLeague 2>'
run
if [ "$RC" != 0 ] && ! passed && grep -qF -- '--league NoSuchLeague conflicts' "$B/apply-c1.err" &&
    said '^cycle 1: [0-9]+ requests: no states to count; ' && ! said '^cycle 1: .* done, ' && after_stop 1; then ok "$name"; else bad "$name"; fi

name="a cycle past the run's stated bound starts no daemon (C228)"
# the rehearsal's first cycle is two listings under two probes: 4 sends
drift
run --at-most 3
if [ "$RC" = 1 ] && ! passed && [[ $OUT == *"passes the run's bound of 3"* ]] && [ ! -e "$B/daemon-c1.out" ] && [ ! -e "$B/apply-c1.txt" ]; then ok "$name"; else bad "$name"; fi
# the drift is the bound's own check gone: the same run then applies
drift '    [ -z "$AT_MOST" ] && return 0' '    return 0'
run --at-most 3
if [ -e "$B/apply-c1.txt" ]; then ok "$name (the case tells a driver without the check)"; else bad "$name (the case tells a driver without the check)"; fi

name="a bound that is no whole number is refused before anything is made"
drift
run --at-most 0
if [ "$RC" = 2 ] && [ -z "$B" ]; then ok "$name"; else bad "$name"; fi

# The live refusals are asked of a copy that ends where they do, so no
# fault in one of them can start a live run.
drift '# ---- before any daemon ------------------------------------------------------' 'echo "past the refusals"; exit 99'
name="a live run with no terminal and no bound is refused before anything is made (C228)"
OUT=$("$copy" --account nobody </dev/null 2>&1); RC=$?
if [ "$RC" = 2 ] && [[ $OUT == *"--at-most N"* ]] && [[ $OUT != *"bundle:"* ]]; then ok "$name"; else bad "$name"; fi

name="a live run with no age to close under is refused before anything is made"
OUT=$("$copy" --account nobody --at-most 5 </dev/null 2>&1); RC=$?
if [ "$RC" = 2 ] && [[ $OUT == *"needs the age it closes under: --older-than D"* ]]; then ok "$name (no terminal)"; else bad "$name (no terminal)"; fi
# at a terminal, which a pty is
at_a_terminal() { python3 -I -c 'import os, pty, sys; sys.exit(os.waitstatus_to_exitcode(pty.spawn(sys.argv[1:])))' "$copy" "$@" </dev/null 2>&1; }
OUT=$(at_a_terminal --account nobody); RC=$?
if [ "$RC" = 2 ] && [[ $OUT == *"needs the age it closes under: --older-than D"* ]]; then ok "$name (a terminal)"; else bad "$name (a terminal)"; fi
OUT=$(at_a_terminal --account nobody --older-than 2h); RC=$?
if [ "$RC" = 99 ]; then ok "$name (one with an age passes)"; else bad "$name (one with an age passes)"; fi

if [ "$fails" = 0 ]; then echo "tracer-rung breakers: all held"; else echo "tracer-rung breakers: $fails FAILED"; exit 1; fi
