# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Breaker: tally my half classed against ONE fixed rule (the rule book at the freeze, fixed_rule.tsv),
by period, as shares and as estimated asks per agent hour (period episodes / pro-rated agent hours from rates.py).
Run: python3 -I fixed_rule_tally.py"""
import csv, json, collections, os
h = os.path.dirname(os.path.abspath(__file__))
f = {r["sid"]: r["whose_fixed"] for r in csv.DictReader(open(os.path.join(h, "fixed_rule.tsv")), delimiter="\t")}
ts = {json.loads(l)["sid"]: json.loads(l)["ts"] for l in open(os.path.join(h, "..", "asks_sample.jsonl"))}
rate = {"P1": 526/160.9, "P2": 228/61.4, "P3": 170/61.9}   # from rates.py
def period(t): return "P1" if t < "2026-11-10T04:00" else ("P2" if t < "2026-11-26T16:49" else "P3")
c = collections.defaultdict(collections.Counter)
for s, w in f.items(): c[period(ts[s])][w] += 1
for p in sorted(c):
    n = sum(c[p].values())
    print(p, n, "  ".join(f"{k} {v} ({v/n:.0%}, ~{v/n*rate[p]:.2f}/agent-h)" for k, v in sorted(c[p].items())))
