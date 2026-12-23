#!/usr/bin/env python3
"""inside.py: what the commits of a step are, by the step's hand class; and records' life:
bytes of roadmap/reviews and roadmap/briefs added over all, and what stands; review commits a week."""
import subprocess,re,csv,collections
from weekly import R,W,prim
raw=subprocess.run(['git','log','--no-merges','--since=2026-10-01','--name-only','--format=\x01%H\x02%at\x02%s\x02%b\x02'],capture_output=True,text=True).stdout
C=[]
for r in raw.split('\x01')[1:]:
    h,t,s,b,f=r.split('\x02');C.append((h,int(t),s,b,f.split()))
M={x:l.split()[0] for l in open('step-labels.txt') for x in l.split()[1:]}
def kind(h,s,fs):
    if fs and all(f.startswith('roadmap/reviews/') for f in fs): return 'review saved'
    if fs and all(f.startswith('roadmap/briefs/') for f in fs): return 'brief'
    p=prim(R.get(h,{})) if h in R else 'empty'
    return {'product':'product','test':'tests','tools':'tools','comment-only':'product','data':'product','manifest':'product','userdoc':'product','rules':'rules/road','record':'other record','research':'research','empty':'close/empty'}.get(p,p)
T=collections.defaultdict(collections.Counter);n=collections.Counter();seen=set()
for t in csv.DictReader(open('steps.tsv'),delimiter='\t'):
    sid=t['step']
    i=next(i for i,c in enumerate(C) if c[0].startswith(t['commit']));at=C[i][1]
    iss=re.search(r'^[a-z]+-(\d{2,3})$',sid)
    if not re.search(r'[\d-]',sid): continue   # a one-word id matches prose
    pat=re.compile(re.escape(sid)+r'(?![\w-]*\w-)(?!\d)')
    for h,a,s,b,fs in C[i:]:
        if at-a>45*86400: continue
        if h in seen: continue
        if h==C[i][0] or pat.search(s+' '+b) or any(x.startswith((f'roadmap/briefs/{sid}.',f'roadmap/reviews/{sid}-')) for x in fs) or (iss and re.search('#'+iss.group(1)+r'\b',s)):
            seen.add(h);T[M[sid]][kind(h,s,fs)]+=1
    n[M[sid]]+=1
ks=['product','tests','tools','brief','review saved','rules/road','other record','research','close/empty']
print('class steps  '+' '.join(k.rjust(12) for k in ks))
for a in 'ABETCP': print(a.ljust(5),n[a],'  ',' '.join(f'{T[a][k]/n[a]:12.2f}' for k in ks),'  total %.1f'%(sum(T[a].values())/n[a]))
wk=collections.defaultdict(collections.Counter)
for h,a,s,b,fs in C:
    if h in W: wk[W[h]][kind(h,s,fs)]+=1
print('\ncommits a week by kind');
for w in sorted(wk): print(w,sum(wk[w].values()),'  '.join(f'{k}={wk[w][k]}' for k in ks))
