import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Commits outside the investigator's 24 events that removed product+test lines net (rename-aware,
rename_aware.tsv). Prints the frame and draws 16 weighted by net lines let go (seed 4417), and 10 uniform
from all product/test-removing commits outside events with net 0 (seed 4418) to see small removals
inside growing commits. python3 -I outside_sample.py"""
import csv, os, random
D = os.path.dirname(os.path.abspath(__file__)); P = os.path.join(D, "..")
ev = set()
for e in csv.DictReader(open(os.path.join(P, "removal_events.tsv")), delimiter="\t"):
    ev.update(h[:8] for h in e["commits"].split())
ra = list(csv.DictReader(open(os.path.join(D, "rename_aware.tsv")), delimiter="\t"))
out = [r for r in ra if r["hash"] not in ev and int(r["net_let_go_M"]) > 0]
print("outside-event commits with net let-go:", len(out), "lines", sum(int(r["net_let_go_M"]) for r in out))
rng = random.Random(4417)
w = sorted(out, key=lambda r: rng.random() ** (1.0 / int(r["net_let_go_M"])), reverse=True)[:16]
with open(os.path.join(D, "outside_sample.tsv"), "w") as f:
    f.write("hash\tdate\trem_pt\tadd_pt\tnet\tsubject\n")
    for r in sorted(w, key=lambda r: r["date"]):
        f.write(f"{r['hash']}\t{r['date']}\t{r['rem_M']}\t{r['add_M']}\t{r['net_let_go_M']}\t{r['subject']}\n")
print("sampled net lines", sum(int(r["net_let_go_M"]) for r in w))
print(open(os.path.join(D, "outside_sample.tsv")).read())
top = sorted(out, key=lambda r: -int(r["net_let_go_M"]))[:15]
print("TOP 15 by net:"); [print(r["hash"], r["date"], r["net_let_go_M"], r["subject"][:90]) for r in top]
