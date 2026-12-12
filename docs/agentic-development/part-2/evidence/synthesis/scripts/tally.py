"""Count the hand tallies beside this script's parent folder.
Run: python3 -I tally.py"""
import os, collections
d = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
def rows(name):
    out = []; head = None
    for l in open(os.path.join(d, name)):
        if l.startswith('#') or not l.strip(): continue
        f = l.rstrip('\n').split('\t')
        if head is None: head = f; continue
        out.append(dict(zip(head, f + [''] * (len(head) - len(f)))))
    return out
v = rows('verdict-tally.tsv')
print('verdicts:', len(v), dict(collections.Counter(r['class'] for r in v)))
t = [r for r in v if r['tested'] == 'yes']
print('tested by the attack:', len(t), dict(collections.Counter(r['class'] for r in t)))
print('stood among tested:', sum(r['class'] == 'stands' for r in t))
for name in ('surprise-tally.tsv', 'flag-tally.tsv'):
    if os.path.exists(os.path.join(d, name)):
        r = rows(name)
        print(name, len(r))
        for k in [c for c in r[0] if c in ('fate', 'kind', 'about', 'what')]:
            print('  by', k, dict(collections.Counter(x[k] for x in r)))
        if 'fate' in r[0] and 'what' in r[0]:
            print('  fate by what:', dict(collections.Counter((x['what'], x['fate']) for x in r)))
        if 'kind' in r[0] and 'about' in r[0]:
            print('  kind by about:', dict(collections.Counter((x['about'], x['kind']) for x in r)))
