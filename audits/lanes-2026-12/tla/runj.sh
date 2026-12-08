#!/bin/sh
# runj.sh <name>...: as run.sh, for MCJ.tla (Join.tla)
cd "$(dirname "$0")"
: "${TLA2TOOLS:?set TLA2TOOLS to the path of tla2tools.jar (v1.7.4; its sha256 is in README.md)}"
mkdir -p out meta
for name in "$@"; do
  rm -rf meta/$name
  java -Xmx3g -XX:+UseParallelGC -cp "$TLA2TOOLS" \
    tlc2.TLC -deadlock -workers 2 -metadir meta/$name -config cfg/$name.cfg MCJ.tla > out/$name.out 2>&1
  if grep -q -E 'is violated' out/$name.out; then cp out/$name.out traces/$name.trace; verdict=VIOLATED
  elif grep -q 'No error has been found' out/$name.out; then verdict=HOLDS; else verdict=ERROR; fi
  st=$(grep -E 'distinct states found' out/$name.out | tail -1 | sed 's/ states left.*//')
  printf '%-28s %-9s %s\n' "$name" "$verdict" "$st"
done
