# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Breaker: per agent hour (rule A) and per owner hour, by ISO week, of (a) the investigator's CHOICE:session,
(b) every session-owned ask of any class, (c) all asks that are not go-aheads; from the investigator's full sheet,
and (a) also from my blind half. Scaled as the case does: sample share x week episodes / week hours.
Also by period (P1 to 11-10, P2 to 11-26 16:49Z, P3 after), with period episodes counted directly from
ask_episodes.json and period agent hours pro-rated from weekly hours by the share of the week's episodes.
Run: python3 -I rates.py"""
import csv, json, os, collections
h = os.path.dirname(os.path.abspath(__file__)); d = os.path.join(h, "..")
inv = {r["sid"]: r for r in csv.DictReader(open(os.path.join(d, "asks_sheet.tsv")), delimiter="\t")}
mine = {r["sid"]: r for r in csv.DictReader(open(os.path.join(h, "my_sheet.tsv")), delimiter="\t")}
samp = [json.loads(l) for l in open(os.path.join(d, "asks_sample.jsonl"))]
wk = {r["week"]: r for r in csv.DictReader(open(os.path.join(d, "asks_weekly.tsv")), delimiter="\t")}
eps = [e for e in json.load(open(os.path.join(d, "ask_episodes.json"))) if e["week"] >= "2026-W43"]
def period(t): return "P1" if t < "2026-11-10T04:00" else ("P2" if t < "2026-11-26T16:49" else "P3")
CS = lambda r: r["class"] == "CHOICE" and r["whose"] == "session"
SESS = lambda r: r["whose"] == "session"
NONGO = lambda r: r["class"] not in ("GO-START", "GO-COMMIT")
GO = lambda r: r["class"] in ("GO-START", "GO-COMMIT")
print("week\tn\tep\thA\towner_h\tCS_n\tCS/hA\tSESS_n\tSESS/hA\tGO/hA\tNONGO_n\tNONGO/hA\tCS/owner_h")
for w in sorted({e["week"] for e in samp}):
    s = [e for e in samp if e["week"] == w]; n = len(s)
    ep = int(wk[w]["episodes"]); A = float(wk[w]["active_h_A_union"]); O = float(wk[w]["owner_hours"])
    k = lambda f: sum(f(inv[e["sid"]]) for e in s)
    sc = ep / n
    print(f"{w}\t{n}\t{ep}\t{A}\t{O}\t{k(CS)}\t{k(CS)*sc/A:.2f}\t{k(SESS)}\t{k(SESS)*sc/A:.2f}\t{k(GO)*sc/A:.2f}\t{k(NONGO)}\t{k(NONGO)*sc/A:.2f}\t{k(CS)*sc/O:.2f}")
# period-level
wep = collections.Counter(e["week"] for e in eps)
pep = collections.Counter(period(e["ts"]) for e in eps)
pw = collections.defaultdict(collections.Counter)
for e in eps: pw[period(e["ts"])][e["week"]] += 1
pA = {p: sum(c / wep[w] * float(wk[w]["active_h_A_union"]) for w, c in pw[p].items()) for p in pw}
print("\nperiod\tepisodes\thA(prorated)\tep/hA")
for p in sorted(pep): print(f"{p}\t{pep[p]}\t{pA[p]:.1f}\t{pep[p]/pA[p]:.2f}")
print("\nBy period, from the sample: share and estimated count per agent hour (share x period ep/hA)")
for label, sheet, ids in [("investigator, all 260", inv, [e["sid"] for e in samp]),
                          ("investigator, my half", inv, list(mine)), ("mine, my half", mine, list(mine))]:
    print("--", label)
    for p in ["P1", "P2", "P3"]:
        s = [x for x in ids if period(next(e["ts"] for e in samp if e["sid"] == x)) == p]; n = len(s)
        rate = pep[p] / pA[p]
        for name, f in [("CHOICE:session", CS), ("any:session", SESS), ("GO-*", GO), ("non-GO", NONGO)]:
            c = sum(f(sheet[x]) for x in s)
            print(f"  {p} n={n} {name:15s} {c:3d} {c/n:5.0%}  ~{c/n*rate:.2f}/agent-hour")
