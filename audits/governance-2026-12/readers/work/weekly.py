#!/usr/bin/env python3
"""weekly.py: weekly shares from churn.tsv. Commit share = primary class of the commit.
Primary: product if any product/data code line changed (non comment); else test/mock; else tools; else userdoc; else rules; else record; else research.
Line shares exclude research, data and cpp unless said."""
import csv,collections,sys
R=collections.defaultdict(dict);W={}
for r in csv.DictReader(open('churn.tsv'),delimiter='\t'):
    R[r['commit']][r['class']]=[int(r[k]) for k in('add','del','code_add','code_del')];W[r['commit']]=r['week']
def prim(k):
    if 'product' in k and k['product'][2]+k['product'][3]>0: return 'product'
    for x,n in(('test','test'),('mock','test'),('product','comment-only'),('data','data'),('manifest','manifest'),('tools','tools'),('userdoc','userdoc'),('rules','rules'),('record','record'),('research','research'),('cpp','cpp'),('other','other')):
        if x in k: return n
    return 'empty'
weeks=sorted(set(W.values()))
C=collections.defaultdict(collections.Counter);A=collections.defaultdict(collections.Counter)
only=collections.defaultdict(collections.Counter)
for h,k in R.items():
    w=W[h];C[w][prim(k)]+=1
    for x,v in k.items(): A[w][x]+=v[0]+v[1]; only[w][x]+=1
if __name__=='__main__':
    ks=['product','comment-only','test','data','manifest','tools','userdoc','rules','record','research','cpp','empty']
    print('commits by primary class, % of week');print('week     n   '+' '.join(f'{k[:8]:>8}' for k in ks))
    tot=collections.Counter()
    for w in weeks+['all']:
        c=C[w] if w!='all' else tot
        if w!='all': tot.update(c)
        n=sum(c.values());print(w.ljust(8),f'{n:4}',' '.join(f'{100*c[k]/n:8.0f}' for k in ks))
    ks=['product','test','mock','tools','userdoc','rules','record','manifest']
    print('\nlines added+removed, % of week (research, data, cpp left out; their lines at right)')
    print('week    lines   '+' '.join(f'{k[:8]:>8}' for k in ks)+'  research   data')
    tot=collections.Counter()
    for w in weeks+['all']:
        c=A[w] if w!='all' else tot
        if w!='all': tot.update(c)
        n=sum(c[k] for k in ks) or 1;print(w.ljust(8),f'{n:6}',' '.join(f'{100*c[k]/n:8.0f}' for k in ks),f"{c['research']:9}{c['data']:7}")
    print('\nshare of commits that touch the class at all, %')
    ks=['product','test','tools','userdoc','rules','record']
    for w in weeks:
        n=sum(C[w].values());print(w,' '.join(f'{k}={100*only[w][k]/n:.0f}' for k in ks))
