import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Weekly medians, over the sampled successful Gate (Linux) runs (ci_steps.tsv), of: the run's duration, the
architecture-check breakers step, the gate job's test step, and the breakers job's share of the run.
python3 -I ci_weekly.py > ci_weekly.tsv"""
import csv, os, collections, statistics, datetime
D = os.path.dirname(os.path.abspath(__file__))
runs = collections.defaultdict(lambda: {"arch": 0.0, "test": 0.0, "brk_job": 0.0, "dur": 0})
for r in csv.DictReader(open(os.path.join(D, "ci_steps.tsv")), delimiter="\t"):
    k = (r["date"], r["run"]); s = float(r["seconds"]); runs[k]["dur"] = int(r["run_duration_s"])
    if r["step"].startswith("The architecture check's breakers"): runs[k]["arch"] += s
    if r["job"] == "gate" and r["step"].startswith("Test"): runs[k]["test"] += s
    if r["job"] == "breakers": runs[k]["brk_job"] += s
wk = collections.defaultdict(list)
for (d, rid), v in runs.items():
    if v["arch"] == 0 or v["test"] == 0: continue  # runs where a path filter skipped a job
    y, w, _ = datetime.date.fromisoformat(d).isocalendar(); wk[f"{y}-W{w:02d}"].append(v)
print("week\truns\tmedian_run_s\tmedian_arch_breakers_s\tmedian_test_step_s\tmedian_breakers_job_s")
for k in sorted(wk):
    L = wk[k]; m = lambda f: int(statistics.median([x[f] for x in L]))
    print(f"{k}\t{len(L)}\t{m('dur')}\t{m('arch')}\t{m('test')}\t{m('brk_job')}")
