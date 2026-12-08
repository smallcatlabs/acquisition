import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Extract each close commit's paragraph that begins 'What a player' and draw a seeded sample of 6 to test.
Run: python3 -I player_paras.py  -> player-paras.tsv (all) and player-sample.txt (seed 20261207, 6 drawn).
Drawn before any paragraph was read for its truth."""
import re, random
C = os.path.join(EVIDENCE, 'delivery')
blocks = open(C + '/close-messages.txt').read().split('=====')[1:]
rows = []
for b in blocks:
    sid = re.search(r'^Step: (\S+)', b, re.M).group(1)
    h = b.split()[0]
    for p in re.split(r'\n\s*\n', b):
        if re.match(r'What a player', p.strip()):
            rows.append((sid, h, ' '.join(p.split())))
with open(C + '/player-paras.tsv', 'w') as f:
    for r in rows: f.write('\t'.join(r) + '\n')
random.seed(20261207)
s = random.sample(rows, 6)
with open(C + '/player-sample.txt', 'w') as f:
    for r in s: f.write('### %s %s\n%s\n\n' % r)
print(len(rows), 'paragraphs;', 'drawn:', [r[0] for r in s])
