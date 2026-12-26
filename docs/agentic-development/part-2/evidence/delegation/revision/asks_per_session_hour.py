# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Reviser: ask episodes per hour of agent work counted per session (rule A summed over top-level Rust sessions,
concurrent sessions adding up), beside the case's per occupied hour (rule A union). Inputs: the case's asks_weekly.tsv
and the transcripts' weekly.tsv. Run: python3 -I asks_per_session_hour.py"""
import csv, os
H = os.path.dirname(os.path.abspath(__file__))
T = os.environ["ACQ_TRANSCRIPTS"]
ep = {r["week"]: r for r in csv.DictReader(open(os.path.join(H, "..", "asks_weekly.tsv")), delimiter="\t")}
wk = {r["week"]: r for r in csv.DictReader(open(f"{T}/weekly.tsv"), delimiter="\t") if r["repository"] == "rust"}
print("week\tepisodes\tunion_h\tsum_h\tper_union_h\tper_session_h")
for w in sorted(ep):
    if w < "2026-W43" or w not in wk: continue
    e = int(ep[w]["episodes"]); u = float(ep[w]["active_h_A_union"]); s = float(wk[w]["active_h_A_sum"])
    print(f"{w}\t{e}\t{u}\t{s}\t{e/u:.2f}\t{e/s:.2f}")
