import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Tally the hand-classed follow-through sheet by stratum and class."""
import csv, collections
D = os.path.join(EVIDENCE, 'self-study/followthrough')
drawn = {r['id']: r for r in csv.DictReader(open(f'{D}/drawn.tsv'), delimiter='\t')}
sheet = list(csv.DictReader(open(f'{D}/sheet.tsv'), delimiter='\t'))
assert len(sheet) == len(drawn) == 132, (len(sheet), len(drawn))
for st in ('summary', 'sample', 'all'):
    rows = [s for s in sheet if st == 'all' or drawn[s['id']]['stratum'] == st]
    c = collections.Counter(s['class'] for s in rows)
    print(st, len(rows), dict(c.most_common()), 'remade:', sum(1 for s in rows if s['remade_by_later_study'] == 'yes'))
# actionable only: exclude inside-study, counterfactual, n/a, tested-in-study, held
skip = {'done-inside-study', 'counterfactual', 'n/a', 'tested-in-study', 'held'}
act = [s for s in sheet if s['class'] not in skip]
c = collections.Counter(s['class'] for s in act)
print('actionable', len(act), dict(c.most_common()))
by = collections.defaultdict(collections.Counter)
for s in act: by[s['id'].split('/')[0]][s['class']] += 1
for k, v in sorted(by.items()): print(' ', k, dict(v))
