import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Draw a seeded half (23) of the 46 P1 findings since 11-09 (all_p1_since_1109.tsv), before reading
the investigator's grades, and print their whole text from p1_fulltext.txt."""
import csv, random, re
R = os.path.join(EVIDENCE, "review")
rows = list(csv.DictReader(open(f"{R}/all_p1_since_1109.tsv"), delimiter="\t"))
random.seed(46)
pick = sorted(random.sample(range(len(rows)), 23))
txt = open(f"{R}/p1_fulltext.txt").read()
blocks = re.split(r"(?m)^======== ", txt)
by = {b.split(" ", 1)[0]: b for b in blocks if b.strip()}
with open(f"{R}/attack/p1_half.txt", "w") as f:
    for i in pick:
        fid = rows[i]["fid"]
        f.write("======== " + by.get(fid, fid + " MISSING\n"))
open(f"{R}/attack/p1_half_ids.txt", "w").write("\n".join(rows[i]["fid"] for i in pick) + "\n")
print(len(rows), len(pick))
