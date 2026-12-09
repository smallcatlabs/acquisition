#!/usr/bin/env bash
# Every recorded result of the porter's instrument. Run from this directory.
# Each search stays under ten minutes on a 24-thread machine.
set -u
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-/tmp/lanes-model-target}
cargo build --release -q || exit 2
B=$CARGO_TARGET_DIR/release/lanes
R=results
mkdir -p $R
failed=0
# A search that does not finish leaves no result file and fails the batch.
s() {
  local out=$1 text; shift; echo "== $out: $*"; rm -f $R/$out.txt
  if text=$(timeout 900 $B search "$@" --out $R/$out.txt); then echo "$text" | grep -E '^(depth|==|no window)'
  else echo "(stopped at 15 min or failed: no result kept)"; rm -f $R/$out.txt; failed=1; fi
}

# ---- Q1: the design as written ----
s q1-w-1route-foreign1      --policy syn-2-10 --routes 1 --foreign 1 --depth 13
s q1-w-1route-foreign2      --policy syn-2-10 --routes 1 --foreign 2 --depth 13
s q1-w-1route-5xx           --policy syn-2-10 --routes 1 --foreign 1 --replies r,2,5 --depth 13
s q1-w-2routes-foreign0     --policy syn-1-10 --routes 2 --foreign 0 --depth 12
s q1-w-2routes-foreign1     --policy syn-1-10 --routes 2 --foreign 1 --depth 11
s q1-w-unreached-flagged    --policy syn-9-10-1-60 --routes 1 --foreign 0 --flag 0 --depth 13
s q1-w-unreached-head       --policy syn-9-10-1-60 --routes 1 --foreign 0 --depth 13
s q1-w-restart-flagged      --policy syn-2-10 --routes 1 --foreign 0 --restarts 1 --flag 0 --depth 12
s q1-w-restart-head         --policy syn-2-10 --routes 1 --foreign 0 --restarts 1 --depth 12

# ---- Q1: the design with the three restatements ----
s q1-r-1route-foreign1      --restated --policy syn-2-10 --routes 1 --foreign 1 --depth 13
s q1-r-1route-foreign2      --restated --policy syn-2-10 --routes 1 --foreign 2 --depth 13
s q1-r-1route-5xx           --restated --policy syn-2-10 --routes 1 --foreign 1 --replies r,2,5 --depth 13
s q1-r-1route-429uncounted  --restated --policy syn-2-10 --routes 1 --foreign 2 --429-uncounted --depth 13
s q1-r-2routes-foreign0     --restated --policy syn-1-10 --routes 2 --foreign 0 --depth 12
s q1-r-2routes-foreign1     --restated --policy syn-1-10 --routes 2 --foreign 1 --depth 11
s q1-r-unreached-flagged    --restated --policy syn-9-10-1-60 --routes 1 --foreign 0 --flag 0 --depth 13
s q1-r-restart-flagged      --restated --policy syn-2-10 --routes 1 --foreign 0 --restarts 1 --flag 0 --depth 12

# ---- Q5: where each guard binds, on the restated design ----
s q5-base-1route-binding    --restated --policy syn-2-10 --routes 1 --foreign 1 --depth 11 --binding
s q5-base-2routes-binding   --restated --policy syn-1-10 --routes 2 --foreign 0 --depth 10 --binding
# ---- Q5: each guard out alone, restated base ----
s q5-r-no-inflight-1route   --restated --policy syn-1-10 --routes 1 --foreign 1 --no-inflight --depth 12
s q5-r-no-inflight-2routes  --restated --policy syn-1-10 --routes 2 --foreign 0 --no-inflight --depth 11
s q5-r-no-unreached         --restated --policy syn-2-10 --routes 1 --foreign 0 --flag 0 --no-unreached --depth 12
s q5-r-no-buffer-1route     --restated --policy syn-2-10 --routes 1 --foreign 1 --buffer 0 --depth 13
s q5-r-no-buffer-2routes    --restated --policy syn-1-10 --routes 2 --foreign 0 --buffer 0 --depth 11
s q5-r-no-buffer-inclusive  --restated --policy syn-2-10 --routes 1 --foreign 1 --buffer 0 --expiry inclusive --depth 13
s q5-r-buffer-inclusive     --restated --policy syn-2-10 --routes 1 --foreign 1 --expiry inclusive --depth 13
s q5-r-no-spacing-1route    --restated --policy syn-2-10 --routes 1 --foreign 1 --spacing 0 --depth 13
s q5-r-no-spacing-2routes   --restated --policy syn-1-10 --routes 2 --foreign 0 --spacing 0 --depth 11
# ---- Q5: each guard out alone, the design as written (rule 1's literal count) ----
s q5-w-no-inflight-1route   --policy syn-1-10 --routes 1 --foreign 0 --no-inflight --depth 12
s q5-w-no-buffer-1route-f0  --policy syn-2-10 --routes 1 --foreign 0 --buffer 0 --depth 13
s q5-w-no-spacing-1route-f0 --policy syn-2-10 --routes 1 --foreign 0 --spacing 0 --depth 13

# ---- Q6 ----
rm -f $R/q6.txt
$B q6 --steps 20 --out $R/q6.txt > /dev/null && echo "== q6 written" || { rm -f $R/q6.txt; failed=1; }
[ $failed = 0 ] || { echo "NOT ALL DONE: a search above did not finish" >&2; exit 1; }
