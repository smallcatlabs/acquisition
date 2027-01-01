import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Draw a seeded half of the investigator's removal_events.tsv and print only the columns
that do not carry its classing (id, date, what, commits). python3 -I blind_half.py"""
import csv, random, os
D = os.path.dirname(os.path.abspath(__file__))
rows = list(csv.DictReader(open(os.path.join(D, "..", "removal_events.tsv")), delimiter="\t"))
rng = random.Random(7071)
pick = sorted(rng.sample([r["id"] for r in rows], len(rows) // 2))
with open(os.path.join(D, "blind_half_ids.txt"), "w") as f: f.write("\n".join(pick) + "\n")
for r in rows:
    if r["id"] in pick: print(r["id"], r["date"], r["commits"], "|", r["what_was_removed"], sep="\t")
