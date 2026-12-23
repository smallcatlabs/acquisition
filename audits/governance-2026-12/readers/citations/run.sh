#!/bin/sh
# How every table here was made, in order. S is the scratch folder the scripts name; run from the worktree's root.
S=/tmp/claude-1001/s/144213572588/scratchpad/readers/citations; D=audits/governance-2026-12/readers/citations
git log --since=2026-08-14 --date=iso-strict --format='%x01%H%x02%ad%x02%cd%x02%an%x02%P%x02%B%x03' > $S/msgs.txt
git log --since=2026-08-14 -p -U0 --no-color --no-ext-diff --format='%x01%H' -- . ':!*.json' ':!*.lock' ':!*.jsonl' ':!*.csv' ':!*.tsv' > $S/patches.txt
python3 -I tools/bothy.py list > $S/list.txt
# issues.json: gh issue list --state all --limit 1000 --json number,title,body,comments,labels,createdAt,closedAt,state
for w in gate-linux gate-windows breakers committer weekly release keyring-macos; do
  gh run list --workflow $w.yml --limit 1000 --json databaseId,headSha,conclusion,event,createdAt,headBranch,displayTitle > $S/ci-$w.yml.json; done
# failed runs, each read once with `gh run view <id> --json jobs` and `--log-failed`: cifail.tsv (helpers/fire*.py, logs.py)
for s in extract tree classify strong coding table pins invariants shapes holders silent; do python3 $D/$s.py; done
