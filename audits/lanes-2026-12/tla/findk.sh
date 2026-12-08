#!/bin/sh
# findk.sh <prefix>...: runs <prefix>_K0, K1, ... until one holds (or K6)
cd "$(dirname "$0")"
: "${TLA2TOOLS:?set TLA2TOOLS to the path of tla2tools.jar (v1.7.4; its sha256 is in README.md)}"
mkdir -p out meta
for p in "$@"; do
  for K in 0 1 2 3 4 5 6; do
    [ -f cfg/${p}_K$K.cfg ] || break
    r=$(./runr.sh ${p}_K$K); echo "$r"
    case "$r" in *HOLDS*|*TIMEOUT*|*ERROR*) break;; esac
  done
done
