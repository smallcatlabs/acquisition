# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Breaker: compare my blind classes (my_sheet.tsv) with the investigator's (../asks_sheet.tsv) on the seeded half.
Reports agreement on class, on whose, and on the headline cell CHOICE:session, by period.
Run: python3 -I compare.py"""
import csv, json, os, collections
h = os.path.dirname(os.path.abspath(__file__))
mine = {r["sid"]: r for r in csv.DictReader(open(os.path.join(h, "my_sheet.tsv")), delimiter="\t")}
inv = {r["sid"]: r for r in csv.DictReader(open(os.path.join(h, "..", "asks_sheet.tsv")), delimiter="\t")}
ts = {json.loads(l)["sid"]: json.loads(l)["ts"] for l in open(os.path.join(h, "..", "asks_sample.jsonl"))}
def period(t): return "P1" if t < "2026-11-10T04:00" else ("P2" if t < "2026-11-26T16:49" else "P3")
n = len(mine); agree_c = sum(mine[s]["class"] == inv[s]["class"] for s in mine)
agree_w = sum(mine[s]["whose"] == inv[s]["whose"] for s in mine)
agree_both = sum(mine[s]["class"] == inv[s]["class"] and mine[s]["whose"] == inv[s]["whose"] for s in mine)
print(f"n={n} class agree {agree_c} ({agree_c/n:.0%}); whose agree {agree_w} ({agree_w/n:.0%}); both {agree_both} ({agree_both/n:.0%})")
# Cohen's kappa on class
cm = collections.Counter(m["class"] for m in mine.values()); ci = collections.Counter(inv[s]["class"] for s in mine)
pe = sum(cm[c]*ci[c] for c in set(cm)|set(ci)) / n**2; po = agree_c/n
print(f"kappa(class) = {(po-pe)/(1-pe):.2f}")
cs = lambda r: r["class"] == "CHOICE" and r["whose"] == "session"
print("\nCHOICE:session by period, mine vs investigator (same items)")
for p in ["P1","P2","P3"]:
    ids = [s for s in mine if period(ts[s]) == p]
    a = sum(cs(mine[s]) for s in ids); b = sum(cs(inv[s]) for s in ids)
    both = sum(cs(mine[s]) and cs(inv[s]) for s in ids)
    print(f"{p} n={len(ids)} mine {a} ({a/len(ids):.0%}) inv {b} ({b/len(ids):.0%}) both {both}")
print("\nConfusion (mine -> investigator), class")
conf = collections.Counter((mine[s]["class"], inv[s]["class"]) for s in mine)
for k, v in sorted(conf.items()): print(k, v)
print("\nDisagreements on CHOICE:session")
for s in sorted(mine):
    if cs(mine[s]) != cs(inv[s]):
        print(s, ts[s][:16], "mine", mine[s]["class"]+":"+mine[s]["whose"], "| inv", inv[s]["class"]+":"+inv[s]["whose"], "|", inv[s]["reason"])
print("\nAll class disagreements")
for s in sorted(mine):
    if mine[s]["class"] != inv[s]["class"]:
        print(s, ts[s][:16], mine[s]["class"], "->", inv[s]["class"], "|", inv[s]["reason"])
