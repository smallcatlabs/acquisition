import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Seeded sample of the C++ app's merged pull requests, 2 per ISO week W46..W49 (merge week, UTC), by the
owner's login (Dependabot and other authors left out). Seed 20261207. python3 -I sample_qt.py -> sample_qt.tsv"""
import csv, random, datetime as dt
S = WORK
rng = random.Random(20261207)
rows = [r for r in csv.DictReader(open(SHARED + "/github/qt-prs.tsv"), delimiter="\t") if r["state"] == "merged" and r["author"] == "gerwaric"]
byw = {}
for r in rows:
    t = dt.datetime.fromisoformat(r["merged_at"].replace("Z", "+00:00"))
    y, w, _ = t.isocalendar(); k = f"{y}-W{w:02d}"
    if "2026-W46" <= k <= "2026-W49": byw.setdefault(k, []).append(r)
out = open(EVIDENCE + "/trade/sample_qt.tsv", "w")
out.write("week\tpool\tnumber\ttitle\tcreated_at\tmerged_at\tadditions\tdeletions\tfiles\thead\n")
for k in sorted(byw):
    pool = sorted(byw[k], key=lambda r: int(r["number"]))
    for r in rng.sample(pool, 2):
        out.write("\t".join([k, str(len(pool)), r["number"], r["title"], r["created_at"], r["merged_at"], r["additions"], r["deletions"], r["files_changed"], r["head"]]) + "\n")
out.close(); print(open(EVIDENCE + "/trade/sample_qt.tsv").read())
