import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Robustness check over all 150 closed steps: rounds and later-round P1+P2 by area (no hand-classing)."""
import csv, statistics as st, collections
S = WORK
steps = list(csv.DictReader(open(f'{SHARED}/steps/steps.tsv'), delimiter='\t'))
revs = list(csv.DictReader(open(f'{SHARED}/steps/reviews.tsv'), delimiter='\t'))
late = collections.Counter()
for r in revs:
    if r['kind'] == 'answer' and r['reviews'] in ('build', 'fixes') and r['round'] and int(r['round']) >= 2:
        late[r['key']] += int(r['P1'] or 0) + int(r['P2'] or 0)
g = collections.defaultdict(list)
for s in steps:
    a = s['area']
    grp = 'process/governance/gate' if a in ('process', 'governance', 'gate', 'cut') else ('trade' if a == 'trade' else 'other product')
    g[grp].append((int(s['review_answers_build_and_fixes'] or 0), late[s['step_id']]))
for k, v in g.items():
    print(f"{k}: n={len(v)} rounds mean={st.mean(x for x,_ in v):.2f} 3+={sum(x>=3 for x,_ in v)} later P1+P2 total={sum(y for _,y in v)} steps_with_any={sum(y>0 for _,y in v)}")
