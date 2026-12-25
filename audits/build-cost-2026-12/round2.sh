#!/bin/sh
set -e
S=/private/tmp/claude-502/s/899283786016/scratchpad
cd "$(dirname "$0")"
y() { python3 -I yardstick.py "$@"; }
y edit:search-test 6 $S/base r2:base $S/p7 r2:p7-unpacked $S/p8 r2:p8-search-tests-pkg
y edit:cli-test 6 $S/base r2:base $S/p3 r2:p3-cli-opt0 $S/p7 r2:p7-unpacked
y edit:store-src 6 $S/base r2:base $S/bd r2:bd-default-targets $S/p1 r2:p1-lib-test-false $S/p3 r2:p3-cli-opt0 $S/p7 r2:p7-unpacked
y edit:search-src 6 $S/base r2:base $S/p1 r2:p1-lib-test-false $S/p7 r2:p7-unpacked $S/p8 r2:p8-search-tests-pkg
y run 4 $S/base r2:base $S/p3 r2:p3-cli-opt0 $S/p5 r2:p5-divisor $S/p8 r2:p8-search-tests-pkg
y cold4 3 $S/base r2:base $S/bd r2:bd-default-targets $S/p1 r2:p1-lib-test-false $S/p3 r2:p3-cli-opt0 $S/p8 r2:p8-search-tests-pkg
