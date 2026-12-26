# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Draw a seeded sample of ask episodes (Rust repository) for hand classing: 35 per ISO week W43..W49, all of W50.
Seed 3303. Writes asks_sample.jsonl (the drawn episodes, in time order) and asks_sample_read.txt (a reading sheet).
Run after asks_weekly.py: python3 -I scripts/draw_asks.py"""
import json, random, collections
eps = json.load(open("ask_episodes.json"))
weeks = ["2026-W43","2026-W44","2026-W45","2026-W46","2026-W47","2026-W48","2026-W49","2026-W50"]
rng = random.Random(3303)
by = collections.defaultdict(list)
for e in sorted(eps, key=lambda e: e["ts"]):
    by[e["week"]].append(e)
out = []
for w in weeks:
    pool = by[w]
    out += pool if len(pool) <= 35 else rng.sample(pool, 35)
out.sort(key=lambda e: e["ts"])
with open("asks_sample.jsonl", "w") as f:
    for i, e in enumerate(out):
        e["sid"] = f"A{i:03d}"; f.write(json.dumps(e) + "\n")
with open("asks_sample_read.txt", "w") as f:
    for e in out:
        q = ""
        if e.get("questions"):
            q = " || ".join(x.get("question","") + " [" + "/".join(o.get("label","") for o in x.get("options",[])) + "]" for x in e["questions"])
        f.write(f"{e['sid']} {e['ts'][:16]} {e['session'][:8]} {e['kind']} x{e['episode_size']}\n  ASK: {(e.get('text') or '')[:700]}\n")
        if e.get("options"): f.write(f"  OPTS: {e['options']}\n")
        if q: f.write(f"  Q: {q[:700]}\n")
        if e["kind"]=="wrap_up" and e.get("final_paragraph"): f.write(f"  CLOSING: {e['final_paragraph'][:300]}\n")
        f.write(f"  REPLY({e.get('next_owner_kind')},{e.get('delay_s')}s): {(e.get('next_owner_message') or '')[:250]!r}\n\n")
print(len(out), collections.Counter(e['week'] for e in out))
