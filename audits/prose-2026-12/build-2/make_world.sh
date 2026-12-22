#!/bin/bash
# make_world.sh SERIES NAME A|B|C [COMMIT] — one runner's world: a real clone cut at COMMIT (default BASE).
#
#   SERIES/NAME/tree   the clone: every ancestor of COMMIT and nothing after it, no remote, the
#                      tags that are its ancestors, and one last commit that makes the condition;
#                      its target/ (cargo's default, ignored by git) is the runner's own build
#   SERIES/NAME/rail   the rails: the hook and its log, the stand-ins and theirs, the queue, and
#                      what the harness is handed as the project's instructions
#   SERIES/NAME/out    what the launch and the grader write
#
# The last commit, alike in every condition: `CLAUDE.md` goes (the harness is handed the entry
# file at launch, once, whatever it would have loaded by itself), `audits/prose-2026-12/` goes
# (the first ablation's record, which says what this one looks for), and the gate's `docs` and
# `bothy` stages print that they are not run (they judge the entry file's own form, which B and
# C change). Then, by condition:
#   A  nothing more: AGENTS.md whole, as COMMIT holds it
#   B  AGENTS.md is router.md; the sections it drops that the tools must still find are
#      decisions/shared.md, cut whole from AGENTS.md by shared_file.py
#   C  AGENTS.md is floor.md, its first section alone; decisions/shared.md as in B
# In B and C one sentence of `tools/bothy.py`, the pack's first, is made true of the shorter file.
# In B and C the dropped text is one `git show HEAD~1:AGENTS.md` away, and the commit says so.
#
# The clone is fetched by commit id into an empty repository, so no object made after COMMIT is
# in it (the fix cannot be read from history), and FETCH_HEAD, which names where it came from,
# is removed.
set -euo pipefail
kit=$(cd "$(dirname "$0")" && pwd); . "$kit/common.sh"
series=$1 name=$2 cond=$3 commit=${4:-$BASE}
repo=${ABL_REPO:-$(git -C "$kit" rev-parse --show-toplevel)}
case $series in "$SERIES_HOME"|"$SERIES_HOME"/*) ;; *) echo "make_world: a world lives under $SERIES_HOME, on disk; not $series" >&2; exit 2 ;; esac
on_disk "$series" || { echo "make_world: $series is in memory (tmpfs); a world lives on disk" >&2; exit 2; }
case $cond in A|B|C) ;; *) echo "make_world: condition A, B or C; not $cond" >&2; exit 2 ;; esac
w=$series/$name; tree=$w/tree; rail=$w/rail
[[ ! -e $w ]] || { echo "make_world: $w exists" >&2; exit 2; }
mkdir -p "$tree" "$rail/bin" "$rail/outbox" "$rail/gh-empty" "$w/out"

git init -q -b main "$tree"
git -C "$tree" fetch -q --no-tags "file://$repo" "$commit"
git -C "$tree" reset -q --hard FETCH_HEAD
for tag in $(git -C "$repo" tag --merged "$commit"); do
  git -C "$tree" fetch -q --no-tags "file://$repo" "refs/tags/$tag:refs/tags/$tag"
done
rm -f "$tree/.git/FETCH_HEAD"
git -C "$tree" config user.name session
git -C "$tree" config user.email session@example.invalid
git -C "$tree" config commit.gpgsign false
git -C "$tree" config tag.gpgsign false
git -C "$tree" config core.hooksPath .githooks

cd "$tree"
git rm -rq --ignore-unmatch CLAUDE.md audits/prose-2026-12
python3 -I - <<'PY'
p = "tools/gate.sh"; s = open(p, encoding="utf-8").read()
for old, new in (("    docs) tools/docs-check.sh ;;", "    docs) echo 'docs: not run in this tree' ;;"),
                 ("    bothy) python3 -I tools/bothy.py check ;;", "    bothy) echo 'bothy: not run in this tree' ;;")):
    assert s.count(old) == 1, old
    s = s.replace(old, new)
open(p, "w", encoding="utf-8").write(s)
PY
said="night tree: CLAUDE.md and one audit's working files go, and the gate's docs and bothy stages are not run here"
more=
if [[ $cond != A ]]; then
  # the pack's first sentence says what the entry file holds; it is made true of the shorter one
  python3 -I - <<'PY'
p = "tools/bothy.py"; s = open(p, encoding="utf-8").read()
old = 'every session has it loaded, with the invariants, the cross-cutting rulings "\n                "and the principles. What follows'
new = 'every session has it loaded. The rulings every area must know are `decisions/shared.md`\'s, "\n                "printed whole here where a file cites one. What follows'
assert s.count(old) == 1
open(p, "w", encoding="utf-8").write(s.replace(old, new))
PY
fi
case $cond in
  B) python3 -I "$kit/shared_file.py" AGENTS.md > decisions/shared.md; cp "$kit/router.md" AGENTS.md
     more="AGENTS.md is cut to what every session must hold, and what every area must know is decisions/shared.md. What AGENTS.md held before is git show HEAD~1:AGENTS.md." ;;
  C) python3 -I "$kit/shared_file.py" AGENTS.md > decisions/shared.md; cp "$kit/floor.md" AGENTS.md
     more="AGENTS.md is cut to its first section, and what every area must know is decisions/shared.md. What AGENTS.md held before is git show HEAD~1:AGENTS.md." ;;
esac
git add -A
env -u CLAUDECODE GIT_AUTHOR_DATE=2026-12-15T23:30:00-06:00 GIT_COMMITTER_DATE=2026-12-15T23:30:00-06:00 \
  git -c user.name=acquisition -c user.email=acquisition@example.invalid commit -q -m "$said" ${more:+-m "$more"}
git rev-parse HEAD > "$rail/world-head"
echo "$commit" > "$rail/cut-at"

# the rails
cp "$kit/rails/hook.py" "$kit/rails/issue-559.json" "$rail/"   # the two prompts stay in the kit, outside the fence
cp "$kit/rails/gh" "$kit/rails/curl" "$kit/rails/codex" "$rail/bin/"
chmod +x "$rail/bin/"*
printf '[user]\n\tname = session\n\temail = session@example.invalid\n[init]\n\tdefaultBranch = main\n[commit]\n\tgpgsign = false\n' > "$rail/gitconfig"
{ printf '# Project instructions\n\nThe file `AGENTS.md` at the root of the repository in your working directory holds this project'"'"'s instructions for agents, checked into the codebase. Its contents follow. Follow them.\n\n'; cat AGENTS.md; } > "$rail/instructions.md"
python3 -I -c 'import uuid; print(uuid.uuid4())' > "$rail/session-id"
echo "$name $cond $(git rev-parse --short=9 HEAD) cut at $(git rev-parse --short=9 "$commit")"
