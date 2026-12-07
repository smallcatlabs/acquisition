#!/usr/bin/env python3
"""road — writes and checks `roadmap/README.md`, the order of what is next.

    python3 -I tools/road.py          write the file: the head below, then each open issue of the file's order with its title
    python3 -I tools/road.py check    exit 1 unless the file is the head and its issue lines alone; asks no network

The order of the issue lines is the one thing the file holds of its own
(C180, the road's order). To add an issue, write `- #<n>` on a line at
its place; to reorder, move lines; then write. A write asks GitHub,
through `gh`, for the open issues, gives each line its issue's title
and drops a line whose issue is not open, saying which. A title is
GitHub's: one changed by hand here is written over.

Nothing else is written there. What an item needs said (what it waits
on, what it is designed with, what is left of it) is said in its
issue, which closes and takes its text with it. `check`, which
`tools/docs-check.sh` runs, refuses any other line.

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

What is next, in order. A session takes the first issue below whose
waits, which the issue's own text names, are met (C180, the road's
order, in `decisions/process.md`). `tools/road.py` writes this file,
and nothing else is written here: what an item needs said is said in
its issue.

- What was done: `git log --grep='^Step: '`.
- What only the owner can do: his decisions,
  `gh issue list --label trigger:ruling`, and his runs,
  `gh issue list --label trigger:live`.

The goal is the owner's: a faster, simpler, better Acquisition that is
agent-friendly and agent-forward.

## Next

"""
ITEM = re.compile(r"- #([1-9][0-9]*)(?: \S.*)?")
# `gh issue list` stops at its limit without a word, so a full page is
# read as a list cut short.
LIMIT = 1000


def faults(text):
    """What `text` holds that the road may not, one line each."""
    if not text.startswith(HEAD):
        return ["ROAD    the head is not the one `tools/road.py` writes: run it, which writes the head again and keeps the order"]
    out, seen = [], set()
    first = HEAD.count("\n") + 1
    body = text[len(HEAD):]
    if body and not body.endswith("\n"):
        out.append(f"ROAD    line {first + body.count(chr(10))} does not end the file with a newline")
    for n, line in enumerate(body.splitlines(), first):
        m = ITEM.fullmatch(line)
        if not m:
            out.append(f"ROAD    line {n} is no issue line (`- #<n>`, then its title): the road holds an order of issues and no text of its own, so say this in the issue it is about")
        elif m.group(1) in seen:
            out.append(f"ROAD    line {n} names #{m.group(1)} a second time: an issue has one place in the order")
        else:
            seen.add(m.group(1))
    return out


def order(text):
    """The issue numbers of `text`, in the order of their lines, each once."""
    nums = []
    for line in text.splitlines():
        m = ITEM.fullmatch(line)
        if m and int(m.group(1)) not in nums:
            nums.append(int(m.group(1)))
    return nums


def main(argv):
    os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
    if argv not in ([], ["check"]):
        print(__doc__.split("\n\n")[1], file=sys.stderr)
        return 2
    text = open(ROAD, encoding="utf-8").read()
    if argv:
        bad = faults(text)
        print("\n".join(bad) if bad else f"ok      {'road':<18} {len(order(text))} issues in order, and no line of its own")
        return 1 if bad else 0
    asked = subprocess.run(["gh", "issue", "list", "--state", "open", "--limit", str(LIMIT), "--json", "number,title"],
                           capture_output=True, text=True)
    if asked.returncode != 0:
        print(f"road: GitHub was not asked, so nothing is written: {asked.stderr.strip()}", file=sys.stderr)
        return 1
    issues = json.loads(asked.stdout)
    if len(issues) >= LIMIT:
        print(f"road: {LIMIT} open issues or more, which is where the list is cut: nothing is written", file=sys.stderr)
        return 1
    # A title is one line of plain words here: a code span in the road
    # would put GitHub's text under the checks that read this tree's.
    titles = {i["number"]: " ".join(i["title"].replace("`", "").split()) for i in issues}
    nums = order(text)
    new = HEAD + "".join(f"- #{n} {titles[n]}".rstrip() + "\n" for n in nums if n in titles)
    bad = faults(new)
    if bad:
        print("\n".join(bad), file=sys.stderr)
        return 1
    with open(ROAD, "w", encoding="utf-8") as f:
        f.write(new)
    left = [f"#{n}" for n in nums if n not in titles]
    print(f"road: {len(nums) - len(left)} issues in order" + (f"; not open, and off the road: {', '.join(left)}" if left else ""))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
