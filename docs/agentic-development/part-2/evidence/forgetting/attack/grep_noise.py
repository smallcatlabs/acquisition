import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Search noise: at the freeze, every line that names a ruling id (\bC[0-9]{1,3}\b) by `git grep`, split by where
it lies: the archive (roadmap/briefs, roadmap/reviews, audits/, HISTORY.md, RUN-LEDGER.md, SEAT-LEDGER.md),
the rulings and entry files (decisions/, AGENTS.md), and the rest (code, tests, tools, docs, search/).
Also the same at part one's commit. python3 -I grep_noise.py"""
import subprocess, collections, re
E = os.environ["ACQ_REPO"]
def where(p):
    if p.startswith(("roadmap/briefs/", "roadmap/reviews/", "audits/")) or p in ("HISTORY.md", "RUN-LEDGER.md", "SEAT-LEDGER.md"): return "archive"
    if p.startswith("decisions/") or p in ("AGENTS.md", "CLAUDE.md", "CONTEXT.md"): return "rulings+entry"
    return "rest"
for h in ("10c40dc2", "2db7dc95"):
    out = subprocess.run(["git", "-C", E, "grep", "-c", "-E", r"\bC[0-9]{1,3}\b", h], capture_output=True, text=True).stdout
    c = collections.Counter()
    for line in out.splitlines():
        _, p, n = line.split(":", 2); c[where(p)] += int(n)
    t = sum(c.values()); print(h, dict(c), "archive share", round(c["archive"] / t, 3))
