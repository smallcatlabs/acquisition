#!/bin/bash
cd .
for x in frontends:40:56 search:33:41 trade:18:20 pricing:25:28; do IFS=: read f a b <<<"$x"; for n in $(seq $a $b); do echo "## $f:$n $(sed -n ${n}p decisions/$f.md|cut -c1-70)"; git log -L $n,$n:decisions/$f.md --format='@@@%h %ad %s' --date=short 2>/dev/null | grep -E '^@@@|^[+]- |^-- ' | cut -c1-420; done; done
