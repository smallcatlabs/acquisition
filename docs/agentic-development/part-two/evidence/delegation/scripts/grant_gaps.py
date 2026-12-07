# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""3b: absences after grant messages against absences with no grant.
An absence: a gap of at least 2 hours between consecutive owner messages (any kind, any session, both repositories,
from owner-messages.jsonl), 2026-10-27..2026-12-07. A grant absence: the gap that starts at the last message of the burst
(messages less than 20 minutes apart) that holds a hand-picked grant message (GRANTS below). For each absence: hours,
rust commits in 10c40dc2..2db7dc95 whose committer time falls inside, and closes (a 'Step:' line).
Also the night share: absences starting 02:00-07:00 UTC (evening to night US Central).
Run: python3 -I scripts/grant_gaps.py > grant_gaps.txt; python3 -I scripts/grant_gaps.py --author --queued > grant_gaps_queued.txt; python3 -I scripts/grant_gaps.py --author > grant_gaps_author.txt"""
import json, subprocess, datetime as dt, statistics, sys
FMT = "%at" if "--author" in sys.argv else "%ct"  # --author: use author time (survives the rebase that landed hindsight)
T = os.environ["ACQ_TRANSCRIPTS"]
E = os.environ["ACQ_REPO"]
GRANTS = {"2026-10-27T12:34": "[label withheld]",
          "2026-10-30T04:03": "[label withheld]",
          "2026-10-31T03:02": "[label withheld]",
          "2026-10-31T17:52": "[label withheld]",
          "2026-11-01T03:22": "[label withheld]",
          "2026-11-05T04:02": "[label withheld]",
          "2026-11-12T04:23": "[label withheld]",
          "2026-11-25T03:57": "[label withheld]",
          "2026-12-02T05:12": "[label withheld]",
          "2026-12-03T04:03": "[label withheld]",
          "2026-12-04T04:28": "[label withheld]",
          "2026-12-07T06:03": "[label withheld]",
          "2026-12-07T15:16": "[label withheld]"}
def P(s): return dt.datetime.fromisoformat(s.replace("Z", "+00:00"))
msgs = [P(json.loads(l)["ts"]) for l in open(f"{T}/owner-messages.jsonl")]
if "--queued" in sys.argv:  # add messages typed while a turn ran (queued.jsonl, scripts/queued_dump.py), not system-reminder relays
    msgs += [P(o["ts"]) for o in map(json.loads, open("queued.jsonl")) if o["ts"] and "<system-reminder>" not in o["text"]]
    GRANTS.update({"2026-11-04T04:29": "[label withheld]",
                   "2026-11-30T13:59": "[label withheld]"})
msgs = sorted(msgs)
lo, hi = P("2026-10-27T00:00:00Z"), P("2026-12-07T23:59:00Z")
msgs = [m for m in msgs if lo <= m <= hi]
out = subprocess.run(["git", "-C", E, "log", "--format=" + FMT + "\t%s%n%b%x00", "10c40dc2..2db7dc95"], capture_output=True, text=True).stdout
commits = []
for rec in out.split("\x00"):
    rec = rec.strip("\n")
    if not rec: continue
    ct, rest = rec.split("\t", 1)
    commits.append((dt.datetime.fromtimestamp(int(ct), dt.timezone.utc), "\nStep: " in "\n" + rest))
grant_starts = {}
for g, why in GRANTS.items():
    gt = P(g + ":00Z")
    i = min(range(len(msgs)), key=lambda k: abs((msgs[k] - gt).total_seconds()))
    while i + 1 < len(msgs) and (msgs[i + 1] - msgs[i]).total_seconds() < 1200: i += 1
    grant_starts[i] = (g, why)
rows = []
for i in range(len(msgs) - 1):
    h = (msgs[i + 1] - msgs[i]).total_seconds() / 3600
    if h < 2 and i not in grant_starts: continue
    c = [x for x in commits if msgs[i] < x[0] < msgs[i + 1]]
    rows.append(dict(start=msgs[i], hours=h, commits=len(c), closes=sum(1 for x in c if x[1]), grant=grant_starts.get(i)))
print("GRANT ABSENCES")
print("grant_ts\tabsence_start\thours\tcommits\tcloses\tcommits_per_h\twhy")
for r in rows:
    if r["grant"]:
        print(f"{r['grant'][0]}\t{r['start']:%m-%dT%H:%M}\t{r['hours']:.1f}\t{r['commits']}\t{r['closes']}\t{r['commits']/r['hours']:.1f}\t{r['grant'][1]}")
def summ(rs, label):
    if not rs: print(label, "none"); return
    H = sum(r["hours"] for r in rs); C = sum(r["commits"] for r in rs); K = sum(r["closes"] for r in rs)
    print(f"{label}: n={len(rs)} hours={H:.0f} commits={C} closes={K} commits/h={C/H:.2f} closes/h={K/H:.3f} median_h={statistics.median(r['hours'] for r in rs):.1f} share_with_any_commit={sum(1 for r in rs if r['commits'])/len(rs):.0%}")
g = [r for r in rows if r["grant"]]; n = [r for r in rows if not r["grant"]]
print()
summ(g, "grant absences (all)")
summ([r for r in g if r["hours"] >= 2], "grant absences >=2h")
summ(n, "no-grant absences >=2h")
for a, b in ((2, 6), (6, 12), (12, 48)):
    summ([r for r in g if a <= r["hours"] < b], f"grant {a}-{b}h")
    summ([r for r in n if a <= r["hours"] < b], f"no-grant {a}-{b}h")
night = lambda r: 2 <= r["start"].hour < 8
summ([r for r in n if night(r) and 4 <= r["hours"] < 16], "no-grant night absences 4-16h (start 02-08 UTC)")
summ([r for r in g if night(r) and 4 <= r["hours"] < 16], "grant night absences 4-16h (start 02-08 UTC)")
