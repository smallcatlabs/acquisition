import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Seeded half of part one's 47 playbook advice items for a second reading. Draws 24 ids with random.Random(61207)
from the advice entries of claims/part-one/claims.jsonl and prints each with its quote and source line.
Run: python3 -I playbook_draw.py > playbook_draw.txt"""
import json, random
C = [json.loads(l) for l in open(os.path.join(SHARED, "claims/part-one/claims.jsonl"))]
A = sorted((c for c in C if c["kind"] == "advice"), key=lambda c: c["id"])
draw = sorted(random.Random(61207).sample(A, 24), key=lambda c: c["id"])
for c in draw:
    print(f"{c['id'].split('/')[-1]}\t{c['source']}\t{c['quote']}")
