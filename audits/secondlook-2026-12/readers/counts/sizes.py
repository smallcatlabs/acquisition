"""The study's table for one commit. usage, from the worktree: python3 -I sizes.py [commit]
Classes are the study's own: churn.py (product, test, mock), bulk.py (checks, breakers)."""
import subprocess,re,sys,os,collections
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from churn import blob,testmask,klass
c=sys.argv[1] if len(sys.argv)>1 else 'origin/main'
g=lambda *a:subprocess.run(['git',*a],capture_output=True,text=True).stdout
N=collections.Counter();B=collections.Counter();D={}
for l in g('ls-tree','-r','-l',c).splitlines():
    m,p=l.split('\t');sha,size=m.split()[2:4]
    if m.split()[1]!='blob':continue
    k=klass(p,True);size=int(size)
    if p.startswith('decisions/'): B['decisions']+=size
    if p=='AGENTS.md': B['agents']=size
    if re.match(r'tools/(gate|.*-check)\.sh$|tools/(bothy|road)\.py$|\.githooks/',p): B['checks']+=size
    if p.endswith('breakers.sh'): B['breakers']+=size
    if k=='product' or k=='rs?' or k=='test' or k=='mock':
        t=blob(sha);L=t.split('\n');n=len(L)-(L[-1]=='')
        m=len([i for i in testmask(sha) if i<=n]) if k=='rs?' else 0
        N['product' if k=='rs?' else k]+=n-m;N['test']+=m
    if p=='AGENTS.md' or re.match(r'decisions/.*\.md$',p): D[p]=blob(sha)
live=ret=nd=un=0
for p,t in D.items():
    sec=''
    for e in re.split(r'\n(?=## |- )',t):
        if e.startswith('## '): sec=e[3:].split('\n')[0]
        if re.match(r'- \*\*C\d+ — ',e):
            if '*Held by:*' in e: ret+=1
            else: live+=1; un+=bool(re.search(r'\*Pinned:\*\s+nothing\s+yet',e))
        elif e.startswith('- ') and sec=='Not doing': nd+=1
P=N['product']
arch=set(re.findall(r'(?m)^# +(\d+)\. (?!Retired)',g('show',c+':tools/arch-check.sh').split('\n\n')[0]))
S=re.search(r'(?m)^names=\(([^)]*)\)',g('show',c+':tools/gate.sh'))
print('commit',g('rev-parse','--short=9',c).strip())
print('product lines',P,'| mock',N['mock'],'| test lines',N['test'])
print('live rulings',live,'| retired',ret,'| Not doing',nd,'| Pinned: nothing yet',un)
print('bytes: AGENTS.md',B['agents'],'| decisions/',B['decisions'],'| checks',B['checks'],'| breakers',B['breakers'])
print(f"rulings/1000 product lines {live/P*1000:.2f} | entry+rulings B/line {(B['agents']+B['decisions'])/P:.2f} | checks+breakers B/line {(B['checks']+B['breakers'])/P:.2f} | test/product {N['test']/P:.2f}")
print('gate stages',len(S[1].split()) if S else '?',S and S[1],'| arch-check checks',len(arch),sorted(map(int,arch)))
