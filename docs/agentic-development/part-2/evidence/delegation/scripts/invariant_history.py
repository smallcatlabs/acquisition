import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""3e: every change to the '## Invariants' section of AGENTS.md in 10c40dc2..2db7dc95, with the commit, its date,
its trailer and the first lines of its message, and a unified diff of the section.
Run: python3 -I scripts/invariant_history.py > invariant_history.txt"""
import subprocess, re, difflib
E = os.environ["ACQ_REPO"]
def git(*a): return subprocess.run(["git", "-C", E, *a], capture_output=True, text=True).stdout
revs = ["10c40dc2"] + git("rev-list", "--reverse", "10c40dc2..2db7dc95", "--", "AGENTS.md").split()
def sec(r):
    t = git("show", f"{r}:AGENTS.md")
    m = re.search(r"^## Invariants\n(.*?)(?=^## )", t, re.S | re.M)
    return m.group(1) if m else ""
prev = sec(revs[0])
print("AT 10c40dc2:\n" + prev)
for r in revs[1:]:
    cur = sec(r)
    if cur != prev:
        print("=" * 90)
        print(git("show", "-s", "--format=%h %ad %an%n%B", "--date=iso", r).strip()[:1800])
        print("--- diff")
        print("\n".join(difflib.unified_diff(prev.splitlines(), cur.splitlines(), lineterm="", n=0)))
    prev = cur
