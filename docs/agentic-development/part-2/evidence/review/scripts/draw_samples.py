import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Draw every sample before reading any of it.
 - 4c: 100 findings marked P0/P1/P2 in build or fix answers (seed 4003).
 - 4b: 30 later-round (round >= 2) P-tagged findings in build or fix answers (seed 4002).
 - 4g: every P1 in an answer added on or after 2026-11-09 (no sampling).
Each finding gets a stable id: <review file stem>#<ordinal of the finding inside its file in findings.tsv order>."""
import csv, random, collections
S = WORK
R = {r["path"]: r for r in csv.DictReader(open(f"{SHARED}/steps/reviews.tsv"), delimiter="\t")}
F = list(csv.DictReader(open(f"{SHARED}/steps/findings.tsv"), delimiter="\t"))
ordc = collections.Counter()
for f in F:
    ordc[f["review_path"]] += 1
    f["fid"] = f["review_path"].split("/")[-1][:-3] + "#" + str(ordc[f["review_path"]])
    f["added_date"] = R[f["review_path"]]["added_date"]
    f["named_commit"] = R[f["review_path"]]["named_commit"]
cols = ["fid", "review_path", "key", "round", "reviews", "priority", "added_date", "named_commit", "cited_path_line", "path_class"]
def dump(name, rows):
    with open(f"{EVIDENCE}/review/{name}", "w") as fh:
        fh.write("\t".join(cols) + "\n")
        for f in rows:
            fh.write("\t".join(f[c] for c in cols) + "\n")
pop_c = sorted([f for f in F if f["priority"] in ("P0", "P1", "P2") and f["reviews"] in ("build", "fixes")], key=lambda f: f["fid"])
random.seed(4003); s_c = random.sample(pop_c, 100)
dump("sample_4c.tsv", s_c)
pop_b = sorted([f for f in F if f["priority"] in ("P0", "P1", "P2", "P3") and f["reviews"] in ("build", "fixes") and int(f["round"] or 0) >= 2], key=lambda f: f["fid"])
random.seed(4002); s_b = random.sample(pop_b, 30)
dump("sample_4b.tsv", s_b)
pop_g = sorted([f for f in F if f["priority"] in ("P0", "P1") and f["added_date"] >= "2026-11-09"], key=lambda f: (f["added_date"], f["fid"]))
dump("all_p1_since_1109.tsv", pop_g)
print("4c population", len(pop_c), "4b population", len(pop_b), "4g", len(pop_g))
