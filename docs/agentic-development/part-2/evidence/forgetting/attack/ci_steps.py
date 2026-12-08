import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Decompose sampled 'Gate (Linux)' CI runs (evidence/github/raw/jobs/*.json, the evidence base's job sample)
into job and step wall time. For each sampled run: its date, each job's seconds and the seconds of steps whose
name matches test/nextest, clippy, browser, breaker, build, doc, cache. Writes ci_steps.tsv, then a weekly median.
python3 -I ci_steps.py"""
import json, glob, os, re, collections, statistics, datetime
S = os.path.join(SHARED, "github")
D = os.path.dirname(os.path.abspath(__file__))
runs = {}
import csv
for r in csv.DictReader(open(os.path.join(S, "ci-runs.tsv")), delimiter="\t"): runs[r["run_id"]] = r
T = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00"))
rows = []
for f in glob.glob(os.path.join(S, "raw/jobs/*.json")):
    d = json.load(open(f)); jobs = d["jobs"] if isinstance(d, dict) and "jobs" in d else d
    for j in jobs:
        rid = str(j.get("run_id")); r = runs.get(rid)
        if not r or r["workflow"] != "Gate (Linux)" or j.get("conclusion") != "success": continue
        for s in j.get("steps", []):
            if not s.get("started_at") or not s.get("completed_at"): continue
            sec = (T(s["completed_at"]) - T(s["started_at"])).total_seconds()
            rows.append((r["created_at"][:10], rid, j["name"], s["name"], sec, r["duration_s"], r["event"], r["branch"]))
with open(os.path.join(D, "ci_steps.tsv"), "w") as w:
    w.write("date\trun\tjob\tstep\tseconds\trun_duration_s\tevent\tbranch\n")
    for x in sorted(rows): w.write("\t".join(map(str, x)) + "\n")
by = collections.defaultdict(lambda: collections.defaultdict(float)); dur = {}
for date, rid, job, step, sec, rd, ev, br in rows:
    by[(date, rid)][job + " :: " + step] += sec; dur[(date, rid)] = rd
keys = collections.Counter(k for v in by.values() for k in v)
big = [k for k, _ in keys.most_common() if statistics.median([v.get(k, 0) for v in by.values()]) > 20 or max(v.get(k, 0) for v in by.values()) > 120]
for (date, rid), v in sorted(by.items()):
    top = sorted(((s, k) for k, s in v.items() if s >= 60), reverse=True)[:6]
    print(date, rid, "run", dur[(date, rid)], "s |", "; ".join(f"{k[:60]} {int(s)}" for s, k in top))
