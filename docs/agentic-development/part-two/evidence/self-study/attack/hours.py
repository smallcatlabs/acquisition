# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Re-derive the owner-hour share of the studies by my own route: distinct UTC clock hours with an owner
message (any kind) in the studies' sessions (cost/cost.tsv's session list) against all rust sessions
2026-10-26..2026-12-07. Then a stricter count: only hours in the study's own window (opener to the
study's last owner message before a session turns to building is not knowable by script, so this
variant keeps only the opener's day and the next day)."""
import csv, json
S = WORK
C = f'{EVIDENCE}/self-study'
sess = []
for r in csv.DictReader(open(f'{C}/cost/cost.tsv'), delimiter='\t'): sess += r['sessions'].split()
msgs = [json.loads(l) for l in open(f'{os.environ['ACQ_TRANSCRIPTS']}/owner-messages.jsonl')]
rust = [m for m in msgs if m['repository'] == 'rust' and '2026-10-26' <= m['ts'][:10] <= '2026-12-07']
allh = {m['ts'][:13] for m in rust}
st = [m for m in rust if any(m['session'].startswith(s) for s in sess)]
sh = {m['ts'][:13] for m in st}
first = {}
for m in st:
    k = next(s for s in sess if m['session'].startswith(s)); first[k] = min(first.get(k, 'z'), m['ts'])
import datetime as dt
def near(m):
    k = next(s for s in sess if m['session'].startswith(s))
    d0 = dt.date.fromisoformat(first[k][:10]); d = dt.date.fromisoformat(m['ts'][:10])
    return (d - d0).days <= 1
sh2 = {m['ts'][:13] for m in st if near(m)}
print(f'sessions {len(sess)}; all rust owner clock hours {len(allh)}; study-session hours {len(sh)} ({len(sh)/len(allh):.0%}); opener day+1 only {len(sh2)} ({len(sh2)/len(allh):.0%})')
