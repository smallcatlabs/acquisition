#!/bin/bash
# shows accepted gaps with the kept binaries (built at 1149a1881) in a mock world of this folder; stops its daemon at the end
cd .
G=runs/overnight-2026-12-22/secondlook/gaps
B=runs/overnight-2026-12-22/bin
W=$G/w; mkdir -p $W
in_world() { timeout 60 python3 -I tools/mock_world.py run $W -- "$@"; }
r() { echo; echo "\$ $*"; in_world "$B/$1" "${@:2}" 2>&1 | cut -c1-900 | head -${N:-14}; echo "[exit ${PIPESTATUS[0]}]"; }
r acq --account Typo characters --json
r acq daemon stop
