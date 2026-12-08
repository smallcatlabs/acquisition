import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""How much of the hand classing does the cited path alone predict? Rule: a finding whose cited path is
product source is USER, anything else (test, tool, document, other, none) is NOT. Agreement with each
reader's coarse split, on the 100 items."""
import csv
R = os.path.join(EVIDENCE, "review")
def load(p): return {r["item"]: r for r in csv.DictReader(open(p), delimiter="\t")}
key = load(f"{R}/classing_key_4c.tsv")
sm = {r["fid"]: r for r in csv.DictReader(open(f"{R}/sample_4c.tsv"), delimiter="\t")}
USER = {"GGG", "DATA", "CONV", "AGENT"}
rule = {i: ("USER" if sm[key[i]["fid"]]["path_class"] == "product source" else "NOT") for i in key}
import collections
print("path classes:", collections.Counter(sm[key[i]["fid"]]["path_class"] or "none" for i in key))
for name, p in (("inv", "my_pass_4c.tsv"), ("sonnet", "classers/sonnet.tsv"), ("codex", "classers/codex.tsv"), ("brk", "attack/breaker_marks_4c.tsv")):
    r = load(f"{R}/{p}")
    a = sum(rule[i] == ("USER" if r[i]["class"].strip().upper() in USER else "NOT") for i in r)
    print(f"  path rule vs {name:6}: {a}/{len(r)} ({a/len(r):.0%})")
