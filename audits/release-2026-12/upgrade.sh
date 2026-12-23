#!/usr/bin/env bash
# A store the last release wrote, opened by the next one, on the mock.
#   upgrade.sh <old archive's directory> <new archive's directory> <empty scratch directory>
# Prints what a person sees at each step. Judges two things and exits 1 where
# one fails: the new build reads every item the old one read, and its window opens
# on the old store first (#639).
set -euo pipefail
old=$1/acq; new=$2; mkdir -p "$3"; w=$(cd "$3" && pwd)
mock=$(cd "$(dirname "$0")/../.." && pwd)/tools/mock_world.py
within() { python3 -I "$mock" run "$w/$1" -- "${@:2}"; }
ids() { python3 -I -c 'import json,sys; print("\n".join(sorted(r["id"] for r in json.load(sys.stdin)["rows"])))'; }
trap 'within made "$old" daemon stop >/dev/null 2>&1 || true; within back "$old" daemon stop >/dev/null 2>&1 || true' EXIT

echo "== the old build: a login, a policy, applies until fresh, two prices"
within made python3 -I "$mock" login "$old" --user OldPlayer >/dev/null
within made "$old" policy set '{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","characters":"all","max_age_seconds":3600}}}}}'
for _ in 1 2 3; do within made "$old" refresh --apply 2>&1 | tail -n 1; done
within made "$old" price set tab/pc/dump exact 5 chaos | sed 1q
within made "$old" price set item/StashHoarder-helm exact 1 divine | sed 1q
within made "$old" search '' --limit 100 --json | ids >"$w/old.ids"
within made "$old" daemon stop | sed 1q
cp -a "$w/made" "$w/window"; cp -a "$w/made" "$w/read"

echo "== the new build, the window first"
code=0
timeout 5 python3 -I "$mock" run "$w/window" -- "$new/acq-desktop" --no-window || code=$?
[ "$code" = 124 ] && echo "the window was served until stopped" || echo "the window ended by itself, status $code"

echo "== the new build, a read first"
for verb in 'store status' 'price list' 'policy show'; do
    echo "\$ acq $verb"; within read env ACQ_NO_SPAWN=1 "$new/acq" $verb
done
within read env ACQ_NO_SPAWN=1 "$new/acq" search '' --limit 100 --json | ids >"$w/new.ids"

echo "== back to the old build, over the store the new one has read"
cp -a "$w/read" "$w/back"
for verb in 'store status' 'price list' 'policy show'; do
    echo "\$ acq $verb"; within back env ACQ_NO_SPAWN=1 "$old" $verb 2>&1 || true
done

echo "== judged"
bad=0
cmp "$w/old.ids" "$w/new.ids" && echo "items: the same $(wc -l <"$w/new.ids")" || bad=1
[ "$code" = 124 ] && echo "window: opens" || { echo "window: refuses the old store (#639)"; bad=1; }
exit $bad
