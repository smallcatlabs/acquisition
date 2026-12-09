#!/bin/bash
# Round 3 searches: one at a time, 2 threads, 10 min cap each. A search
# that does not finish leaves no result file and fails the batch.
B=${CARGO_TARGET_DIR:-/tmp/lanes-model-target}/release/lanes
cd "$(dirname "$0")" || exit 2
[ -x "$B" ] || { echo "no search tool at $B: cargo build --release here first, with the same CARGO_TARGET_DIR" >&2; exit 2; }
failed=0
while read -r n a; do
  [ -z "$n" ] && continue
  while [ "$(free -g | awk 'NR==2{print $7}')" -lt 5 ]; do sleep 10; done
  echo "== $n"
  rm -f results/r3/$n.txt
  if out=$(timeout 600 $B search $a --threads 2 --out results/r3/$n.txt); then
    echo "$out" | grep -E '^(depth|== |no window|events)'
  else
    echo "(stopped at 10 min or failed: no result kept)"; rm -f results/r3/$n.txt; failed=1
  fi
done <<'LIST'
ba250-syn-1-10-2routes-f1-d10 --padding bucket:250 --policy syn-1-10 --routes 2 --foreign 1 --depth 10
ba250-syn-9-10-1-60-flagged-d12 --padding bucket:250 --policy syn-9-10-1-60 --routes 1 --foreign 0 --flag 0 --depth 12
ba250-skew300-syn-2-10-d10 --padding bucket:250 --policy syn-2-10 --routes 1 --foreign 0 --depth 10 --skews -300,300
ba250-sliding-syn-2-10-f1-d10 --padding bucket:250 --policy syn-2-10 --routes 1 --foreign 1 --depth 10 --expiry sliding
ba250-exclusive-syn-2-10-f1-d10 --padding bucket:250 --policy syn-2-10 --routes 1 --foreign 1 --depth 10 --expiry exclusive
port-sliding-syn-2-10-f1-d10 --policy syn-2-10 --routes 1 --foreign 1 --depth 10 --expiry sliding
port-floor-syn-2-10-f1-d10 --policy syn-2-10 --routes 1 --foreign 1 --depth 10
r-sliding-syn-2-10-f1-d10 --restated --policy syn-2-10 --routes 1 --foreign 1 --depth 10 --expiry sliding
r-floor-syn-2-10-f2-d12 --restated --policy syn-2-10 --routes 1 --foreign 2 --depth 12
q5-r-no-inflight-1route --restated --policy syn-1-10 --routes 1 --foreign 1 --no-inflight --depth 10
q5-r-no-buffer-1route --restated --policy syn-2-10 --routes 1 --foreign 1 --buffer 0 --depth 11
q5-r-no-spacing-1route --restated --policy syn-2-10 --routes 1 --foreign 1 --spacing 0 --depth 11
q5-r-unreached-60000 --restated --policy syn-9-10-1-60 --routes 1 --foreign 0 --flag 0 --unreached 60000 --depth 12
q5-r-unreached-59999 --restated --policy syn-9-10-1-60 --routes 1 --foreign 0 --flag 0 --unreached 59999 --depth 12
q5-ba-no-inflight-1route --padding bucket:250 --policy syn-1-10 --routes 1 --foreign 1 --no-inflight --depth 10
q5-ba-no-spacing-1route --padding bucket:250 --policy syn-2-10 --routes 1 --foreign 1 --spacing 0 --depth 11
q5-ba-unreached-60000 --padding bucket:250 --policy syn-9-10-1-60 --routes 1 --foreign 0 --flag 0 --unreached 60000 --depth 12
q5-ba-unreached-59999 --padding bucket:250 --policy syn-9-10-1-60 --routes 1 --foreign 0 --flag 0 --unreached 59999 --depth 12
q5-ba-no-unreached --padding bucket:250 --policy syn-2-10 --routes 1 --foreign 0 --flag 0 --no-unreached --depth 10
LIST
[ $failed = 0 ] && echo "ALL DONE" || { echo "NOT ALL DONE: a search above did not finish" >&2; exit 1; }
