# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Owner's typed messages (Rust repository) that ask to step back on governance or accumulated weight, by period.
Rule: kind == typed, repository rust, regex below on his own words (pastes removed: own text = text with
<pasted_content> blocks cut). Periods: before part one (< 2026-10-27T03:00Z, the series' last commit) and after.
Also the first message of each self-study-like session after (a message over 400 own characters matching the regex).
python3 -I intervene.py -> intervene.txt"""
import json, re, collections
S = WORK
rx = re.compile(r"\bcruft|step back|governance|bloat|accumulat|too much (process|prose|text)|overbuil|ceremony|creep", re.I)
c = collections.Counter(); n = collections.Counter(); hits = []
for l in open(os.environ["ACQ_TRANSCRIPTS"] + "/owner-messages.jsonl"):
    m = json.loads(l)
    if m["kind"] != "typed" or m["repository"] != "rust": continue
    own = re.sub(r"<pasted_content.*?</pasted_content>", "", m["text"], flags=re.S)
    p = "before" if m["ts"] < "2026-10-27T03:00" else "after"
    wk = m["week"]
    n[(p)] += 1
    if rx.search(own):
        c[p] += 1; hits.append((m["ts"][:16], m["session"][:8], p, len(own), rx.search(own).group(0)))
out = [f"{p}: {c[p]} of {n[p]} typed messages ({1000*c[p]/n[p]:.1f} per 1000)" for p in ("before", "after")]
byweek = collections.Counter(h[0][:10] for h in hits)
out.append("messages by date: " + ", ".join(f"{d}:{k}" for d, k in sorted(byweek.items())))
out += [" ".join(map(str, h)) for h in hits]
open(EVIDENCE + "/trade/intervene.txt", "w").write("\n".join(out) + "\n"); print("\n".join(out[:3]))
