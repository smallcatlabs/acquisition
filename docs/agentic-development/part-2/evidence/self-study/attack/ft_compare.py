import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Compare my classes (attack/ft_mine.tsv, made before sheet.tsv was opened) with the investigator's
sheet.tsv on the same 66 items. Class names are mapped to one set; my 'done' whose reason says
'counted in the same record' is mapped to not-actionable, as the investigator's tally treats
'tested-in-study'. Prints agreement, the confusion table, and done shares by both rules."""
import csv, collections
C = os.path.join(EVIDENCE, 'self-study')
lines = open(f'{C}/followthrough/sheet.tsv').read().splitlines()
hdr = lines[0].split('\t')
inv = {i: dict(zip(hdr, l.split('\t'))) for i, l in enumerate(lines[1:], 1)}
INV = {'done':'done','done-part':'part','filed-open':'filed','lapsed':'lapsed','trial-running':'trial','too-recent':'trial',
       'declined':'declined','not-taken':'nottaken','done-without-count':'dnc','tested-in-study':'NA','counterfactual':'NA',
       'done-inside-study':'NA','n/a':'NA','held':'NA'}
MINE = {'done':'done','done in part':'part','filed open':'filed','lapsed':'lapsed','trial':'trial','not taken':'nottaken',
        'done without count':'dnc','not actionable':'NA'}
mine = {}
for r in csv.DictReader(open(f'{C}/attack/ft_mine.tsv'), delimiter='\t'):
    c = MINE[r['my_class']]
    if 'counted in the same record' in r['my_reason']: c = 'NA'
    mine[int(r['n'])] = c
conf = collections.Counter(); dis = []
for n, mc in sorted(mine.items()):
    ic = INV[inv[n]['class']]; conf[(mc, ic)] += 1
    if mc != ic: dis.append(f"{n} {inv[n]['id']}: mine={mc} inv={ic} | inv reason: {inv[n].get('reason (evidence at freeze 2db7dc95)','')[:160]}")
agree = sum(v for (a, b), v in conf.items() if a == b)
print(f'items {len(mine)}, exact agreement {agree} ({agree/len(mine):.0%})')
cats = sorted({a for a, _ in conf} | {b for _, b in conf})
po = agree / len(mine)
pm = collections.Counter(mine.values()); pi = collections.Counter(INV[inv[n]['class']] for n in mine)
pe = sum(pm[c] * pi[c] for c in cats) / len(mine) ** 2
print(f'Cohen kappa {(po - pe) / (1 - pe):.2f}')
print('confusion (mine, investigator): count'); [print(' ', k, v) for k, v in sorted(conf.items())]
print('disagreements:'); [print(' ', d) for d in dis]
for who, m in (('mine', mine), ('investigator', {n: INV[inv[n]['class']] for n in mine})):
    act = [n for n in m if m[n] != 'NA']; d = sum(m[n] == 'done' for n in act)
    print(f'{who}: done {d} of {len(act)} actionable ({d/len(act):.0%}); done or part {sum(m[n] in ("done","part") for n in act)}')
both = [n for n in mine if mine[n] != 'NA' and INV[inv[n]['class']] != 'NA']
print('on items both call actionable:', len(both), 'mine done', sum(mine[n]=='done' for n in both), 'inv done', sum(INV[inv[n]['class']]=='done' for n in both))
