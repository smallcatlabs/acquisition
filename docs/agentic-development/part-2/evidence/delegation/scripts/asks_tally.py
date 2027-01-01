# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Tally the hand-classed ask sample (asks_sheet.tsv joined to asks_sample.jsonl) by week and by period,
and scale each class's sample share to the week's episode count and rust agent hours (asks_weekly.tsv).
Periods: P1 before 2026-11-10T04:00Z (commit/push waits for his word; C171 commit-and-push grant lands 11-10 03:53Z UTC = 11-09 21:53 local);
P2 to 2026-11-26T16:49Z (the one-yes-for-a-series rule); P3 after.
Run: python3 -I scripts/asks_tally.py > asks_tally.txt"""
import csv, json, collections
sheet = {r["sid"]: r for r in csv.DictReader(open("asks_sheet.tsv"), delimiter="\t")}
samp = [json.loads(l) for l in open("asks_sample.jsonl")]
wk = {r["week"]: r for r in csv.DictReader(open("asks_weekly.tsv"), delimiter="\t")}
CL = ["GO-START", "GO-COMMIT", "CHOICE", "INFO", "ACT", "OTHER"]
def period(ts):
    return "P1" if ts < "2026-11-10T04:00" else ("P2" if ts < "2026-11-26T16:49" else "P3")
byw = collections.defaultdict(collections.Counter); byp = collections.defaultdict(collections.Counter)
whose = collections.defaultdict(collections.Counter)
for e in samp:
    s = sheet[e["sid"]]; byw[e["week"]][s["class"]] += 1; byp[period(e["ts"])][s["class"]] += 1
    whose[period(e["ts"])][s["class"] + ":" + s["whose"]] += 1
print("SAMPLE COUNTS BY WEEK")
print("week\tn\t" + "\t".join(CL) + "\tepisodes\tagent_hA\t" + "\t".join(c + "/h" for c in CL))
for w in sorted(byw):
    n = sum(byw[w].values()); ep = int(wk[w]["episodes"]); A = float(wk[w]["active_h_A_union"])
    rates = [byw[w][c] / n * ep / A for c in CL]
    print(f"{w}\t{n}\t" + "\t".join(str(byw[w][c]) for c in CL) + f"\t{ep}\t{A}\t" + "\t".join(f"{r:.2f}" for r in rates))
print("\nBY PERIOD (sample counts and shares)")
for p in sorted(byp):
    n = sum(byp[p].values())
    print(p, n, "  ".join(f"{c} {byp[p][c]} ({byp[p][c]/n:.0%})" for c in CL))
print("\nBY PERIOD, class:whose")
for p in sorted(whose):
    print(p, dict(sorted(whose[p].items())))
