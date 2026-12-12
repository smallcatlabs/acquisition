import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Like summarize_split.py, from split_hand*.tsv, by role: 'work' = build and design windows (the sessions that
wrote the brief or the code, a lead session that did the step itself included); 'lead' = orchestrator windows that
carry time. wait_worker is left out of every sum (a worker's own time is counted in its own window when it is in
the corpus). python3 -I summarize_split2.py -> split_summary2.txt"""
import csv, statistics as st
C = os.path.join(EVIDENCE, "trade")
P = ["rules", "brief", "build", "checks", "review_wait", "answer_review", "records", "talk", "orchestrate"]
rows = list(csv.DictReader(open(C + "/split_hand.tsv"), delimiter="\t")) + list(csv.DictReader(open(C + "/split_hand_qt.tsv"), delimiter="\t"))
out = []
for side in ("before", "after", "cpp"):
    for role in (("build", "design"), ("orchestrator",)):
        rs = [r for r in rows if r["side"] == side and r["role"] in role]
        tot = {p: sum(float(r[p]) for r in rs) for p in P}; T = sum(tot.values())
        if T == 0: continue
        per = {}
        for r in rs: per[r["key"]] = per.get(r["key"], 0) + sum(float(r[p]) for p in P)
        out.append(f"== {side} / {'+'.join(role)}: {len(per)} items, {T:.0f} agent minutes, median per item {st.median(per.values()):.0f}, per item {sorted(round(v) for v in per.values())}")
        for p in P: out.append(f"   {p:14} {tot[p]:7.1f} min  {100*tot[p]/T:5.1f}%")
open(C + "/split_summary2.txt", "w").write("\n".join(out) + "\n"); print("\n".join(out))
