#!/usr/bin/env python3
"""hours.py: a proxy for hours worked: clock hours of the week that hold at least one commit
(author time). Commits, product commits and closed user-facing steps per such hour. An hour in
which an agent ran and committed nothing is not seen; parallel lanes are not told apart."""
import subprocess,collections,csv,os
os.chdir(os.path.dirname(os.path.abspath(__file__)))
from weekly import R,W,prim,weeks
H=collections.defaultdict(set);n=collections.Counter();p=collections.Counter();u=collections.Counter()
for l in subprocess.run(['git','log','--no-merges','--since=2026-08-16T00:00','--format=%H %ad','--date=format:%Y%m%d%H'],capture_output=True,text=True).stdout.splitlines():
    h,t=l.split()
    if h not in W: continue
    H[W[h]].add(t);n[W[h]]+=1;p[W[h]]+=prim(R[h])=='product'
M={x:l.split()[0] for l in open('step-labels.txt') for x in l.split()[1:]}
for r in csv.DictReader(open('steps.tsv'),delimiter='\t'): u[r['week']]+=M[r['step']] in 'AB'
print('week     hours commits/h product/h user-facing steps  per 10 h')
for w in weeks: k=len(H[w]);print(w,f'{k:5} {n[w]/k:8.1f} {p[w]/k:8.1f}',f'{u[w]:10} {10*u[w]/k:10.1f}' if u[w] else '')
