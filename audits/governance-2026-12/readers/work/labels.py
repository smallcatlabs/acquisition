#!/usr/bin/env python3
"""labels.py: joins the hand labels to the sample and the steps, and prints shares.
A = adds, changes or builds part of what a user or an agent can do; B = fixes what a user or GGG
would meet; E = product code, nothing visible; T tests only; C tools, checks, CI; P rules, process,
records (every sampled commit not listed); R research, measurement, facts about GGG."""
import csv,collections,math
from weekly import R as K,W,prim
L={};
for l in open('sample-labels.txt'):
    a,*b=l.split()
    for x in b: assert x not in L,x; L[x]=a
S=list(csv.DictReader(open('sample.tsv'),delimiter='\t'))
full={h[:10]:h for h in K}
for r in S: r['lab']=L.get(r['n'],'P'); r['path']=prim(K[full[r['commit']]])
csv.writer(open('sample-labelled.tsv','w'),delimiter='\t').writerows([['n','week','commit','frame','label','pathclass']]+[[r['n'],r['week'],r['commit'],r['frame'],r['lab'],r['path']] for r in S])
def est(weeks,labs):
    N=0;t=0;v=0
    for w in weeks:
        s=[r for r in S if r['week']==w];Nw=int(s[0]['frame']);n=len(s);p=sum(r['lab'] in labs for r in s)/n
        N+=Nw;t+=Nw*p
        q=(p*n+1)/(n+2)   # Agresti-type shrink so a 0/17 stratum still carries variance
        v+=Nw*Nw*(1-n/Nw)*q*(1-q)/(n-1)
    return 100*t/N,196*math.sqrt(v)/N
P=[('W34-W37 (to 09-13)',range(34,38)),('W38-W41 (to 10-11)',range(38,42)),('W42-W45 (to 11-08)',range(42,46)),('W46-W49 (to 12-06)',range(46,50)),('W50-W52 (to 12-22)',range(50,53)),('all',range(34,53))]
print('COMMITS, weighted share % +- 95% half-width'); cl=['A','B','E','T','C','P','R']
print(' '*20,'  '.join(f'{c:>9}' for c in cl+['A+B']))
for n,w in P:
    ws=[f'2026-W{x}' for x in w];print(n.ljust(20),'  '.join('%4.0f +-%2.0f'%est(ws,l) for l in cl+['AB']))
print('\npath class (rows) against hand label (columns), counts');X=collections.Counter((r['path'],r['lab']) for r in S)
for p in sorted({r['path'] for r in S}): print(p.ljust(14),'  '.join(f'{c}{X[p,c]:4}' for c in cl))
if __name__=='__main__':
    M={}
    for l in open('step-labels.txt'):
        a,*b=l.split()
        for x in b: assert x not in M,x; M[x]=a
    T=list(csv.DictReader(open('steps.tsv'),delimiter='\t'));D=collections.defaultdict(collections.Counter);n=collections.Counter();hrs=collections.defaultdict(list)
    miss=[t['step'] for t in T if t['step'] not in M];print('\nunlabelled',miss,'labels unused',set(M)-{t['step'] for t in T})
    for t in T: a=M.get(t['step'],'?');D[t['week']][a]+=1;n[a]+=1;hrs[a].append((float(t['days'])*24,int(t['n'])))
    print('STEPS by class per week');cl=['A','B','E','T','C','P']
    for w in sorted(D): print(w,sum(D[w].values()),'  '.join(f'{c}{D[w][c]:3}' for c in cl))
    print('all    ',sum(n.values()),dict(n))
    import statistics as st
    for a in cl: print(a,'median hours %.1f median commits %d'%(st.median(x[0] for x in hrs[a]),st.median(x[1] for x in hrs[a])))
