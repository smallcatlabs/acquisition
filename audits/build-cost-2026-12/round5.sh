#!/bin/sh
S=/private/tmp/claude-502/s/899283786016/scratchpad
y() { python3 -I yardstick.py "$@"; }
y run 1 $S/base r2:base $S/p3 r2:p3-cli-opt0 || exit 1
y run 5 $S/base r5:base $S/now r5:now || exit 1
cd $S/now || exit 1
for i in 1 2 3; do for t in 10 16 24; do
  s=$(date +%s)
  NEXTEST_TEST_THREADS=$t cargo nextest run --workspace --all-targets --offline > $S/threads-$t-$i.log 2>&1
  e=$(date +%s)
  echo "threads $t run $i wall $((e-s)) $(grep -E 'Summary \[' $S/threads-$t-$i.log | sed 's/^ *//')"
done; done
echo "round5 rc=0"
