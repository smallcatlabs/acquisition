import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""The P2 claim split at 2026-11-09, the day the review prompt first defined P2 ('a fault a user or an
agent will meet'); before it, P marks were the reviewer's own convention. Per reader: BUILDER and
not-user among P2-marked items, before and after. Also agreement on LIKELY among user-class items."""
import csv, collections, itertools
R = os.path.join(EVIDENCE, "review")
def load(p): return {r["item"]: r for r in csv.DictReader(open(p), delimiter="\t")}
key = load(f"{R}/classing_key_4c.tsv")
sm = {r["fid"]: r for r in csv.DictReader(open(f"{R}/sample_4c.tsv"), delimiter="\t")}
rd = {"inv": load(f"{R}/my_pass_4c.tsv"), "sonnet": load(f"{R}/classers/sonnet.tsv"), "codex": load(f"{R}/classers/codex.tsv"), "brk": load(f"{R}/attack/breaker_marks_4c.tsv")}
USER = {"GGG", "DATA", "CONV", "AGENT"}
for name, r in rd.items():
    for per, test in (("before 11-09", lambda d: d < "2026-11-09"), ("from 11-09", lambda d: d >= "2026-11-09")):
        its = [i for i in r if key[i]["reviewer_priority"] == "P2" and test(sm[key[i]["fid"]]["added_date"])]
        b = sum(r[i]["class"].strip().upper() == "BUILDER" for i in its)
        nu = sum(r[i]["class"].strip().upper() not in USER for i in its)
        print(f"{name:6} {per:12} P2 n={len(its):3} BUILDER {b:3} ({b/max(1,len(its)):.0%})  not-user {nu:3}")
print("\nLIKELY agreement on items both readers class as user-facing")
for x, y in itertools.combinations(rd, 2):
    its = [i for i in set(rd[x]) & set(rd[y]) if rd[x][i]["class"].strip().upper() in USER and rd[y][i]["class"].strip().upper() in USER]
    a = sum((rd[x][i]["likely"].strip().upper() == "LIKELY") == (rd[y][i]["likely"].strip().upper() == "LIKELY") for i in its)
    print(f"  {x:6} vs {y:6} n={len(its):3} agree {a} ({a/max(1,len(its)):.0%})")
print("\nuser-class AND likely, of 100 (or 40):")
for name, r in rd.items():
    print(f"  {name:6} {sum(r[i]['class'].strip().upper() in USER and r[i]['likely'].strip().upper()=='LIKELY' for i in r)} of {len(r)}")
