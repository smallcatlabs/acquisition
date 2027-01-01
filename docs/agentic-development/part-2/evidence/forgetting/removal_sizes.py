import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Sum, per removal event (removal_events.tsv), the lines removed in product+tests and in governance classes
(rulings, entry, road) over its listed commits, from evidence/git/commits.tsv; and a class tally.
python3 -I removal_sizes.py -> removal_sizes.tsv"""
import csv, os, collections
D = os.path.dirname(os.path.abspath(__file__)); G = os.path.join(SHARED, "git")
C = {r["hash"][:8]: r for r in csv.DictReader(open(os.path.join(G, "commits.tsv")), delimiter="\t")}
def grp(c):
    if c.startswith("owner unprompted"): return "owner unprompted"
    if c.startswith("self-study"): return "self-study proposal (owner ordered the look)"
    if c.startswith("owner answering"): return "owner answering a session"
    if c.startswith("session alone within"): return "session alone (inside an owner-ordered sweep)"
    if c.startswith("session alone"): return "session alone"
    return "session on a review finding (origin not traced)"
out = []; tally = collections.defaultdict(lambda: [0, 0, 0])
for e in csv.DictReader(open(os.path.join(D, "removal_events.tsv")), delimiter="\t"):
    pt = gv = 0
    for h in e["commits"].split():
        r = C.get(h[:8])
        if not r: continue
        pt += int(r["rem_product"]) + int(r["rem_tests"]); gv += int(r["rem_rulings"]) + int(r["rem_entry"]) + int(r["rem_road"])
    g = grp(e["class"]); out.append((e["id"], g, pt, gv)); t = tally[g]; t[0] += 1; t[1] += pt; t[2] += gv
with open(os.path.join(D, "removal_sizes.tsv"), "w") as f:
    f.write("id\tclass\tremoved_lines_product_tests\tremoved_lines_rulings_entry_road\n")
    for r in out: f.write("\t".join(map(str, r)) + "\n")
    f.write("\nclass\tevents\tremoved_lines_product_tests\tremoved_lines_rulings_entry_road\n")
    for g, t in sorted(tally.items(), key=lambda x: -x[1][0]): f.write(f"{g}\t{t[0]}\t{t[1]}\t{t[2]}\n")
print(open(os.path.join(D, "removal_sizes.tsv")).read())
