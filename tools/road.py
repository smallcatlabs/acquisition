#!/usr/bin/env python3
"""road — prints and checks `roadmap/README.md`, the order of what is next.

    python3 -I tools/road.py          print the road: each issue of the order with its title and labels, asked of GitHub
    python3 -I tools/road.py check    exit 1 unless the file is the head below and issue lines alone; asks no network

The file holds a fixed head and one line for each issue, `- #<n>`, in
order, and nothing else (C180, the road's order). To add an issue,
write its line at its place; to reorder, move lines; a close deletes
the lines of the issues it closes. This script never writes the file.

What an item needs said (what it waits on, what it is designed with,
what is left of it) is said in its issue, which closes and takes its
text with it. A title is GitHub's and is read when the road is
printed: none is kept here, so no line has room for a note. `check`,
which `tools/docs-check.sh` runs, refuses any other line.

C214 (the road's prune; retired, its reason is this comment): while the
road was prose under a byte cap, a close wrote it whole and a second
commit of the same push, by an agent that had not written the close,
pruned it, because a line trimmed before its commit is in no record and
a closing session at the cap cut other sessions' standing lines to fit
its own. The road now holds no sentence to trim.
"""
import json
import os
import re
import subprocess
import sys

ROAD = "roadmap/README.md"
HEAD = """\
# The road

What is next, in order: one issue a line, by its number. A session
takes the first whose waits, which the issue's own text names, are met
(C180, the road's order, in `decisions/process.md`). Nothing else is
written here: what an item needs said is said in its issue.

- The road with its titles: `python3 -I tools/road.py`.
- What was done: `git log --grep='^Step: '`.
- What only the owner can do: his decisions,
  `gh issue list --label trigger:ruling`, and his runs,
  `gh issue list --label trigger:live`.

The goal is the owner's: a faster, simpler, better Acquisition that is
agent-friendly and agent-forward.

## Next

"""
ITEM = re.compile(r"- #([1-9][0-9]*)")
# `gh issue list` stops at its limit without a word, so a full page is
# read as a list cut short.
LIMIT = 1000


def read(text):
    """The road's issue numbers in order, and what it holds that it may not."""
    if not text.startswith(HEAD):
        head = HEAD.splitlines()
        mine = text.splitlines()
        at = next((n for n, (a, b) in enumerate(zip(head, mine), 1) if a != b), len(mine) + 1)
        return [], [f"ROAD    line {at} is not the head's: the head is the one `tools/road.py` holds, word for word, and the issue lines follow it"]
    nums, bad = [], []
    body = text[len(HEAD):]
    if body and not body.endswith("\n"):
        bad.append("ROAD    the last line does not end with a newline")
    for n, line in enumerate(body.splitlines(), HEAD.count("\n") + 1):
        m = ITEM.fullmatch(line)
        if not m:
            bad.append(f"ROAD    line {n} is no issue line (`- #<n>` and nothing more): the road holds an order of issues and no text of its own, so say this in the issue it is about")
        elif int(m.group(1)) in nums:
            bad.append(f"ROAD    line {n} names #{m.group(1)} a second time: an issue has one place in the order")
        else:
            nums.append(int(m.group(1)))
    return nums, bad


def main(argv):
    os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
    if argv not in ([], ["check"]):
        print(__doc__.split("\n\n")[1], file=sys.stderr)
        return 2
    nums, bad = read(open(ROAD, encoding="utf-8").read())
    if bad:
        print("\n".join(bad))
        return 1
    if argv:
        print(f"ok      {'road':<18} {len(nums)} issues in order, and no line of its own")
        return 0
    asked = subprocess.run(["gh", "issue", "list", "--state", "open", "--limit", str(LIMIT), "--json", "number,title,labels"],
                           capture_output=True, text=True)
    if asked.returncode != 0:
        print(f"road: GitHub did not answer, so here is the order alone: {asked.stderr.strip()}", file=sys.stderr)
        print("\n".join(f"#{n}" for n in nums))
        return 1
    issues = json.loads(asked.stdout)
    if len(issues) >= LIMIT:
        print(f"road: {LIMIT} open issues or more, which is where GitHub's list is cut: an issue past it reads as not open", file=sys.stderr)
    by = {i["number"]: i for i in issues}
    for n in nums:
        if n in by:
            labels = ", ".join(l["name"] for l in by[n]["labels"])
            print(f"#{n:<5} {by[n]['title']}  [{labels}]")
        else:
            print(f"#{n:<5} is not open in the repository `gh` asked: if it is closed, delete its line")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
