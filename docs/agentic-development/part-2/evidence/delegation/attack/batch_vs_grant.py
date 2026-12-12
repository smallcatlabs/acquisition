# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Breaker: try to separate 'he granted authority' from 'he left a ready batch' in 3b.
Absences: gaps >= 2 h between consecutive owner messages (owner-messages.jsonl plus the case's queued.jsonl),
2026-10-27..2026-12-07, as in the case's grant_gaps.py --author --queued; grant absences by the same grant list.
For each absence: commits by author time inside it (rust, 10c40dc2..2db7dc95); IN_FLIGHT = number of distinct rust
sessions (main agents, not subagents) with assistant text in the first 30 min of the absence; BATCH = his last
message before leaving approves more than one unit of work (regex BATCH_RX over the last 3 messages within 60 min).
Prints commits/h by grant x in-flight and grant x batch, with per-absence rows for the grant ones.
Run: python3 -I batch_vs_grant.py"""
import json, re, os, subprocess, datetime as dt, collections
T = os.environ["ACQ_TRANSCRIPTS"]
E = os.environ["ACQ_REPO"]
H = os.path.dirname(os.path.abspath(__file__))
GR = ["2026-10-27T12:34", "2026-10-30T04:03", "2026-10-31T03:02", "2026-10-31T17:52", "2026-11-01T03:22", "2026-11-05T04:02",
      "2026-11-12T04:23", "2026-11-25T03:57", "2026-12-02T05:12", "2026-12-03T04:03", "2026-12-04T04:28", "2026-12-07T06:03",
      "2026-12-07T15:16", "2026-11-04T04:29", "2026-11-30T13:59"]
BATCH_RX = re.compile(r"\b(all( of)?( them| these| cuts| three| six)?|series|each|one at a time|in order|overnight|backlog|queue|continue|keep going|build them|start (the )?(build|both|it)|go ahead with (all|the)|steps?)\b", re.I)
def P(s): return dt.datetime.fromisoformat(s.replace("Z", "+00:00")[:19]).replace(tzinfo=dt.timezone.utc)
ms = [dict(ts=P(m["ts"]), text=m["text"]) for m in map(json.loads, open(f"{T}/owner-messages.jsonl"))]
ms += [dict(ts=P(o["ts"]), text=o["text"]) for o in map(json.loads, open(os.path.join(H, "..", "queued.jsonl"))) if o["ts"] and "<system-reminder>" not in o["text"]]
lo, hi = P("2026-10-27T00:00:00"), P("2026-12-07T23:59:00")
ms = sorted((m for m in ms if lo <= m["ts"] <= hi), key=lambda m: m["ts"])
at = [(P(a["ts"]), a["session"]) for a in map(json.loads, open(f"{T}/assistant-text.jsonl")) if a["agent"] is None and a["repository"] == "rust" and a["ts"] >= "2026-10-26"]
at.sort()
out = subprocess.run(["git", "-C", E, "log", "--format=%at", "10c40dc2..2db7dc95"], capture_output=True, text=True).stdout.split()
commits = sorted(dt.datetime.fromtimestamp(int(x), dt.timezone.utc) for x in out)
gstart = set()
for g in GR:
    gt = P(g + ":00"); i = min(range(len(ms)), key=lambda k: abs((ms[k]["ts"] - gt).total_seconds()))
    while i + 1 < len(ms) and (ms[i+1]["ts"] - ms[i]["ts"]).total_seconds() < 1200: i += 1
    gstart.add(i)
rows = []
for i in range(len(ms) - 1):
    a, b = ms[i]["ts"], ms[i+1]["ts"]; h = (b - a).total_seconds() / 3600
    if h < 2: continue
    c = sum(1 for x in commits if a < x < b)
    infl = len({s for t, s in at if a < t < a + dt.timedelta(minutes=30)})
    last = [m["text"] for m in ms[max(0, i-2):i+1] if (a - m["ts"]).total_seconds() < 3600]
    batch = any(BATCH_RX.search(t[:600]) for t in last)
    rows.append(dict(a=a, h=h, c=c, g=i in gstart, infl=infl, batch=batch, last=last[-1][:90]))
def cell(rs):
    if not rs: return "n=0"
    hh = sum(r["h"] for r in rs); cc = sum(r["c"] for r in rs)
    per = sorted(r["c"]/r["h"] for r in rs); med = per[len(per)//2]
    return f"n={len(rs):2d} hours={hh:5.0f} commits={cc:4d} commits/h={cc/hh:4.2f} median/abs={med:4.2f}"
for g in (True, False):
    print("GRANT" if g else "no grant")
    for lab, f in [("  in flight >=1", lambda r: r["infl"] >= 1), ("  in flight 0  ", lambda r: r["infl"] == 0),
                   ("  batch msg    ", lambda r: r["batch"]), ("  no batch msg ", lambda r: not r["batch"]),
                   ("  in flight >=2", lambda r: r["infl"] >= 2)]:
        print(lab, cell([r for r in rows if r["g"] == g and f(r)]))
print("\nnon-grant absences with in-flight >= 2 AND batch message:", cell([r for r in rows if not r["g"] and r["infl"] >= 2 and r["batch"]]))
print("\ngrant absences:")
for r in rows:
    if r["g"]: print(f"  {r['a']:%m-%dT%H:%M} {r['h']:5.1f}h commits {r['c']:3d} inflight {r['infl']} batch {int(r['batch'])} last={r['last']!r}")
print("\ntop non-grant absences by commits:")
for r in sorted((r for r in rows if not r["g"]), key=lambda r: -r["c"])[:12]:
    print(f"  {r['a']:%m-%dT%H:%M} {r['h']:5.1f}h commits {r['c']:3d} inflight {r['infl']} batch {int(r['batch'])} last={r['last']!r}")
