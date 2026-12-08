import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""For each 4b sample finding: its whole text, the reviewed commit of this round (THIS) and of the
previous round (PREV), and the previous round's findings (first 200 chars each)."""
import csv, sys, collections
sys.path.insert(0, os.path.join(EVIDENCE, "review/scripts"))
from fulltext import full
S = WORK
R = [r for r in csv.DictReader(open(f"{SHARED}/steps/reviews.tsv"), delimiter="\t")
     if r["kind"] == "answer" and r["reviews"] in ("build", "fixes")]
F = list(csv.DictReader(open(f"{SHARED}/steps/findings.tsv"), delimiter="\t"))
by = collections.defaultdict(dict)
for r in R:
    by[r["key"]][int(r["round"])] = r
fin = collections.defaultdict(list)
for f in F:
    fin[f["review_path"]].append(f)
for s in csv.DictReader(open(f"{EVIDENCE}/review/sample_4b.tsv"), delimiter="\t"):
    rnd = int(s["round"]); prev = by[s["key"]].get(rnd - 1)
    print("=" * 10, s["fid"], s["priority"], "round", rnd, "THIS", s["named_commit"], "PREV", prev["named_commit"] if prev else "?", prev["path"] if prev else "")
    print(full(s["fid"], s["review_path"]))
    if prev:
        print("  -- previous round's findings:")
        for f in fin[prev["path"]]:
            print("   *", f["priority"], f["cited_path_line"], f["text_240"][:200].replace("\n", " "))
