import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Draw 20 review answers (seed 404) to check the parser by hand."""
import csv, random, sys
S = WORK
rows = [r for r in csv.DictReader(open(f"{SHARED}/steps/reviews.tsv"), delimiter="\t") if r["kind"] == "answer"]
rows.sort(key=lambda r: r["path"])
random.seed(404)
pick = random.sample(rows, 20)
with open(f"{EVIDENCE}/review/parser_check_sample.tsv", "w") as f:
    f.write("path\treviews\tbytes\tP0\tP1\tP2\tP3\tuntagged\n")
    for r in pick:
        f.write("\t".join([r["path"], r["reviews"], r["bytes"], r["P0"], r["P1"], r["P2"], r["P3"], r["untagged"]]) + "\n")
print(len(rows))
