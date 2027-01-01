import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Seeded, size-weighted sample of commits in 10c40dc2..2db7dc95 that remove product or test lines.
Weight = rem_product + rem_tests (from evidence/git/commits.tsv). Sampling without replacement
(Efraimidis-Spirakis keys, seed 20261207). Also prints the frame's totals.
python3 -I removal_sample.py [N]"""
import csv, random, sys, os
G = os.path.join(SHARED, "git/commits.tsv")
D = os.path.dirname(os.path.abspath(__file__))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 24
rows = [r for r in csv.DictReader(open(G), delimiter="\t")]
fr = []
for r in rows:
    w = int(r["rem_product"]) + int(r["rem_tests"])
    if w > 0: fr.append((r, w))
tot = sum(w for _, w in fr)
addt = sum(int(r["add_product"]) + int(r["add_tests"]) for r, _ in fr)
print(f"frame commits {len(fr)}; product+test lines removed {tot}; added in same commits {addt}")
print("rem_product total", sum(int(r['rem_product']) for r,_ in fr), "rem_tests total", sum(int(r['rem_tests']) for r,_ in fr))
rng = random.Random(20261207)
keyed = sorted(fr, key=lambda x: rng.random() ** (1.0 / x[1]), reverse=True)[:N]
with open(os.path.join(D, "removal_sample.tsv"), "w") as f:
    f.write("hash\tdate\trem_pt\tadd_pt\tsubject\n")
    for r, w in sorted(keyed, key=lambda x: x[0]["author_date"]):
        a = int(r["add_product"]) + int(r["add_tests"])
        f.write(f"{r['hash'][:8]}\t{r['author_date'][:16]}\t{w}\t{a}\t{r['subject'][:150]}\n")
print("sampled lines", sum(w for _, w in keyed), "share of frame", round(sum(w for _, w in keyed)/tot, 3))
print(open(os.path.join(D, "removal_sample.tsv")).read())
