#!/bin/sh
S=/private/tmp/claude-502/s/899283786016/scratchpad
y() { python3 -I yardstick.py "$@"; }
y cold4 1 $S/m0 warm:m0 $S/m1 warm:m1 || exit 1
y edit:search-src 5 $S/m0 r6:main $S/m1 r6:lto-off || exit 1
y edit:store-src 5 $S/m0 r6:main $S/m1 r6:lto-off || exit 1
y edit:search-test 5 $S/m0 r6:main $S/m1 r6:lto-off || exit 1
y cold4 3 $S/m0 r6:main $S/m1 r6:lto-off || exit 1
y run 4 $S/m0 r6:main $S/m1 r6:lto-off || exit 1
echo "round6 rc=0"
