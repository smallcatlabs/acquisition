#!/bin/bash
# Round 4 searches: one at a time, 2 threads, 10 min cap each. A search
# that does not finish leaves no result file and fails the batch.
B=${CARGO_TARGET_DIR:-/tmp/lanes-model-target}/release/lanes
cd "$(dirname "$0")" || exit 2
[ -x "$B" ] || { echo "no search tool at $B: cargo build --release here first, with the same CARGO_TARGET_DIR" >&2; exit 2; }
failed=0
while read -r n a; do
  [ -z "$n" ] && continue
  while [ "$(free -g | awk 'NR==2{print $7}')" -lt 5 ]; do sleep 10; done
  echo "== $n"
  rm -f results/r4/$n.txt
  if out=$(timeout 600 $B search $a --threads 2 --out results/r4/$n.txt); then
    echo "$out" | grep -E '^(depth|== |no window|events)'
  else
    echo "(stopped at 10 min or failed: no result kept)"; rm -f results/r4/$n.txt; failed=1
  fi
done <<'LIST'
B0-floor-1route-f2-d11 --padding report-only:0 --policy syn-2-10 --routes 1 --foreign 2 --depth 11
B0-sliding-1route-f2-d11 --padding report-only:0 --policy syn-2-10 --routes 1 --foreign 2 --depth 11 --expiry sliding
B2m0-floor-1route-f2-d11 --padding arrival:0 --policy syn-2-10 --routes 1 --foreign 2 --depth 11
B2m0-sliding-1route-f2-d11 --padding arrival:0 --policy syn-2-10 --routes 1 --foreign 2 --depth 11 --expiry sliding
B0-floor-flagged-d12 --padding report-only:0 --policy syn-9-10-1-60 --routes 1 --foreign 0 --flag 0 --depth 12
B2m0-floor-flagged-d12 --padding arrival:0 --policy syn-9-10-1-60 --routes 1 --foreign 0 --flag 0 --depth 12
B0-slidinc-1route-f0-d10 --padding report-only:0 --policy syn-2-10 --routes 1 --foreign 0 --depth 10 --expiry sliding-inclusive
B100-slidinc-1route-f0-d10 --padding report-only:100 --policy syn-2-10 --routes 1 --foreign 0 --depth 10 --expiry sliding-inclusive
B2m0-slidinc-1route-f0-d10 --padding arrival:0 --policy syn-2-10 --routes 1 --foreign 0 --depth 10 --expiry sliding-inclusive
B0-up-1route-f0-d10 --padding report-only:0 --policy syn-2-10 --routes 1 --foreign 0 --depth 10 --expiry exclusive
q5-B-no-inflight --padding report-only:0 --policy syn-1-10 --routes 1 --foreign 1 --no-inflight --depth 10
q5-B-no-spacing --padding report-only:0 --policy syn-2-10 --routes 1 --foreign 1 --spacing 0 --depth 11
q5-B-no-unreached --padding report-only:0 --policy syn-2-10 --routes 1 --foreign 0 --flag 0 --no-unreached --depth 10
q5-B-unreached-60000 --padding report-only:0 --policy syn-9-10-1-60 --routes 1 --foreign 0 --flag 0 --unreached 60000 --depth 12
q5-B-unreached-59999 --padding report-only:0 --policy syn-9-10-1-60 --routes 1 --foreign 0 --flag 0 --unreached 59999 --depth 12
B0-floor-2routes-f1-d10 --padding report-only:0 --policy syn-1-10 --routes 2 --foreign 1 --depth 10
B0-sliding-2routes-f1-d10 --padding report-only:0 --policy syn-1-10 --routes 2 --foreign 1 --depth 10 --expiry sliding
B2m0-floor-2routes-f1-d10 --padding arrival:0 --policy syn-1-10 --routes 2 --foreign 1 --depth 10
B2m0-sliding-2routes-f1-d10 --padding arrival:0 --policy syn-1-10 --routes 2 --foreign 1 --depth 10 --expiry sliding
B100-floor-1route-f2-d11 --padding report-only:100 --policy syn-2-10 --routes 1 --foreign 2 --depth 11
B100-sliding-1route-f2-d11 --padding report-only:100 --policy syn-2-10 --routes 1 --foreign 2 --depth 11 --expiry sliding
B100-floor-2routes-f1-d10 --padding report-only:100 --policy syn-1-10 --routes 2 --foreign 1 --depth 10
B100-sliding-2routes-f1-d10 --padding report-only:100 --policy syn-1-10 --routes 2 --foreign 1 --depth 10 --expiry sliding
B100-floor-flagged-d12 --padding report-only:100 --policy syn-9-10-1-60 --routes 1 --foreign 0 --flag 0 --depth 12
LIST
[ $failed = 0 ] && echo "ALL DONE" || { echo "NOT ALL DONE: a search above did not finish" >&2; exit 1; }
