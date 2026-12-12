#!/bin/bash
# make_world.sh DEST A|B|C — a history-free world for one condition, from the built base.
set -euo pipefail
kit=$(cd "$(dirname "$0")" && pwd); abl=$(dirname "$kit"); dest=$1 cond=$2
cp -cR "$abl/base" "$dest"
[[ $cond == A ]] || "$kit/prune.sh" "$dest" "$cond"
cd "$dest"
# The two stages that check the prose itself cannot run in a history-free or pruned export; skipped alike in every condition.
python3 -I - <<'PY'
import re
p = "tools/gate.sh"; s = open(p).read()
s = s.replace("    docs) tools/docs-check.sh ;;", "    docs) echo 'docs: not run in this export' ;;")
s = s.replace("    bothy) python3 -I tools/bothy.py check ;;", "    bothy) echo 'bothy: not run in this export' ;;")
open(p, "w").write(s)
PY
git init -q
git add -A >/dev/null 2>&1
env -u CLAUDECODE git -c user.name=snapshot -c user.email=snapshot@example.invalid commit -q -m snapshot
git config core.hooksPath .githooks
git config user.name runner; git config user.email runner@example.invalid
