import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Seconds per architecture self-test case, per sampled successful Gate (Linux) run: the 'architecture check's
breakers' step time (evidence/github/raw/jobs) over the number of `run_case` calls (definition excluded) in
tools/arch-check-breakers.sh at the run's head commit; with the runner kind. python3 -I per_case.py"""
import json, glob, csv, datetime, subprocess, re
E = os.environ["ACQ_REPO"]
S = os.path.join(SHARED, "github")
runs = {r["run_id"]: r for r in csv.DictReader(open(f"{S}/ci-runs.tsv"), delimiter="\t")}
T = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00"))
for f in sorted(glob.glob(f"{S}/raw/jobs/*.json")):
    d = json.load(open(f)); jobs = d["jobs"] if isinstance(d, dict) and "jobs" in d else d
    for j in jobs:
        r = runs.get(str(j.get("run_id")))
        if not r or r["workflow"] != "Gate (Linux)" or j.get("conclusion") != "success" or j["name"] != "breakers": continue
        sec = sum((T(s["completed_at"]) - T(s["started_at"])).total_seconds() for s in j.get("steps", [])
                  if "architecture" in s["name"].lower() and s.get("completed_at"))
        src = subprocess.run(["git", "-C", E, "show", f"{r['head_sha']}:tools/arch-check-breakers.sh"], capture_output=True, text=True).stdout
        n = sum(1 for l in src.split("\n") if re.match(r"^\s*run_case\s", l))
        kind = "self-hosted" if "self-hosted" in (j.get("labels") or []) else "github-hosted"
        if n: print(r["created_at"][:10], r["head_sha"][:8], kind, int(sec), n, f"{sec/n:.1f}")
