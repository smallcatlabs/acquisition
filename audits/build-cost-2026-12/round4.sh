#!/bin/sh
S=/private/tmp/claude-502/s/899283786016/scratchpad
y() { python3 -I yardstick.py "$@"; }
y cold4 2 $S/base r2:base $S/p3 r2:p3-cli-opt0 || exit 1
echo "round4 rc=0"
