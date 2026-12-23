#!/bin/bash
# shows accepted gaps with the kept binaries (built at 1149a1881) in a mock world of this folder; stops its daemon at the end
cd .
G=runs/overnight-2026-12-22/secondlook/gaps
B=runs/overnight-2026-12-22/bin
W=$G/w2; mkdir -p $W
in_world() { timeout 60 python3 -I tools/mock_world.py run $W -- "$@"; }
r() { echo; echo "\$ $*"; in_world "$B/$1" "${@:2}" 2>&1 | cut -c1-900 | head -${N:-14}; echo "[exit ${PIPESTATUS[0]}]"; }
login() { timeout 60 python3 -I tools/mock_world.py run $W -- python3 -I tools/mock_world.py login $B/acq --user $1 >/dev/null 2>&1; echo "[login $1: $?]"; }
login NewPlayer
echo '$ acq-desktop --no-window (signed in, nothing fetched)'
in_world $B/acq-desktop --no-window > $G/win.out 2>&1 & 
sleep 3; cat $G/win.out
A=$(grep -oE 'http://127[^ ]+' $G/win.out | head -1); echo "GET $A update"; curl -s "${A%/}/update" | cut -c1-900; echo
echo "POST /update (a click on Update, no league)"; curl -s -X POST -H "Origin: $(echo $A | grep -oE 'http://127[^/]+')" "${A%/}/update" | cut -c1-900; echo
pkill -P $! 2>/dev/null; 
r acq policy set '{"version":3,"realms":{"poe2":{"leagues":{"Standard":{"tabs":"all","characters":"all","max_age_seconds":3600}}}}}'
r acq policy set '{"version":3,"realms":{"poe2":{"leagues":{"Standard":{"characters":"all","max_age_seconds":3600}}}}}'
r acq refresh --apply
r acq refresh --apply
r acq search --realm poe2 --limit 2
r acq search --realm poe2 'category=weapon'
r acq search --rebind life:1
r acq tabs --realm poe2
login SecondPlayer
r acq tabs
echo '$ mcp leagues {}'
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"x","version":"1"}}}' '{"jsonrpc":"2.0","method":"notifications/initialized"}' '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"leagues","arguments":{}}}' > $G/mcp.in
ls $B
r acq daemon stop
r acq-desktop --help
