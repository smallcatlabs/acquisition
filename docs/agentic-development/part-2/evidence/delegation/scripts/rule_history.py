import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Track the text of the delegation rules across every commit in 10c40dc2..2db7dc95.
For AGENTS.md: the 'Rulings first' hard-rule bullet. For decisions/process.md: entries C170 C171 C172 C176 C179 C189 C203.
Prints each commit where a tracked text changed, with old and new text.
Run: python3 -I rule_history.py > rule_history.txt"""
import subprocess, re, sys
E = os.environ["ACQ_REPO"]
IDS = ["C170", "C171", "C172", "C176", "C179", "C189", "C203", "C173", "C175"]
def git(*a):
    return subprocess.run(["git", "-C", E, *a], capture_output=True, text=True).stdout
revs = git("rev-list", "--reverse", "--topo-order", "10c40dc2..2db7dc95", "--", "AGENTS.md", "decisions/process.md").split()
revs = ["10c40dc2"] + revs
def extract(rev):
    out = {}
    a = git("show", f"{rev}:AGENTS.md")
    m = re.search(r"^- \*\*Rulings first, findings after\.\*\*.*?(?=^- \*\*|^## )", a, re.S | re.M)
    out["AGENTS:rulings-first"] = re.sub(r"\s+", " ", m.group(0)).strip() if m else None
    p = git("show", f"{rev}:decisions/process.md")
    for i in IDS:
        for src, txt in (("process", p), ("AGENTS", a)):
            m = re.search(r"^- \*\*" + i + r" —.*$", txt, re.M)
            if m:
                out[f"{i}"] = m.group(0)
                break
        else:
            out[i] = None
    return out
prev = {}
for r in revs:
    cur = extract(r)
    meta = git("show", "-s", "--format=%h %ad %s", "--date=iso", r).strip()
    changed = [k for k in cur if cur.get(k) != prev.get(k)]
    if changed:
        print("=" * 100)
        print(meta)
        for k in changed:
            print(f"--- {k} BEFORE: {prev.get(k)}")
            print(f"+++ {k} AFTER:  {cur.get(k)}")
    prev = cur
