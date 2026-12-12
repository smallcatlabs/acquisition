# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Cost of each rebuild look, in the owner's clock hours and in agent activity.

Run: python3 -I cost.py  (reads $S/evidence/transcripts; writes cost.tsv beside this file, prints a table)

Rules (each stated so it can be attacked):
- A look is a set of top-level sessions, optionally cut to a UTC time window (bea9b5a0 is split
  into phases by time). Subagent files are attributed to their parent session and cut by the same
  window, by the time of each event.
- owner_hours: distinct UTC clock hours holding at least one of his messages (any kind, from
  owner-messages.jsonl) in the look's sessions and window. Same rule as transcripts/weekly.tsv.
- owner_hours_excl: those of the hours above in which he sent no message to any session outside
  the look (either repository). A lower bound on hours the look had to itself.
- owner_typed / owner_typed_chars: kind == typed only; own_chars (pastes removed) also given.
- active_h_A: union of rule-A intervals (gaps under 5 minutes) over the session and its subagent
  files, inside the window. Agent activity, not the owner's.
- out_tokens: sum of output tokens over distinct API responses (message id; max over repeats)
  of the session and its subagents, inside the window.
- subagents: Agent launches recorded in agent-briefs.jsonl from those sessions in the window.
What it cannot see: the cloud session(s) in which the owner chose to keep the daemon and in which
the simpler-daemon programme was written (12-04/12-05; not in the corpus); Codex time (the outside
reviewer's sessions are inventoried only); what he read without sending anything.
"""
import json, collections, datetime as dt, os, sys

S = WORK
T = os.environ["ACQ_TRANSCRIPTS"] + ""
OUT = os.path.dirname(os.path.abspath(__file__))


def ts(s):
    return dt.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()


INF = 1e12
LOOKS = [
    ("H0 hindsight: first-principles investigation", ["8ecbd0e7"], None, None),
    ("H1 hindsight: stages 0-2 built", ["bea9b5a0"], None, "2026-12-03T19:00:00Z"),
    ("H2 hindsight: stage 4 designed x3, attacked x3, stopped, reopened, trials", ["bea9b5a0"], "2026-12-03T19:00:00Z", "2026-12-05T00:00:00Z"),
    ("H3 hindsight: close and landing on main", ["bea9b5a0"], "2026-12-05T00:00:00Z", None),
    ("SD simpler daemon (cherry-pick of brief, review, investigation, decision)", ["5e0de34e", "59f0c9e6"], None, None),
    ("FS Faber look and store as the door", ["2e813b8f", "68025b02"], None, None),
]

own = [json.loads(l) for l in open(T + "/owner-messages.jsonl")]
events = json.load(open(T + "/work/events.json"))
usage = {}
for l in open(T + "/work/usage.jsonl"):
    u = json.loads(l)
    k = u["mid"]
    if k in usage:
        p = usage[k]
        for f in ("inp", "cc", "cr", "out"):
            p[f] = max(p[f], u[f])
    else:
        usage[k] = u
briefs = [json.loads(l) for l in open(T + "/agent-briefs.jsonl")]


def full(prefix):
    ks = {k.split("/")[0] for k in events if k.startswith(prefix)}
    assert len(ks) == 1, (prefix, ks)
    return ks.pop()


def union(ivs):
    tot = 0.0
    cur_s = cur_e = None
    for s, e in sorted(ivs):
        if cur_e is None or s > cur_e:
            if cur_e is not None:
                tot += cur_e - cur_s
            cur_s, cur_e = s, e
        else:
            cur_e = max(cur_e, e)
    if cur_e is not None:
        tot += cur_e - cur_s
    return tot


def intervals(ev, lo, hi):
    out = []
    for (t1, _), (t2, _) in zip(ev, ev[1:]):
        g = t2 - t1
        if 0 < g < 300 and t1 >= lo and t2 <= hi:
            out.append((t1, t2))
    return out


all_hours = collections.defaultdict(set)  # hour -> sessions
for m in own:
    all_hours[m["ts"][:13]].add(m["session"])

rows = []
look_sessions_all = set()
for name, prefs, a, b in LOOKS:
    sids = [full(p) for p in prefs]
    lo = ts(a) if a else 0
    hi = ts(b) if b else INF
    msgs = [m for m in own if m["session"] in sids and lo <= ts(m["ts"]) < hi]
    hours = {m["ts"][:13] for m in msgs}
    excl = {h for h in hours if all_hours[h] <= set(sids)}
    ivs = []
    for k, ev in events.items():
        if k.split("/")[0] in sids:
            ivs += intervals(ev, lo, hi)
    out_tok = sum(u["out"] for u in usage.values() if u["sid"] in sids and lo <= u["ts"] < hi)
    subs = [x for x in briefs if x.get("kind") == "subagent" and any(str(x.get("session", "")).startswith(s[:8]) for s in sids)
            and lo <= ts(x["ts"]) < hi] if briefs and "ts" in briefs[0] else []
    typed = [m for m in msgs if m["kind"] == "typed"]
    rows.append(dict(look=name, sessions=",".join(p for p in prefs),
                     window=f"{a or 'start'}..{b or 'end'}",
                     owner_msgs=len(msgs), owner_typed=len(typed),
                     owner_typed_chars=sum(m["chars"] for m in typed),
                     owner_typed_own_chars=sum(m.get("own_chars", m["chars"]) for m in typed),
                     owner_hours=len(hours), owner_hours_excl=len(excl),
                     active_h_A=round(union(ivs) / 3600, 1), out_tokens=out_tok,
                     subagents=len(subs)))

# Context: the same days, everything in the Rust repository and both repositories.
lo, hi = ts("2026-12-03T00:00:00Z"), ts("2026-12-07T02:00:00Z")
ctx_rust = {m["ts"][:13] for m in own if m["repository"] == "rust" and lo <= ts(m["ts"]) < hi}
ctx_all = {m["ts"][:13] for m in own if lo <= ts(m["ts"]) < hi}
rust_sids = set()
import csv
for r in csv.DictReader(open(T + "/sessions.tsv"), delimiter="\t"):
    if r["repository"] == "rust":
        rust_sids.add(r["session_id"])
ivs = []
for k, ev in events.items():
    if k.split("/")[0] in rust_sids:
        ivs += intervals(ev, lo, hi)
ctx_active = union(ivs) / 3600
ctx_tok = sum(u["out"] for u in usage.values() if u["sid"] in rust_sids and lo <= u["ts"] < hi)

cols = list(rows[0].keys())
with open(OUT + "/cost.tsv", "w") as f:
    f.write("\t".join(cols) + "\n")
    for r in rows:
        f.write("\t".join(str(r[c]) for c in cols) + "\n")
for r in rows:
    print("\t".join(str(r[c]) for c in cols))
print()
print("context 2026-12-03T00Z..2026-12-07T02Z: owner hours rust", len(ctx_rust), "both repos", len(ctx_all),
      "| rust agent active h (A, union)", round(ctx_active, 1), "| rust output tokens", ctx_tok)
print("sum of look rows: owner_hours", sum(r["owner_hours"] for r in rows), "active_h_A", round(sum(r["active_h_A"] for r in rows), 1),
      "out_tokens", sum(r["out_tokens"] for r in rows))

# Union of the looks' owner hours (rows can share an hour), and the Rust hours outside the looks.
look_ids = {full(p) for _, prefs, _, _ in LOOKS for p in prefs}
look_h = {m["ts"][:13] for m in own if m["session"] in look_ids}
lo, hi = ts("2026-12-03T00:00:00Z"), ts("2026-12-07T02:00:00Z")
rust_h_other = {m["ts"][:13] for m in own if m["repository"] == "rust" and m["session"] not in look_ids and lo <= ts(m["ts"]) < hi}
cpp_h = {m["ts"][:13] for m in own if m["repository"] == "cpp" and lo <= ts(m["ts"]) < hi}
print("union of look owner hours:", len(look_h), "| rust hours outside looks in the window:", len(rust_h_other),
      sorted(rust_h_other), "| cpp hours in window:", len(cpp_h))
