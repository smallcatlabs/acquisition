import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Share of the range's product+test removal covered by the investigator's 24 events (removal_events.tsv),
under three rules: gross removed (commits.tsv), removed with rename detection, and net let go
(max(0, removed-added) per commit, rename-aware). Also the share inside owner-started events by the
investigator's own classes (read from removal_sizes.tsv). python3 -I events_vs_frame.py"""
import csv, os, collections
D = os.path.dirname(os.path.abspath(__file__)); P = os.path.join(D, "..")
ra = {r["hash"]: r for r in csv.DictReader(open(os.path.join(D, "rename_aware.tsv")), delimiter="\t")}
cls = {}
for line in open(os.path.join(P, "removal_sizes.tsv")):
    p = line.rstrip("\n").split("\t")
    if len(p) == 4 and p[0].startswith("R"): cls[p[0]] = p[1]
owner = lambda c: c.startswith("self-study") or c.startswith("owner")
ev = collections.defaultdict(lambda: collections.Counter())
seen = set()
for e in csv.DictReader(open(os.path.join(P, "removal_events.tsv")), delimiter="\t"):
    k = "owner" if owner(cls[e["id"]]) else "not owner"
    for h in e["commits"].split():
        h = h[:8]
        if h in seen or h not in ra: continue
        seen.add(h); r = ra[h]
        for col in ("gross_rem_tsv", "rem_M", "net_let_go_M"): ev[k][col] += int(r[col]); ev["all events"][col] += int(r[col])
tot = collections.Counter()
for r in ra.values():
    for col in ("gross_rem_tsv", "rem_M", "net_let_go_M"): tot[col] += int(r[col])
for col in ("gross_rem_tsv", "rem_M", "net_let_go_M"):
    a = ev["all events"][col]; o = ev["owner"][col]
    print(f"{col}: range {tot[col]}, in 24 events {a} ({a/tot[col]:.1%}), owner-started {o} ({o/a:.1%} of events, {o/tot[col]:.1%} of range)")
