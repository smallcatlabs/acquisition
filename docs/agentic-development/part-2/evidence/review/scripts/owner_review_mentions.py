# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""4e: how often the owner's own typed words (kind typed, no paste) mention reviews/Codex, in the Rust repo, by period."""
import json, re, collections
S = WORK
M = [json.loads(l) for l in open(f"{os.environ['ACQ_TRANSCRIPTS']}/owner-messages.jsonl")]
pat = re.compile(r"\b(codex|cold review|cold-review|review(?:s|ed|er|ing)?|finding(?:s)?|P1|P2|nitpick)\b", re.I)
c = collections.Counter(); tot = collections.Counter()
rows = []
for m in M:
    if m["repository"] != "rust" or m["kind"] != "typed" or m["has_paste"]:
        continue
    per = "<11-09" if m["ts"] < "2026-11-09" else ("11-09..11-24" if m["ts"] < "2026-11-25" else ">=11-25")
    tot[per] += 1
    if pat.search(m["text"] or ""):
        c[per] += 1
        rows.append((m["ts"], m["session"][:8], (m["text"] or "")[:300].replace("\n", " ")))
for p in ("<11-09", "11-09..11-24", ">=11-25"):
    print(p, "typed unpasted msgs", tot[p], "mentioning review words", c[p], f"{c[p]/tot[p]:.0%}")
with open(f"{EVIDENCE}/review/owner_review_mentions.tsv", "w") as f:
    for r in rows: f.write("\t".join(r) + "\n")
print(len(rows))
