# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
#!/usr/bin/env python3
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Re-derive the case's "23 of 27 owner clock hours" by a second route, and a second rule.

Run: python3 -I owner_hours.py
Reads $S/evidence/transcripts/owner-messages.jsonl only (not the case's cost.py or its work files).

Window: 2026-12-03T00:00Z .. 2026-12-07T02:00Z, repository == rust (the case's context window).
Look sessions: the case's six looks, by session prefix; bea9b5a0 whole (the case splits it in time,
which does not change the union).
Rule 1 (the case's): distinct UTC clock hours with at least one owner message (any kind).
Rule 2 (mine): attention minutes = union over messages of [t - 15 min, t] (reading the reply and
typing), typed messages only (buttons excluded). It still cannot see reading without sending.
"""
import json, datetime as dt

S = WORK
LOOK = ("8ecbd0e7", "bea9b5a0", "5e0de34e", "59f0c9e6", "2e813b8f", "68025b02")
LO, HI = "2026-12-03T00:00", "2026-12-07T02:00"


def t(s):
    return dt.datetime.fromisoformat(s.replace("Z", "+00:00"))


msgs = []
for l in open(os.environ["ACQ_TRANSCRIPTS"] + "/owner-messages.jsonl"):
    r = json.loads(l)
    if LO <= r["ts"] < HI:
        msgs.append(r)

rust = [m for m in msgs if m["repository"] == "rust"]
look = [m for m in rust if m["session"].startswith(LOOK)]
hours = lambda ms: {m["ts"][:13] for m in ms}
print("rule 1: rust hours", len(hours(rust)), "| look hours", len(hours(look)),
      "| both repos", len(hours(msgs)), "| cpp", len(hours([m for m in msgs if m["repository"] == "cpp"])))
print("  rust hours outside looks:", sorted(hours(rust) - hours(look)))
print("  messages: rust", len(rust), "look", len(look), "typed in look", sum(m["kind"] == "typed" for m in look))


def minutes(ms, pre=15):
    iv = sorted((t(m["ts"]) - dt.timedelta(minutes=pre), t(m["ts"])) for m in ms if m["kind"] == "typed")
    tot, cur = 0.0, None
    for a, b in iv:
        if cur and a <= cur[1]:
            cur = (cur[0], max(cur[1], b))
        else:
            if cur:
                tot += (cur[1] - cur[0]).total_seconds()
            cur = (a, b)
    if cur:
        tot += (cur[1] - cur[0]).total_seconds()
    return tot / 60


for pre in (5, 15, 30):
    print(f"rule 2 (pre={pre} min, typed only): rust {minutes(rust, pre):.0f} min, look {minutes(look, pre):.0f} min,"
          f" cpp {minutes([m for m in msgs if m['repository'] == 'cpp'], pre):.0f} min")
