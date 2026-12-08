import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""How much can the step sample say? Bootstrap 95% intervals (seed 1, 20,000 draws) for the difference
in mean review rounds, later-round P1+P2, and brief reviews between the investigator's judge classes
(steps/sheet.tsv joined to steps/drawn.tsv), and the rounds distribution."""
import csv, random, collections
C = os.path.join(EVIDENCE, 'self-study')
cls = {r['step_id']: r['class'] for r in csv.DictReader(open(f'{C}/steps/sheet.tsv'), delimiter='\t')}
rows = list(csv.DictReader(open(f'{C}/steps/drawn.tsv'), delimiter='\t'))
by = collections.defaultdict(list)
for r in rows: by[cls[r['step_id']]].append(r)
def col(c, k): return [float(r[k]) for r in by[c]]
random.seed(1)
def boot(a, b, n=20000):
    d = sorted(sum(random.choices(a, k=len(a)))/len(a) - sum(random.choices(b, k=len(b)))/len(b) for _ in range(n))
    return sum(a)/len(a) - sum(b)/len(b), d[int(.025*n)], d[int(.975*n)]
for k in ('rounds', 'later_P1', 'brief_reviews'):
    for a, b in (('R', 'T'), ('R', 'O')):
        if k == 'later_P1':
            A = [float(r['later_P1']) + float(r['later_P2']) for r in by[a]]; B = [float(r['later_P1']) + float(r['later_P2']) for r in by[b]]
        else: A, B = col(a, k), col(b, k)
        m, lo, hi = boot(A, B); print(f'{k:14s} {a}-{b}: diff {m:+.2f}  95% [{lo:+.2f}, {hi:+.2f}]  (n {len(A)} vs {len(B)})')
for c in 'OTRX':
    print(c, 'rounds dist', collections.Counter(int(float(r['rounds'])) for r in by[c]), 'brief_reviews', collections.Counter(r['brief_reviews'] for r in by[c]))
print('R steps:', [(r['step_id'], r['rounds'], r['brief_reviews']) for r in by['R']])
