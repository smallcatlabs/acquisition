#!/bin/bash
# first commit whose diff holds a phrase of the gap, for gaps filed as issues on 2026-10-22 or closed since
cd .
f() { printf '%s | %s\n' "$1" "$(timeout 25 git log --reverse --format='%ad %h %s' --date=short -S"$1" -- '*.md' | head -1 | cut -c1-120)"; }
for p in 'uery by example' 'ulk-exchange' 'urrency history' 'atch pricing' 'variant as a derived' 'one explain over every' 'lternatives for a node' 'ame to id resolution' 'ame→id' 'price plan' 'PoE2 currenc' 'store prune' 'lazy spawn' 'elevated' 'change cursor' 'never fetched beside' 'not_logged_in' 'legacy import' 'Remove-only' 'copies an item' 'alternate art' 'Alternate Art' 'empty bodies' 'notariz' 'suggest-a-price' 'POESESSID' ; do f "$p"; done
