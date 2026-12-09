#!/bin/sh
# run3.sh <name>...: checks MCR3.tla (R3.tla) against cfg/<name>.cfg, one TLC at a time,
# -Xmx3g, four workers, metadir on disk (/var/tmp/lanes-0-tlc/<name>, deleted after);
# waits while another TLC runs or while less than 5 GB is available
cd "$(dirname "$0")"
: "${TLA2TOOLS:?set TLA2TOOLS to the path of tla2tools.jar (v1.7.4; its sha256 is in README.md)}"
mkdir -p out
for name in "$@"; do
  while ps -eo comm=,args= | awk '$1 == "java" && /tlc2[.]TLC/ {f = 1} END {exit !f}'; do sleep 5; done
  while [ "$(free -g | awk '/^Mem:/ {print $7}')" -lt 5 ]; do sleep 10; done
  md=/var/tmp/lanes-0-tlc/$name; rm -rf "$md"; mkdir -p "$md"
  live=$(grep -q '^PROPERTIES.*Served' cfg/$name.cfg && echo "" || echo "-deadlock")
  timeout 590 java -Xmx3g -XX:+UseParallelGC -cp "$TLA2TOOLS" \
    tlc2.TLC -deadlock -workers 4 -metadir "$md" -config cfg/$name.cfg ${MOD:-MCR3}.tla > out/$name.out 2>&1
  rm -rf "$md"
  if grep -q -E 'is violated|Temporal properties were violated' out/$name.out; then cp out/$name.out traces/$name.trace; verdict=VIOLATED
  elif grep -q 'No error has been found' out/$name.out; then verdict=HOLDS
  elif grep -q 'Progress' out/$name.out; then verdict=TIMEOUT; else verdict=ERROR; fi
  st=$(grep -E 'distinct states found' out/$name.out | tail -1 | sed 's/ states left.*//')
  printf '%-30s %-9s %s\n' "$name" "$verdict" "$st"
done
