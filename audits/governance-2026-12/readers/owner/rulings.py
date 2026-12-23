#!/usr/bin/env python3
"""The 124 issues labelled trigger:ruling: a table (rulings.tsv) and its counts.

usage: python3 -I rulings.py ISSUES.json   (gh issue list --state all --json number,title,state,labels,createdAt,closedAt,comments,body)
Times are UTC. kind: Q asked, D taken under delegation and filed. Class, by hand, from the whole issue:
  P product wish or what a player meets   S his store, his machines   G what GGG sees or the live API
  A invariant, boundary, wire or program shape   M how work is run: registry, gate, CI, briefs, briefs' order
  R a build stopped at the review count
ans: R the recommended or proposed answer; + the recommended one with something of his added; X another answer than
the one recommended or built; N no recommendation found or several items; O overtaken; W waiting; - for D."""
import json,sys,collections,statistics as st,datetime as dt
T='''199 Q A R|221 D M -|224 Q P X|225 Q M R|227 Q M +|233 Q M R|235 D M -|237 Q M R|238 Q M R|240 Q M X|245 Q P R|246 Q P X
257 Q M R|264 Q R R|265 D R -|266 Q A R|268 Q A R|271 Q P R|278 D P -|284 D P -|295 D P -|310 Q M R|321 Q M R|336 Q M R|342 Q G X
344 D M -|351 Q S R|352 Q P R|353 Q P R|354 Q M X|355 Q M R|356 Q M R|358 Q A R|361 D G -|365 Q G R|370 Q P R|371 Q M R|398 Q A R
399 Q A R|405 D A -|406 Q P R|409 Q P N|411 Q R R|413 Q R R|418 Q M +|434 Q R X|435 D M -|436 D M -|437 D M -|438 Q A R|439 D M -
440 D A -|441 Q P R|445 D M -|451 Q A R|456 Q A O|460 Q M R|466 Q M R|467 Q M R|477 Q P W|478 Q M R|482 D P -|483 D R -|485 Q R R
486 D P -|488 D P -|489 Q P R|490 D P -|494 Q R R|495 D M -|496 Q S R|497 Q R R|498 D A -|500 Q R +|507 Q G X|508 Q R R|511 Q A R
513 D A -|514 D A -|515 D A -|516 D G -|517 D A -|522 Q R R|523 Q G R|525 Q R R|526 D A -|527 Q R O|529 Q A R|530 D G -|531 Q R R
533 Q R R|534 Q R R|541 D S -|547 Q G R|548 Q R X|550 Q A R|552 Q R R|554 Q P N|561 Q A R|562 D A -|570 Q A N|576 Q P R|577 Q P R
587 Q G R|591 Q M R|592 Q M R|593 Q G R|594 Q A R|595 Q A X|596 Q M X|597 Q P O|598 Q A O|599 Q M +|600 Q M X|606 D R -|609 Q R +
611 D P -|612 Q P R|614 Q R +|615 Q R +|616 Q A R|617 Q A R|618 Q P R|629 Q P R'''
rows={}
for x in T.replace('\n','|').split('|'):
    n,k,c,a=x.split(); rows[int(n)]=(k,c,a)
I={i['number']:i for i in json.load(open(sys.argv[1]))}
lab={n for n,i in I.items() if any(l['name']=='trigger:ruling' for l in i['labels'])}
assert lab==set(rows),(lab^set(rows))
P=lambda s:dt.datetime.fromisoformat(s.replace('Z','+00:00'))
out=[]
for n in sorted(rows):
    i=I[n];k,c,a=rows[n];o=P(i['createdAt'])
    h=(P(i['closedAt'])-o).total_seconds()/3600 if i['closedAt'] else None
    out.append((n,i['createdAt'][:16],(i['closedAt'] or '')[:16],h,k,c,a,i['title']))
with open(__file__.replace('.py','.tsv'),'w') as f:
    f.write('issue\topened\tclosed\thours_open\tkind\tclass\tanswer\ttitle\n')
    for r in out: f.write('\t'.join('' if v is None else ('%.1f'%v if isinstance(v,float) else str(v)) for v in r)+'\n')
print('n',len(out),collections.Counter(r[4] for r in out))
per=lambda d:'1 11-09..11-23' if d<'2026-11-24' else '2 11-24..12-05' if d<'2026-12-06' else '3 12-06..12-16' if d<'2026-12-17' else '4 12-17..12-22'
for k in 'QD':
    print('\nkind',k); 
    g=collections.defaultdict(list)
    for r in out:
        if r[4]==k: g[per(r[1])].append(r); g['all'].append(r)
    for p in sorted(g):
        v=g[p];w=[r[3] for r in v if r[3] is not None]
        print(p,'n',len(v),dict(sorted(collections.Counter(r[5] for r in v).items())),'median h %.1f'%st.median(w),'max h %.0f'%max(w),'under 5 min',sum(x<1/12 for x in w))
q=[r for r in out if r[4]=='Q']
print('\nanswers by class')
for c in 'PSGAMR': print(c,dict(collections.Counter(r[6] for r in q if r[5]==c)))
print('all',dict(collections.Counter(r[6] for r in q)))
