#!/bin/bash
# per gate log: suite wall, the three slowest tests, the rehearsal's time
cd ./runs
for f in $(grep -lE 'Summary \[' -r overnight-2026-12-21 build-queue-2026-12-22 gate sitting-582 2>/dev/null); do
 s=$(grep -hoE 'Summary \[ *[0-9.]+s\] [0-9]+ tests' $f | tail -1); [ -z "$s" ] && continue
 n=$(grep -oE '[0-9]+ tests' <<<"$s" | cut -d' ' -f1); [ "$n" -lt 2000 ] && continue
 echo "$(date -r $f +%F_%H:%M) $f | $s | $(grep -E '^ +PASS \[' $f | sed -E 's/ +PASS \[ *([0-9.]+)s\] \([^)]*\) [^ ]+ (.*)/\1 \2/' | sort -nr | head -3 | cut -c1-60 | tr '\n' ';') | rehearsal $(grep -hoE 'PASS \[ *[0-9.]+s\].*a_new_league_starts' $f | grep -oE '[0-9.]+s' | head -1)"
done | sort
