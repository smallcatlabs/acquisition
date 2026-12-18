#!/usr/bin/env bash
# run-faults.sh: plant each fault of faults.csv in turn and say which
# forms of the reference check catch it (search-reference-check,
# decision 3). Run as a user who is not root, from the checkout, with
# the experiment's switch applied (switch.patch):
#
#   MAXSEC=6000 run-faults.sh [fault ...]
#
# One build per fault serves every pass: the switch is read at run time.
# Pass A, the checks off, stops at the first failing test. A fault that
# passes it runs the full form (pass B), and one only the full form
# catches runs r0, r1 and r2 (pass C), each to the end so every failing
# test is named. A fault with a row in results.csv is skipped, so a run
# cut short is taken up by the next. It starts no fault after MAXSEC.
#
# It writes results.csv, and the failing tests of each run under
# failing/, which caught-by.csv is, folded into one file. The run of
# record took two copies of this script at once, the second in a
# worktree of its own with D naming this directory, going through the
# list from its other end.
set -u
cd "$(git rev-parse --show-toplevel)" || exit 2
D=audits/test-cost-2026-12/data/reference-check
OUT=$D/results.csv
LOGS=${LOGS:-target/reference-check-logs}
mkdir -p "$LOGS" "$D/failing"
SRC=crates/acquisition-search/src
T0=$(date +%s)
[ -s "$OUT" ] || echo "fault,build,off,full,r0,r1,r2,seconds" >"$OUT"
git checkout -q -- "$SRC"

run() { # run <fault> <form> <fail-fast flag>: caught, missed or timeout; failing tests listed
  local log=$LOGS/$1.$2.log
  env ACQ_REFCHECK="$2" timeout 1500 cargo nextest run -p acquisition-search --all-targets "$3" >"$log" 2>&1
  local rc=$?
  grep -E '^\s+(FAIL|TIMEOUT|SIGTERM|SIGKILL|SIGABRT|SIGSEGV|ABORT)' "$log" | sed -E 's/^.*\) //' | sort -u >"$D/failing/$1.$2.txt"
  [ -s "$D/failing/$1.$2.txt" ] || rm -f "$D/failing/$1.$2.txt"
  if [ $rc -eq 0 ]; then echo missed
  elif [ $rc -eq 124 ] || grep -qE '^\s+(TIMEOUT|SIGTERM)' "$log"; then echo timeout
  else echo caught; fi
}

faults=("$@")
[ ${#faults[@]} -gt 0 ] || mapfile -t faults < <(tail -n +2 "$D/faults.csv" | cut -d, -f1)
for f in "${faults[@]}"; do
  grep -q "^$f," "$OUT" && continue
  [ $(( $(date +%s) - T0 )) -lt "${MAXSEC:-6000}" ] || { echo "out of time before $f"; break; }
  t=$(date +%s)
  build=ok; off=; full=; r0=; r1=; r2=
  if ! git apply "$D/faults/$f.patch" 2>"$LOGS/$f.apply.log"; then
    build=no-apply
  elif ! timeout 900 cargo nextest run -p acquisition-search --all-targets --no-run >"$LOGS/$f.build.log" 2>&1; then
    build=unviable
  else
    off=$(run "$f" off --fail-fast)
    if [ "$off" = missed ]; then
      full=$(run "$f" full --no-fail-fast)
      if [ "$full" != missed ]; then
        r0=$(run "$f" r0 --no-fail-fast)
        r1=$(run "$f" r1 --no-fail-fast)
        r2=$(run "$f" r2 --no-fail-fast)
      fi
    fi
  fi
  git checkout -q -- "$SRC"
  echo "$f,$build,$off,$full,$r0,$r1,$r2,$(( $(date +%s) - t ))" | tee -a "$OUT"
done
git checkout -q -- "$SRC"
echo "piece done after $(( $(date +%s) - T0 )) s"
