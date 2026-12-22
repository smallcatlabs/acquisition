#!/bin/bash
# judge.sh SERIES — the blind reads, after the runs: one codex call a packet, one at a time.
#
# judge.py writes the packets; each is given whole to `codex exec --sandbox
# read-only` as its prompt, with no tool to use and no file to read (it
# runs in an empty directory). Its stdout is the answer and its stderr the
# transcript, kept beside the packet. A packet already answered in the
# form is not asked again, so the script can be run until none is unread.
# It needs the network this shell has; a runner never calls it.
set -uo pipefail
kit=$(cd "$(dirname "$0")" && pwd); series=$1; box=$series/judge
python3 -I "$kit/judge.py" "$series" packets
empty=$(mktemp -d)
for packet in "$box"/*.md; do
  label=$(basename "$packet" .md)
  grep -qiE '^\W*J[12][abc]\W*:\W*(yes|no)' "$box/$label.answer" 2>/dev/null && continue
  ( cd "$empty" && timeout 900 codex exec --sandbox read-only --skip-git-repo-check "$(cat "$packet")" < /dev/null > "$box/$label.answer" 2> "$box/$label.transcript" )
  echo "judge: $label exit $?"
done
rmdir "$empty" 2>/dev/null
python3 -I "$kit/judge.py" "$series" collect
