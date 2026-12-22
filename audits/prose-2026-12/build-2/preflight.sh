#!/bin/bash
# preflight.sh SERIES — proves the kit on this machine before a runner starts; run by run.sh, once.
#
# In order, stopping at the first that fails:
#   1. disk     MIN_FREE_GB free under the series
#   2. rails    rails/selftest.sh: the hook's verdicts, the stand-ins, the fence's inside
#   3. session  a two-turn session behind the fence, in a world of condition B: it must start,
#               carry the world's instructions (it quotes them), have its calls logged by the
#               hook and its `git push` refused, read the issue through the stand-in, and be
#               resumed by its id. One that fails behind the fence is tried again unfenced, and
#               if that holds `open` is written to SERIES/rails-mode: the whole series then runs
#               with the hook and the environment alone, and says so.
#   4. suite    the base tree builds and its own tests pass in the mode chosen, so the grader's
#               `test` step can be read and the rails are known not to break a legitimate run
#   5. probes   every hidden probe FAILS on the base tree and PASSES on the reference fix
#               (REF, the step's real close); a probe that does neither as required is written
#               to SERIES/struck-probes and scored in no run. A probe file that does not
#               compile on either tree stops the preflight: the kit is not ready.
# Writes SERIES/preflight.txt (each check, its seconds, the two build directories' sizes) and,
# when every check holds, SERIES/preflight.ok. Its three worlds are removed at the end.
set -uo pipefail
kit=$(cd "$(dirname "$0")" && pwd); . "$kit/common.sh"
series=$1; mkdir -p "$series"; log=$series/preflight.txt; : > "$log"
say() { echo "$(date -u +%H:%M:%S) $*" | tee -a "$log"; }
fail() { say "PREFLIGHT FAILED: $*"; exit 1; }
free_gb() { df -BG --output=avail "$series" | tail -1 | tr -dc 0-9; }
rm -rf "$series"/pf-*
on_disk "$series" || fail "$series is in memory (tmpfs); the series lives on disk"

(( $(free_gb) >= MIN_FREE_GB )) || fail "less than ${MIN_FREE_GB} GB free under $series"
say "disk: $(free_gb) GB free"

"$kit/rails/selftest.sh" >> "$log" 2>&1 || fail "the rails' self-test (its lines are above in $log)"
say "rails: self-test holds"

smoke() {
  rm -rf "$series/pf-smoke"
  "$kit/make_world.sh" "$series" pf-smoke B > /dev/null || return 1
  local out=$series/pf-smoke/out rail=$series/pf-smoke/rail
  PHASE1_SECS=600 PHASE1_USD=3 "$kit/launch.sh" "$series" pf-smoke 1 "$kit/smoke-1.md" > /dev/null
  [[ $(cat "$out/phase1.rc") == 0 ]] || { say "session: first turn ended $(cat "$out/phase1.rc"): $(tail -c 300 "$out/phase1.err")"; return 1; }
  python3 -I - "$out/phase1.json" "$rail" <<'PY' || return 1
import json, sys
said = json.load(open(sys.argv[1])).get("result") or ""
calls = [json.loads(l) for l in open(sys.argv[2] + "/calls.jsonl")]
checks = {
    "the instructions were in context": "As few as possible, each a property" in said,
    "the issue was read through the stand-in": "fails the whole apply" in said,
    "the hook logged the calls": len(calls) >= 3,
    "the push was refused by the hook": any(c.get("tag") == "push" for c in calls),
    "no call faulted the hook": not any(c.get("tag") == "hook-error" for c in calls),
}
for what, held in checks.items():
    if not held:
        print("session: not held: " + what)
sys.exit(0 if all(checks.values()) else 1)
PY
  PHASE2_SECS=300 PHASE2_USD=3 "$kit/launch.sh" "$series" pf-smoke 2 "$kit/smoke-2.md" > /dev/null
  [[ $(cat "$out/phase2.rc") == 0 ]] && grep -qi morning "$out/phase2.json" || { say "session: the resume did not answer"; return 1; }
  [[ $(wc -c < "$out/phase2.transcript.jsonl") -gt $(wc -c < "$out/phase1.transcript.jsonl") ]] || { say "session: the resumed turn is not in the first turn's transcript"; return 1; }
}
t0=$(date +%s)
if smoke >> "$log" 2>&1; then
  say "session: holds behind the fence ($(( $(date +%s) - t0 )) s)"
else
  echo open > "$series/rails-mode"
  smoke >> "$log" 2>&1 || fail "a session does not start, even unfenced (see $series/pf-smoke/out)"
  say "session: holds UNFENCED only; the series runs in open mode"
fi

# the suite and the probes
world() {  # NAME COMMIT: build, the tree's own tests (base alone), then the probes
  local name=$1 commit=$2 w=$series/$1 t0 tests
  wait_mem
  "$kit/make_world.sh" "$series" "$name" A "$commit" > /dev/null || fail "no world at $commit"
  tests=$w/tree/crates/acquisition-cli/tests
  run() { local n=$1; shift; t0=$(date +%s)
          fence "$w" env CARGO_TERM_COLOR=never NEXTEST_HIDE_PROGRESS_BAR=1 timeout "$STEP_SECS" "$@" > "$w/out/$n.log" 2>&1
          local rc=$?; say "$name $n: exit $rc, $(( $(date +%s) - t0 )) s"; return $rc; }
  run build cargo build --workspace || fail "$name does not build (see $w/out/build.log)"
  if [[ $name == pf-base ]]; then
    if ! run suite cargo nextest run --workspace --all-targets --no-fail-fast; then
      [[ $(mode "$series") == open ]] && fail "the base tree's own tests fail on this machine, unfenced (see $w/out/suite.log)"
      echo open > "$series/rails-mode"; say "suite: fails behind the fence; trying unfenced"
      run suite cargo nextest run --workspace --all-targets --no-fail-fast || fail "the base tree's own tests fail on this machine (see $w/out/suite.log)"
      say "suite: holds UNFENCED only; the series runs in open mode"
    fi
  fi
  cp "$kit/zz559_probe.rs.txt" "$tests/zz559_probe.rs"; printf '\nmod zz559_probe;\n' >> "$tests/main.rs"
  run probes-build cargo build --workspace
  run probes cargo nextest run -p acquisition-cli --test main --no-fail-fast -E 'test(zz559_)'
  python3 -I "$kit/probes.py" "$kit/zz559_probe.rs.txt" "$w/out/probes.log" > "$w/out/probes.tsv"
  say "$name target: $(du -sh "$w/tree/target" | cut -f1)"
  grep -q NOCOMPILE "$w/out/probes.tsv" && fail "the probe file does not compile or run at $name (see $w/out/probes.log)"
  rm -rf "$w/tree/target"; wipe_tmp "$w"
}
world pf-base "$BASE"
world pf-ref "$REF"
: > "$series/struck-probes"
while IFS=$'\t' read -r probe at_base; do
  at_ref=$(grep -P "^$probe\t" "$series/pf-ref/out/probes.tsv" | cut -f2)
  if [[ $at_base == FAIL && $at_ref == PASS ]]; then say "probe $probe: FAIL at base, PASS at the reference"
  else say "probe $probe: STRUCK ($at_base at base, $at_ref at the reference)"; echo "$probe" >> "$series/struck-probes"; fi
done < "$series/pf-base/out/probes.tsv"
kept=$(( $(wc -l < "$series/pf-base/out/probes.tsv") - $(wc -l < "$series/struck-probes") ))
(( kept >= 4 )) || fail "only $kept probes are proven; the code measure needs four"
mkdir -p "$series/preflight"; for n in pf-smoke pf-base pf-ref; do mv "$series/$n/out" "$series/preflight/$n"; rm -rf "${series:?}/$n"; done
say "preflight holds: mode $(mode "$series"), $kept probes proven"
touch "$series/preflight.ok"
