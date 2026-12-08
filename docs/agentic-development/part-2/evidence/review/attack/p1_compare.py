import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Compare the breaker's blind grades of 23 seeded P1 findings with the investigator's
(p1_graded.tsv). Investigator: holds / contrived / not-P1. Breaker: holds Y / BORDER / N, and
literal (does the text describe an invariant breach, data loss or wrong answer, likelihood aside)."""
import csv, collections
R = os.path.join(EVIDENCE, "review")
inv = {r["fid"]: r for r in csv.DictReader(open(f"{R}/p1_graded.tsv"), delimiter="\t")}
brk = {r["fid"]: r for r in csv.DictReader(open(f"{R}/attack/breaker_p1_grades.tsv"), delimiter="\t")}
print("investigator overall:", collections.Counter(r["verdict"] for r in inv.values()))
t = collections.Counter(); agree = 0
for f, b in brk.items():
    i = inv[f]["verdict"]
    bh = {"Y": "holds", "N": "not", "BORDER": "border"}[b["holds"]]
    ih = "holds" if i == "holds" else "not"
    t[(ih, bh)] += 1
    if (ih == "holds") == (bh == "holds"): agree += 1
    flag = "" if (ih == "holds") == (bh == "holds") else "  <-- differ"
    print(f"{f:40} inv={i:10} brk={b['holds']:6} lit={b['literal']:5} {b['practice']:9}{flag}")
print(dict(t)); print(f"agree on holds/not: {agree}/{len(brk)}")
print("breaker literal Y:", sum(b["literal"] == "Y" for b in brk.values()), "of", len(brk))
print("investigator 'holds' in breaker's half:", sum(inv[f]["verdict"] == "holds" for f in brk))
