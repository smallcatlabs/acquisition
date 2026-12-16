# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Breaker: what the owner does on returning after an absence of >= 2 h (gap between consecutive owner messages in
any session or repository, typed/button/queued, 2026-10-27..2026-12-07). Seeded sample (seed 4417) of 40 returns,
drawn before reading, plus ALL returns that follow a grant (grant times as in the case's grant_gaps/return_check
lists, plus the two queued grants). For each: his first 4 messages within 90 minutes of return, and for each
session he writes to, the last assistant text in that session before his first message there (to see whether a
summary was waiting for him). Writes returns_read.txt for hand classing.
Run: python3 -I returns_draw.py"""
import json, os, random, bisect, collections, datetime as dt
T = os.environ["ACQ_TRANSCRIPTS"]
H = os.path.dirname(os.path.abspath(__file__))
GR = ["2026-10-27T12:46", "2026-10-30T04:04", "2026-10-31T03:02", "2026-11-01T03:22", "2026-11-12T04:37", "2026-12-02T05:12",
      "2026-12-03T04:14", "2026-12-04T04:28", "2026-12-07T06:03", "2026-12-07T15:40", "2026-11-04T04:29", "2026-11-30T13:59"]
P = lambda s: dt.datetime.fromisoformat(s.replace("Z", "+00:00")[:19] + "+00:00" if "+" not in s else s)
def P(s): return dt.datetime.fromisoformat(s[:19])
ms = [json.loads(l) for l in open(f"{T}/owner-messages.jsonl")]
ms = [dict(ts=m["ts"], kind=m["kind"], text=m["text"], session=m["session"], repo=m["repository"]) for m in ms]
ms += [dict(ts=o["ts"], kind="queued", text=o["text"], session=o["session"], repo="?") for o in map(json.loads, open(os.path.join(H, "..", "queued.jsonl"))) if o["ts"] and "<system-reminder>" not in o["text"]]
ms = sorted((m for m in ms if "2026-10-27" <= m["ts"] <= "2026-12-08"), key=lambda m: m["ts"])
at = collections.defaultdict(list)
for l in open(f"{T}/assistant-text.jsonl"):
    a = json.loads(l)
    if a["agent"] is None and a["ts"] >= "2026-10-26": at[a["session"]].append((a["ts"], a["text"]))
for s in at: at[s].sort()
rets = []
for i in range(1, len(ms)):
    h = (P(ms[i]["ts"]) - P(ms[i-1]["ts"])).total_seconds() / 3600
    if h < 2: continue
    g = any(abs((P(x) - P(ms[i-1]["ts"])).total_seconds()) < 1200 for x in GR)
    rets.append(dict(i=i, gap=h, grant=g))
rng = random.Random(4417)
others = [r for r in rets if not r["grant"]]
pick = sorted(rng.sample(others, 40), key=lambda r: r["i"]) + [r for r in rets if r["grant"]]
pick.sort(key=lambda r: r["i"])
with open(os.path.join(H, "returns_read.txt"), "w") as f:
    f.write(f"# {len(rets)} absences >= 2h; {sum(r['grant'] for r in rets)} after a grant; sample {len(pick)}\n\n")
    for n, r in enumerate(pick):
        i = r["i"]; b = P(ms[i]["ts"])
        f.write(f"R{n:02d} {'GRANT' if r['grant'] else 'other'} gap {r['gap']:.1f}h  left {ms[i-1]['ts'][:16]} ({ms[i-1]['session'][:8]}: {ms[i-1]['text'][:120]!r})\n")
        seen = set()
        for m in ms[i:i+4]:
            if (P(m["ts"]) - b).total_seconds() > 5400: break
            if m["session"] not in seen:
                seen.add(m["session"]); prior = [t for t in at.get(m["session"], []) if t[0] < m["ts"]]
                if prior:
                    lt, tx = prior[-1]
                    f.write(f"   [last assistant text in {m['session'][:8]} at {lt[:16]}, {len(tx)} chars]: {tx[:500]!r}\n")
                else: f.write(f"   [no earlier assistant text in {m['session'][:8]}: new session]\n")
            f.write(f"   OWNER {m['ts'][:16]} {m['session'][:8]} {m['repo']} {m['kind']}: {m['text'][:300]!r}\n")
        f.write("\n")
print(len(rets), sum(r["grant"] for r in rets), len(pick))
