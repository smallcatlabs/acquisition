import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Follow-through done rates weighted by stratum: every top-level item (107 of 107) was classed,
detail items were a seeded 25 of 122, so each sampled detail item stands for 122/25 items.
Prints the investigator's rate (all 132) and the breaker's (its 66) by stratum and weighted."""
import csv, collections
C = os.path.join(EVIDENCE, 'self-study')
W = {'summary': 1.0, 'sample': 122 / 25}
drawn = list(csv.DictReader(open(f'{C}/followthrough/drawn.tsv'), delimiter='\t'))
sheet = list(csv.DictReader(open(f'{C}/followthrough/sheet.tsv'), delimiter='\t'))
skip = {'done-inside-study', 'counterfactual', 'n/a', 'tested-in-study', 'held'}
def report(name, rows):
    # rows: (stratum, cls) with cls in {'done','part','other','NA'}
    agg = collections.defaultdict(lambda: [0, 0, 0])
    for st, c in rows:
        if c == 'NA': continue
        agg[st][0] += 1; agg[st][1] += c == 'done'; agg[st][2] += c in ('done', 'part')
    for st, (n, d, dp) in agg.items():
        print(f'{name} {st}: actionable {n}, done {d} ({d/n:.0%}), done or part {dp} ({dp/n:.0%})')
    n = sum(W[s] * v[0] for s, v in agg.items()); d = sum(W[s] * v[1] for s, v in agg.items())
    dp = sum(W[s] * v[2] for s, v in agg.items())
    print(f'{name} weighted: done {d/n:.1%}, done or part {dp/n:.1%} (weighted actionable {n:.0f})')
inv = [(drawn[i]['stratum'], 'NA' if s['class'] in skip else 'done' if s['class'] == 'done'
        else 'part' if s['class'] == 'done-part' else 'other') for i, s in enumerate(sheet)]
assert all(drawn[i]['id'] == s['id'] for i, s in enumerate(sheet))
report('investigator', inv)
MINE = {'done': 'done', 'done in part': 'part', 'not actionable': 'NA'}
mine = []
for r in csv.DictReader(open(f'{C}/attack/ft_mine.tsv'), delimiter='\t'):
    c = MINE.get(r['my_class'], 'other')
    if 'counted in the same record' in r['my_reason']: c = 'NA'
    mine.append((drawn[int(r['n']) - 1]['stratum'], c))
report('breaker', mine)
