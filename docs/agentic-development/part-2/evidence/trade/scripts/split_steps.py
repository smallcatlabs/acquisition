# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Split the time of each sampled step into parts. python3 -I split_steps.py
Inputs: sample_steps.tsv, step_commits.tsv (both in the case folder), the transcripts evidence.
Windows (rule): for each session tied to a commit of the step (commit-coverage.tsv, by hash or subject),
  end   = the latest step commit made in that session, plus 60 s;
  start = the latest commit that session made (session-commits.tsv) before its first step commit and that
          is not a step commit, else the session's first event. A commit whose time in session-commits
          lies within 90 s of a step commit's time is treated as that step commit.
  The session that launched a tied session (sessions.tsv launched_by) is also read, over the union of its
  children's windows, as 'orchestrator'; its time is listed apart and not added to the step's parts.
Outputs: split_steps.tsv (one row per step and role, minutes per part), split_windows.tsv (the windows),
  owner_msgs_in_windows.tsv (each message of the owner inside any window, for classing by hand).
"""
import csv, sys, os, json, datetime as dt
sys.path.insert(0, os.path.join(EVIDENCE, "trade/scripts"))
import timeline as T
S = WORK
C = EVIDENCE + "/trade"
SAMPLE = sys.argv[1] if len(sys.argv) > 1 else C + "/sample_steps.tsv"
COMMITS = sys.argv[2] if len(sys.argv) > 2 else C + "/step_commits.tsv"
TAG = sys.argv[3] if len(sys.argv) > 3 else ""
sessions = {r["session_id"]: r for r in csv.DictReader(open(os.environ["ACQ_TRANSCRIPTS"] + "/sessions.tsv"), delimiter="\t")}
scom = {}
for r in csv.DictReader(open(os.environ["ACQ_TRANSCRIPTS"] + "/session-commits.tsv"), delimiter="\t"):
    scom.setdefault(r["session"], []).append((T.ts(r["ts"]), r["subject"]))
owner = [json.loads(l) for l in open(os.environ["ACQ_TRANSCRIPTS"] + "/owner-messages.jsonl")]
sample = list(csv.DictReader(open(SAMPLE), delimiter="\t"))
sc = list(csv.DictReader(open(COMMITS), delimiter="\t"))

PARTS = ["read_rules", "brief_write", "read_code", "build", "try_tool", "checks", "review_wait", "read_review",
         "answer_review", "records", "commit", "notes", "talk", "bash_other", "read_other", "other", "orchestrate",
         "delegate", "wait_other", "owner_wait", "owner_wait_capped60", "idle"]
GROUP = {"read_rules": "reading rules and brief", "brief_write": "writing the brief", "read_code": "building",
         "build": "building", "try_tool": "building", "bash_other": "building", "read_other": "building", "other": "building",
         "checks": "waiting on checks", "review_wait": "waiting on outside review", "read_review": "answering review",
         "answer_review": "answering review", "records": "close and records", "commit": "close and records",
         "notes": "close and records", "talk": "talk and planning", "orchestrate": "orchestrating", "delegate": "delegated (counted in the subagent)",
         "wait_other": "waiting on a worker or peer", "owner_wait": "waiting on the owner"}

def utc(s):
    return dt.datetime.fromisoformat(s).timestamp()

out_rows = []; win_rows = []; om_rows = []
for st in sample:
    k = st["key"]
    mine = [r for r in sc if r["key"] == k and r["session"]]
    by_s = {}
    for r in mine:
        by_s.setdefault(r["session"], []).append(utc(r["committed_local"]))
    windows = []
    for sid, times in by_s.items():
        srow = sessions.get(sid, {})
        first = T.ts(srow.get("first_ts")) or min(times) - 3600
        t0, t1 = min(times), max(times)
        others = [t for t, subj in scom.get(sid, []) if t and t < t0 - 90 and not any(abs(t - x) < 90 for x in times)]
        start = max([first] + others)
        windows.append((sid, start, t1 + 60, "worker"))
    # orchestrators
    orch = {}
    for sid, a, b, _ in windows:
        lb = sessions.get(sid, {}).get("launched_by", "")
        for p in [x for x in lb.split(";") if x]:
            full = next((s for s in sessions if s.startswith(p[:8])), None)
            if full and full not in by_s:
                lo, hi = orch.get(full, (a, b)); orch[full] = (min(lo, a), max(hi, b))
    for full, (a, b) in orch.items():
        windows.append((full, a, b, "orchestrator"))
    for sid, a, b, role in windows:
        m, sub, own = T.split_session(sid[:8], a, b)
        tot = {}
        for d in (m, sub):
            for kk, v in d.items(): tot[kk] = tot.get(kk, 0) + v
        win_rows.append([k, st["side"], st["week"], role, sid[:8], T.datetime_iso(a) if hasattr(T, "datetime_iso") else dt.datetime.utcfromtimestamp(a).isoformat(timespec="seconds"),
                         dt.datetime.utcfromtimestamp(b).isoformat(timespec="seconds"), round((b - a) / 60, 1), len(own),
                         sessions.get(sid, {}).get("models", "")[:60]])
        out_rows.append([k, st["side"], st["week"], role, sid[:8]] + [round(tot.get(p, 0) / 60, 1) for p in PARTS])
        for o in owner:
            if o["session"] == sid and a <= T.ts(o["ts"]) <= b:
                om_rows.append([k, sid[:8], o["ts"], o["kind"], o["has_paste"], o["chars"], o["text"][:300].replace("\n", " ").replace("\t", " ")])

with open(C + f"/split_steps{TAG}.tsv", "w") as f:
    f.write("\t".join(["key", "side", "week", "role", "session"] + PARTS) + "\n")
    for r in out_rows: f.write("\t".join(map(str, r)) + "\n")
with open(C + f"/split_windows{TAG}.tsv", "w") as f:
    f.write("key\tside\tweek\trole\tsession\tstart_utc\tend_utc\twindow_min\towner_msgs\tmodels\n")
    for r in win_rows: f.write("\t".join(map(str, r)) + "\n")
with open(C + f"/owner_msgs_in_windows{TAG}.tsv", "w") as f:
    f.write("key\tsession\tts\tkind\thas_paste\tchars\ttext_300\n")
    for r in om_rows: f.write("\t".join(map(str, r)) + "\n")
print(open(C + f"/split_windows{TAG}.tsv").read())
