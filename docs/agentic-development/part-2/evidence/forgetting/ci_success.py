import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Median wall seconds of successful push/dispatch Gate runs on main, by ISO week (created_at, UTC).
python3 -I ci_success.py  -> prints table; input evidence/github/ci-runs.tsv"""
import csv, statistics, datetime, collections, os
P = os.path.join(SHARED, "github/ci-runs.tsv")
d = collections.defaultdict(list)
for r in csv.DictReader(open(P), delimiter="\t"):
    if r["conclusion"] != "success" or r["branch"] != "main" or not r["workflow"].startswith("Gate") or r["run_attempt"] != "1": continue
    y, w, _ = datetime.date.fromisoformat(r["created_at"][:10]).isocalendar()
    d[(f"{y}-W{w:02d}", r["workflow"])].append(int(r["duration_s"]))
print("week\tworkflow\tn\tmedian_s\tp25\tp75")
for k in sorted(d):
    v = sorted(d[k]); q = statistics.quantiles(v, n=4) if len(v) > 1 else [v[0]] * 3
    print(f"{k[0]}\t{k[1]}\t{len(v)}\t{statistics.median(v):.0f}\t{q[0]:.0f}\t{q[2]:.0f}")
