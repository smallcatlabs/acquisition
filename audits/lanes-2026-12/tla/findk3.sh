#!/bin/sh
# findk3.sh <prefix>...: runs <prefix>_K0, K1, ... (run3.sh) until one holds (or K6)
cd "$(dirname "$0")"
for p in "$@"; do
  for K in 0 1 2 3 4 5 6; do
    [ -f cfg/${p}_K$K.cfg ] || break
    r=$(./run3.sh ${p}_K$K); echo "$r"
    case "$r" in *HOLDS*|*TIMEOUT*|*ERROR*) break;; esac
  done
done
