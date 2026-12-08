# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Owner clock hours of the looks, split into the build of stages 0-2 (H1) and the rest.

Run: python3 -I kept_vs_built_hours.py
Same rule as ../cost.py: a distinct UTC clock hour holding at least one owner message
(any kind) in the look's sessions and window. Union across looks.
"""
import json, datetime as dt
T = os.environ["ACQ_TRANSCRIPTS"]
own = [json.loads(l) for l in open(T + "/owner-messages.jsonl")]
def t(s): return dt.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
H1_END = t("2026-12-03T19:00:00Z")
others = ["8ecbd0e7", "5e0de34e", "59f0c9e6", "2e813b8f", "68025b02"]
h1, rest = set(), set()
for m in own:
    s, h = m["session"], m["ts"][:13]
    if s.startswith("bea9b5a0"):
        (h1 if t(m["ts"]) < H1_END else rest).add(h)
    elif any(s.startswith(p) for p in others):
        rest.add(h)
print("build of stages 0-2 (H1):", len(h1))
print("the rest of the looks:", len(rest))
print("union:", len(h1 | rest), "| H1 only:", len(h1 - rest), "| rest only:", len(rest - h1))
