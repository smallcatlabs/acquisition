import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""New measurement for the conjecture's churn locus: per review key, how many saved review rounds a
brief series took (a reading judged by a reading) against a build series (build + fix rounds), from
evidence/steps/reviews.tsv (answers only). Split at 2026-11-27, when the brief-review rule changed (7ecbd1b1)
(C176, one cold review of a brief), so a cap does not pass for convergence."""
import csv, collections
S = WORK
rows = [r for r in csv.DictReader(open(f'{SHARED}/steps/reviews.tsv'), delimiter='\t') if r['kind'] == 'answer']
ser = collections.defaultdict(list)
for r in rows:
    s = {'brief': 'brief', 'build': 'build', 'fixes': 'build'}.get(r['reviews'])
    if s and r['round']: ser[(r['key'], s)].append(r)
for period, test in (('before 11-27', lambda d: d < '2026-11-27'), ('from 11-27', lambda d: d >= '2026-11-27')):
    for s in ('brief', 'build'):
        n = [len(v) for (k, ss), v in ser.items() if ss == s and test(min(x['added_date'] for x in v))]
        if not n: continue
        c = collections.Counter(min(x, 4) for x in n)
        print(f'{period:13s} {s:5s} series {len(n):3d}  mean rounds {sum(n)/len(n):.2f}  >=2: {sum(x>=2 for x in n)/len(n):.0%}  >=3: {sum(x>=3 for x in n)/len(n):.0%}  dist {dict(sorted(c.items()))}')
