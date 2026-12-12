import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Recompute 1d's archive share with reads_hand.tsv: a call counts as archive if any brief/review/audit path it
names is hand-classed `other`. Run: python3 -I reads_hand_share.py"""
import csv, os, collections
D = os.path.dirname(os.path.abspath(__file__))
hand = {(r["session"], r["path"]): r["hand_class"] for r in csv.DictReader(open(os.path.join(D, "reads_hand.tsv")), delimiter="\t")}
tot = collections.Counter(); arc = collections.Counter(); tc = collections.Counter(); ac = collections.Counter()
for r in csv.DictReader(open(os.path.join(D, "reads_calls.tsv")), delimiter="\t"):
    s = r["session"]; n = int(r["result_chars"]); tot[s] += 1; tc[s] += n
    if any(hand.get((s, p)) == "other" for p in r["archive_paths"].split()): arc[s] += 1; ac[s] += n
print("session\tread_calls\tother_archive_calls\tshare\tchars_share")
for s in sorted(tot): print(f"{s}\t{tot[s]}\t{arc[s]}\t{arc[s]/tot[s]:.3f}\t{ac[s]/tc[s]:.3f}")
T, A, TC, AC = sum(tot.values()), sum(arc.values()), sum(tc.values()), sum(ac.values())
print(f"S08\t{T}\t{A}\t{A/T:.3f}\t{AC/TC:.3f}")
x = [s for s in tot if s != "S03"]
print(f"S08 but the design session S03\t{sum(tot[s] for s in x)}\t{sum(arc[s] for s in x)}\t{sum(arc[s] for s in x)/sum(tot[s] for s in x):.3f}\t{sum(ac[s] for s in x)/sum(tc[s] for s in x):.3f}")
