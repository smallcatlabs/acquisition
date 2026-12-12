import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Tally my 4c pass against round, reviewer priority, and period."""
import csv, collections
S = os.path.join(EVIDENCE, "review")
M = {r["item"]: r for r in csv.DictReader(open(f"{S}/my_pass_4c.tsv"), delimiter="\t")}
K = {r["item"]: r for r in csv.DictReader(open(f"{S}/classing_key_4c.tsv"), delimiter="\t")}
Sm = {r["fid"]: r for r in csv.DictReader(open(f"{S}/sample_4c.tsv"), delimiter="\t")}
def grp(it):
    c = M[it]["class"]
    if c in ("GGG", "DATA", "CONV", "AGENT"): return "player/agent/GGG"
    return c
tab = collections.defaultdict(collections.Counter)
for it in M:
    s = Sm[K[it]["fid"]]
    rnd = "round1" if s["round"] == "1" else "later"
    per = "<11-09" if s["added_date"] < "2026-11-09" else ">=11-09"
    for k in (("all",), (rnd,), (per,), (K[it]["reviewer_priority"],), (s["path_class"] or "no path",)):
        tab[k][grp(it)] += 1
        tab[k]["n"] += 1
        tab[k]["user_likely"] += grp(it) == "player/agent/GGG" and M[it]["likely"] == "LIKELY"
        tab[k]["data_or_ggg"] += M[it]["class"] in ("DATA", "GGG")
for k, v in tab.items():
    print(k[0], dict(v))
