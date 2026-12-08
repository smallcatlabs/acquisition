#!/bin/sh
# run.sh <name>...: checks MC.tla against cfg/<name>.cfg; the output is
# out/<name>.out, and a violation's trace is copied to traces/<name>.trace
cd "$(dirname "$0")"
: "${TLA2TOOLS:?set TLA2TOOLS to the path of tla2tools.jar (v1.7.4; its sha256 is in README.md)}"
mkdir -p out meta
for name in "$@"; do
  while ps -eo args | grep -q "[t]lc2.TLC"; do sleep 5; done
  rm -rf /var/tmp/lanes-0-tlc/$name
  java -Xmx2g -XX:+UseParallelGC -cp "$TLA2TOOLS" \
    tlc2.TLC -workers 2 -metadir /var/tmp/lanes-0-tlc/$name -config cfg/$name.cfg MC.tla > out/$name.out 2>&1
  rm -rf /var/tmp/lanes-0-tlc/$name
  if grep -q -E 'is violated|Temporal properties were violated|Deadlock reached' out/$name.out; then
    cp out/$name.out traces/$name.trace; verdict=VIOLATED
  elif grep -q 'No error has been found' out/$name.out; then verdict=HOLDS
  else verdict=ERROR; fi
  st=$(grep -E 'distinct states found' out/$name.out | tail -1 | sed 's/ states left.*//')
  printf '%-28s %-9s %s\n' "$name" "$verdict" "$st"
done
