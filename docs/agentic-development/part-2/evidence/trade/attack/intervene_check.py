# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Re-run of the case's intervene.py rule (typed, rust, own text without pastes, same regex) with two changes:
(1) the word 'governance' dropped from the regex (after 11-09 it is the project's own name for a layer, so its
frequency can rise with the vocabulary, not with his interventions); (2) windows of equal length: the 41 days
before part one (2026-09-16..2026-10-27T03:00Z) against the 41 days after. Also a two-proportion z for each.
Run: python3 -I intervene_check.py > intervene_check.txt"""
import json, re, math
S = WORK
full = re.compile(r"\bcruft|step back|governance|bloat|accumulat|too much (process|prose|text)|overbuil|ceremony|creep", re.I)
nogov = re.compile(r"\bcruft|step back|bloat|accumulat|too much (process|prose|text)|overbuil|ceremony|creep", re.I)
msgs = []
for l in open(os.environ["ACQ_TRANSCRIPTS"] + "/owner-messages.jsonl"):
    m = json.loads(l)
    if m["kind"] != "typed" or m["repository"] != "rust": continue
    msgs.append((m["ts"], re.sub(r"<pasted_content.*?</pasted_content>", "", m["text"], flags=re.S)))
def z(a, n1, b, n2):
    p = (a + b) / (n1 + n2); se = math.sqrt(p * (1 - p) * (1 / n1 + 1 / n2)); return (b / n2 - a / n1) / se if se else float("nan")
for label, rx in (("case regex", full), ("without 'governance'", nogov)):
    for wlabel, lo, mid, hi in (("whole corpus", "0000", "2026-10-27T03:00", "9999"), ("41 days each side", "2026-09-16", "2026-10-27T03:00", "2026-12-07T03:00")):
        b = [t for ts, t in msgs if lo <= ts < mid]; a = [t for ts, t in msgs if mid <= ts < hi]
        hb = sum(1 for t in b if rx.search(t)); ha = sum(1 for t in a if rx.search(t))
        print(f"{label}, {wlabel}: before {hb}/{len(b)} = {1000*hb/len(b):.1f}/1000; after {ha}/{len(a)} = {1000*ha/len(a):.1f}/1000; z = {z(hb, len(b), ha, len(a)):.2f}")
