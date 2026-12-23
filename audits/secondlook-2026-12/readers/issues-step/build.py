import csv,re
V=[l.rstrip('\n').split('\t') for l in open('verdicts.tsv')]
assert len(V)==52 and all(len(v)==6 for v in V)
A={}
for l in open('age.txt'):
    p=l.split(); A[p[0]]=(p[1][:10],p[2],p[3],' '.join(p[5:]).replace('ROAD ','road '))
T={}
for l in open('../../issue-triage.md'):
    m=re.match(r'^\| (\d+) \|',l)
    if m: T[m[1]]=[c.strip() for c in l.strip().strip('|').split(' | ')][3]
dis={'582':'the owner: **no**','538':'the owner: yes, for another reason','628':'the owner: in part','610':'nothing (its note names the sitting): yes'}
rows=[]
for n,w,v,s,c,e in V:
    d,days,steps,road=A[n]
    t=dis.get(n) or (T[n]+': yes' if n in T else 'opened after the triage')
    rows.append(f'| {n} | {d} | {days} | {steps} | {road} | {w} | {v} | {s} | {c} | {t} | {e} |')
wait={'538','628','638'}
free=[v for v in V if v[0] not in wait]
st=[v[0] for v in free if v[3]=='stands']; pa=[v[0] for v in free if v[3]=='partly']; go=[v[0] for v in V if v[3]=='going']
print(len(V),'no wait',len(free),'stands',len(st),'partly',pa,'going',go)
print('fired',[v[0] for v in V if v[2]=='fired'],'after triage',[v[0] for v in V if v[0] not in T])
print('oldest',[ (n,A[n][0]) for n in st[:11]])
from collections import Counter
print(Counter(v[2] for v in V),Counter(v[3] for v in V),Counter(v[4] for v in V)); print(Counter(T.get(v[0]) for v in V))
print('off road, free, stands',len([n for n in st if A[n][3]=='-']))
open('table.md','w').write('\n'.join(rows)+'\n')
