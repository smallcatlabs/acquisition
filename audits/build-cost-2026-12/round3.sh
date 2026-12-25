#!/bin/sh
S=/private/tmp/claude-502/s/899283786016/scratchpad
y() { python3 -I yardstick.py "$@"; }
y edit:store-src 6 $S/base r3:base $S/p9 r3:p9-debuginfo-off || exit 1
y edit:search-src 6 $S/base r3:base $S/p9 r3:p9-debuginfo-off || exit 1
y edit:search-test 6 $S/base r3:base $S/p9 r3:p9-debuginfo-off || exit 1
echo "round3 rc=0"
