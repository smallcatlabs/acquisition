import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Seeded half of followthrough/drawn.tsv (66 of 132, seed 4242), drawn before sheet.tsv was opened.
Also counts items whose input text (plain or check) already states an outcome. Writes ft_half.tsv."""
import csv, random, re
C = os.path.join(EVIDENCE, 'self-study')
rows = list(csv.DictReader(open(f'{C}/followthrough/drawn.tsv'), delimiter='\t'))
random.seed(4242)
idx = sorted(random.sample(range(len(rows)), 66))
OUT = re.compile(r'\b(accepted|built|became|later done|was ruled|ruled as|adopted|held:|held\b|not held|filed by|reports none)\b', re.I)
n_out = sum(1 for r in rows if OUT.search(r['plain'] + ' ' + r['check']))
print('items', len(rows), 'input text already states an outcome:', n_out)
with open(f'{C}/attack/ft_half.tsv', 'w') as f:
    f.write('n\tid\tstratum\tcheck\tplain\tmy_class\tmy_reason\n')
    for i in idx:
        r = rows[i]
        f.write(f"{i+1}\t{r['id']}\t{r['stratum']}\t{r['check']}\t{r['plain']}\t\t\n")
print('drawn', [i+1 for i in idx])
