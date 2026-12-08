import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Re-derive the case's brief-size counts from git, not from briefs.tsv: every file added under roadmap/briefs/ in
10c40dc2..2db7dc95 (git log --diff-filter=A, TEMPLATE/PROMPT left out), its size at the commit that added it
(git cat-file -s), and the Assisted-by trailer of that commit. Before = added before 2026-11-10 (author date);
after = from 2026-11-10. Run: python3 -I brief_sizes_check.py [E] > brief_sizes_check.txt"""
import subprocess, sys, re, collections
E = sys.argv[1] if len(sys.argv) > 1 else os.environ["ACQ_REPO"]
out = subprocess.run(["git", "-C", E, "log", "--reverse", "--diff-filter=A", "--name-only", "--format=@@%H %aI%x01%(trailers:key=Assisted-by,valueonly,separator=;)", "10c40dc2..2db7dc95", "--", "roadmap/briefs/"], capture_output=True, text=True).stdout
rows = []; cur = None
for line in out.splitlines():
    if line.startswith("@@"):
        a, model = line[2:].split("\x01"); h, d = a.split(); cur = (h, d[:10], model); continue
    if line.strip().startswith("roadmap/briefs/") and line.endswith(".md") and "TEMPLATE" not in line and "PROMPT" not in line:
        sz = int(subprocess.run(["git", "-C", E, "cat-file", "-s", f"{cur[0]}:{line.strip()}"], capture_output=True, text=True).stdout or 0)
        rows.append((cur[1], line.strip(), sz, "opus" if "Opus" in cur[2] else "fable" if "Fable" in cur[2] else "other"))
for lab, cond in (("before", lambda r: r[0] < "2026-11-10"), ("after", lambda r: r[0] >= "2026-11-10")):
    for m in ("all", "opus", "fable"):
        R = [r for r in rows if cond(r) and (m == "all" or r[3] == m)]
        if not R: continue
        print(f"{lab} {m}: n={len(R)} over 8000: {sum(r[2] > 8000 for r in R)}; 6000-8000: {sum(6000 <= r[2] <= 8000 for r in R)}; 7000-8000: {sum(7000 <= r[2] <= 8000 for r in R)}; median {sorted(r[2] for r in R)[len(R)//2]}")
