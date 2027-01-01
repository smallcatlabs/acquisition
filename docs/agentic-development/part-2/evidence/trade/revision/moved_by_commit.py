import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Reviser's check: lines the breaker's move rule (prose_rederive.py) drops, per commit, for W44, and the
three named commits. Same rule: product/test path classes, --no-renames -U0, stripped text > 3 chars,
multiset intersection of added and removed, counted on both sides. Run: python3 -I moved_by_commit.py [E]"""
import sys, subprocess, collections
sys.path.insert(0, os.path.join(SHARED, "git"))
import pathclass
E = sys.argv[1] if len(sys.argv) > 1 else os.environ["ACQ_REPO"]
def moved(h):
    out = subprocess.run(["git", "-C", E, "show", "--no-renames", "-U0", "--no-color", "--format=", h], capture_output=True).stdout
    a, r = collections.Counter(), collections.Counter(); na = nr = 0; cls = None
    for raw in out.split(b"\n"):
        if raw.startswith(b"diff --git "):
            cls = pathclass.classify(raw.decode(errors="replace").split(" b/", 1)[-1].strip()); continue
        if raw.startswith(b"+++") or raw.startswith(b"---"): continue
        if raw[:1] in (b"+", b"-") and cls in ("product", "tests"):
            t = raw[1:].strip()
            if raw[:1] == b"+": na += 1
            else: nr += 1
            if len(t) > 3: (a if raw[:1] == b"+" else r)[t] += 1
    return na, nr, 2 * sum((a & r).values())
tot = 0
for h in ["d9f33157", "55d15697", "e9b8c40e"]:
    na, nr, m = moved(h); tot += m
    print(h, "added", na, "removed", nr, "dropped as moved", m)
print("three commits together, dropped as moved:", tot)
