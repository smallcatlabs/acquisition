import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Agreement on the delivery blind sample: investigator (blind-key.tsv), sonnet, codex (classers/), and the breaker's
own blind pass on a seeded 20 (my-blind-marks.tsv). Exact class agreement and NONE-vs-outward agreement; which units
move across the NONE line and in which direction; and what each reader's NONE share is on the 40.
Also a bound: if the 40-sample's disagreement rate across the NONE line held over all 232 units, how far could the
case's NONE share (102/232) move? Output: agreement-output.txt."""
import csv
C = os.path.join(EVIDENCE, 'delivery')
def load(p, k):
    return {r['unit']: r[k] for r in csv.DictReader(open(p), delimiter='\t')}
inv = load(C + '/blind-key.tsv', 'class'); son = load(C + '/classers/sonnet.tsv', 'your_class')
cod = load(C + '/classers/codex.tsv', 'your_class'); me = load(C + '/attack/my-blind-marks.tsv', 'my_class')
out = []
def cmp(a, b, na, nb):
    u = [x for x in a if x in b]
    ex = sum(a[x] == b[x] for x in u); nl = sum((a[x] == 'NONE') == (b[x] == 'NONE') for x in u)
    out.append('%s vs %s: n=%d exact %d (%.0f%%), NONE-line %d (%.0f%%)' % (na, nb, len(u), ex, 100*ex/len(u), nl, 100*nl/len(u)))
    for x in u:
        if (a[x] == 'NONE') != (b[x] == 'NONE'): out.append('   crosses NONE line: %s %s=%s %s=%s' % (x, na, a[x], nb, b[x]))
        elif a[x] != b[x]: out.append('   differs: %s %s=%s %s=%s' % (x, na, a[x], nb, b[x]))
for (a, na) in ((son, 'sonnet'), (cod, 'codex'), (me, 'breaker')):
    cmp(inv, a, 'investigator', na)
cmp(son, cod, 'sonnet', 'codex')
for d, n in ((inv, 'investigator'), (son, 'sonnet'), (cod, 'codex')):
    out.append('%s NONE share on the 40: %d/40' % (n, sum(v == 'NONE' for v in d.values())))
maj = {}
for x in inv:
    v = [inv[x], son[x], cod[x]]; maj[x] = max(set(v), key=v.count)
out.append('majority-of-three NONE on the 40: %d/40 (investigator 21/40)' % sum(v == 'NONE' for v in maj.values()))
out.append('scaled to 232 by the ratio of NONE marks on the 40: investigator 102 (44%%); codex 102*19/21 = about %d (%.0f%%)' % (round(102*19/21), 100*102*19/21/232))
open(C + '/attack/agreement-output.txt', 'w').write('\n'.join(out) + '\n')
print('\n'.join(out))
