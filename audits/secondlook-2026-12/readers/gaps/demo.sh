#!/bin/bash
# shows accepted gaps with the kept binaries (built at 1149a1881) in a mock world of this folder; stops its daemon at the end
cd .
G=runs/overnight-2026-12-22/secondlook/gaps
B=runs/overnight-2026-12-22/bin
W=$G/w; mkdir -p $W
in_world() { timeout 60 python3 -I tools/mock_world.py run $W -- "$@"; }
r() { echo; echo "\$ $*"; in_world "$B/$1" "${@:2}" 2>&1 | cut -c1-900 | head -${N:-14}; echo "[exit ${PIPESTATUS[0]}]"; }
r acq accounts
r acq leagues
r acq daemon status
timeout 60 python3 -I tools/mock_world.py run $W -- python3 -I tools/mock_world.py login $B/acq --user NewPlayer 2>&1 | tail -4
r acq policy
r acq refresh --plan
r acq refresh --apply
r acq search life
r acq policy set '{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","characters":"all","max_age_seconds":3600}}}}}' --if-revision 0
r acq policy set '{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":{"type":"MapStash"},"characters":"all","max_age_seconds":3600}}}}}'
r acq refresh --apply
r acq refresh --apply
r acq refresh --plan
r acq tabs
N=30 r acq search 'life>=90'
r acq search 'pseudo.total_life>=1' --limit 3
r acq search --rebind x 'life'
r acq show 1 --basis x
r acq stashes --realm poe2 --league Standard
r acq search --trade 'https://www.pathofexile.com/trade2/search/poe2/Standard/abc'
r acq search --trade '{"query":{"status":{"option":"any"},"filters":{"misc_filters":{"filters":{"alternate_art":{"option":"true"}}}}},"sort":{"price":"asc"}}'
r acq price set 'tab:Maps' exact 1 chaos
r acq price set 'tab/pc/Maps' exact 1 chaos
r acq --account Typo tabs
r acq jobs
r acq daemon stop
r acq auth logout
r acq auth status
r acq diagnose
