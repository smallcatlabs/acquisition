import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Draw the seeded sample of steps for the time split. Run: python3 -I sample_steps.py
After 9 November: steps.tsv (one row per close commit), 2 per ISO week of the close date (W46..W49), 1 in W50.
Before 9 November: units.tsv keys with at least one build review answer whose first answer is 2026-10-27..2026-11-08,
3 per ISO week (W44, W45). Seed 20261207. Output: sample_steps.tsv beside this folder."""
import csv, random, datetime as dt, os
S = WORK
OUT = os.path.join(EVIDENCE, "trade/sample_steps.tsv")
rng = random.Random(20261207)
def wk(d):
    y, w, _ = dt.date.fromisoformat(d).isocalendar(); return f"{y}-W{w:02d}"
steps = list(csv.DictReader(open(SHARED + "/steps/steps.tsv"), delimiter="\t"))
units = list(csv.DictReader(open(SHARED + "/steps/units.tsv"), delimiter="\t"))
rows = []
byw = {}
for s in steps:
    byw.setdefault(wk(s["close_date"]), []).append(s["step_id"])
for w in sorted(byw):
    pool = sorted(byw[w]); n = 1 if w == "2026-W50" else 2
    for k in rng.sample(pool, min(n, len(pool))):
        rows.append(("after", w, k, len(pool)))
byw = {}
for u in units:
    d = u["first_answer_date"]
    if d and "2026-10-27" <= d <= "2026-11-08" and int(u["n_build"] or 0) >= 1:
        byw.setdefault(wk(d), []).append(u["key"])
for w in sorted(byw):
    pool = sorted(byw[w])
    for k in rng.sample(pool, min(3, len(pool))):
        rows.append(("before", w, k, len(pool)))
with open(OUT, "w") as f:
    f.write("side\tweek\tkey\tpool_size\n")
    for r in rows: f.write("\t".join(map(str, r)) + "\n")
print(open(OUT).read())
