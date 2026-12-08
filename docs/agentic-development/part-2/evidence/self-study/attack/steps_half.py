import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Seeded 30 of the 61 steps in steps/drawn.tsv (seed 4243), printed with their context block from
steps/context.txt, for classing before steps/sheet.tsv is opened. Writes steps_half.txt."""
import csv, random, re
C = os.path.join(EVIDENCE, 'self-study')
rows = list(csv.DictReader(open(f'{C}/steps/drawn.tsv'), delimiter='\t'))
random.seed(4243); pick = sorted(random.sample(range(len(rows)), 30))
ctx = open(f'{C}/steps/context.txt').read().split('\n### ')
blocks = {b.split(' |')[0].lstrip('# ').strip(): b for b in ctx}
with open(f'{C}/attack/steps_half.txt', 'w') as f:
    for i in pick:
        sid = rows[i]['step_id']
        f.write(f'=================== {sid}\n' + blocks.get(sid, '(no context)')[:1800] + '\n')
print([rows[i]['step_id'] for i in pick])
