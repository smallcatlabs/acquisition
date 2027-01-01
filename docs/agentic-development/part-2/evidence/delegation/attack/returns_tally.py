import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Breaker: tally returns_sheet.tsv (hand classes of returns_read.txt). Run: python3 -I returns_tally.py"""
import csv, os, collections
h = os.path.dirname(os.path.abspath(__file__))
rows = list(csv.DictReader(open(os.path.join(h, "returns_sheet.tsv")), delimiter="\t"))
for label, sel in [("all", rows), ("grant", [r for r in rows if r["grant"] == "1"]), ("other (seeded 40)", [r for r in rows if r["grant"] == "0"])]:
    n = len(sel); c = collections.Counter(r["primary"] for r in sel)
    d = collections.Counter(r["depth"] for r in sel if r["primary"] == "SUMMARY")
    print(f"{label}: n={n} " + "  ".join(f"{k} {v} ({v/n:.0%})" for k, v in sorted(c.items())),
          f"| summary bare/typed {d['bare']}/{d['typed']} | outside flag {sum(r['outside']=='1' for r in sel)} | asks in first 4 {sum(r['ask_in_first4']=='1' for r in sel)}")
