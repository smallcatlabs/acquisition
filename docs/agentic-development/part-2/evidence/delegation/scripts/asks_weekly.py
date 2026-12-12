# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Asks in the Rust repository by ISO week.
raw: rows of asks.jsonl. episodes: asks collapsed by (session, next_owner_ts): every ask a session made before
the owner's same next message counts once (sessions re-post the same ask after each background notification).
An ask with no next owner message is its own episode. The episode's week is its first ask's.
Joins rust active hours (A and B union) and owner_hours from weekly.tsv. Output asks_weekly.tsv.
Run: python3 -I scripts/asks_weekly.py"""
import json, csv, collections
T = os.environ["ACQ_TRANSCRIPTS"]
asks = [json.loads(l) for l in open(f"{T}/asks.jsonl")]
asks = [a for a in asks if a["repository"] == "rust"]
asks.sort(key=lambda a: a["ts"])
raw = collections.Counter(); ep = {}
for i, a in enumerate(asks):
    raw[a["week"]] += 1
    k = (a["session"], a.get("next_owner_ts")) if a.get("next_owner_ts") else ("solo", i)
    ep.setdefault(k, a)
epw = collections.Counter(a["week"] for a in ep.values())
epk = collections.defaultdict(collections.Counter)
for a in ep.values(): epk[a["week"]][a["kind"]] += 1
hours = {r["week"]: r for r in csv.DictReader(open(f"{T}/weekly.tsv"), delimiter="\t") if r["repository"] == "rust"}
with open("asks_weekly.tsv", "w") as f:
    f.write("week\tasks_raw\tepisodes\tep_wrap_up\tep_prose\tep_auq\tactive_h_A_union\tactive_h_B_union\towner_hours\tep_per_hourA\tep_per_owner_hour\n")
    for w in sorted(raw):
        h = hours.get(w, {}); A = float(h.get("active_h_A_union") or 0); O = float(h.get("owner_hours") or 0)
        f.write(f"{w}\t{raw[w]}\t{epw[w]}\t{epk[w]['wrap_up']}\t{epk[w]['prose']}\t{epk[w]['ask_user_question']}\t{h.get('active_h_A_union')}\t{h.get('active_h_B_union')}\t{h.get('owner_hours')}\t{epw[w]/A:.2f}\t{epw[w]/O:.2f}\n")
json.dump([dict(a, episode_size=sum(1 for b in asks if b['session']==a['session'] and b.get('next_owner_ts')==a.get('next_owner_ts')) if a.get('next_owner_ts') else 1) for a in ep.values()], open("ask_episodes.json", "w"))
print(sum(raw.values()), len(ep))
