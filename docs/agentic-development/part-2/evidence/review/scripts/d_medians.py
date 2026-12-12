import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Medians per unit from out_d_growth.tsv (product+test lines added and removed)."""
import csv, statistics
S = os.path.join(EVIDENCE, "review")
R = list(csv.DictReader(open(f"{S}/out_d_growth.tsv"), delimiter="\t"))
for name, g in (("builds", [r for r in R if r["round"] == "1"]), ("fixes", [r for r in R if r["round"] != "1"])):
    add = [int(r["p_add"]) + int(r["t_add"]) for r in g]; rem = [int(r["p_del"]) + int(r["t_del"]) for r in g]
    tshare = sum(int(r["t_add"]) for r in g) / max(1, sum(add))
    print(f"{name}: n={len(g)} median added {statistics.median(add)} median removed {statistics.median(rem)} tests share of added {tshare:.0%}")
