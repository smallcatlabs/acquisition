"""sizes.py under other defensible classes. usage: python3 -I sizes_var.py [commit]"""
import subprocess,re,sys,os,collections
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from churn import blob,testmask,klass
c=sys.argv[1] if len(sys.argv)>1 else '926c75fcf'
g=lambda *a:subprocess.run(['git',*a],capture_output=True,text=True).stdout
P=collections.Counter();T=collections.Counter();TB=collections.Counter();out=0
for l in g('ls-tree','-r','-l',c).splitlines():
    m,p=l.split('\t');sha,size=m.split()[2:4]
    if m.split()[1]!='blob':continue
    k=klass(p,True)
    if k=='tools':
        TB[('check' if re.match(r'tools/(gate|.*-check)\.sh$|tools/(bothy|road)\.py$|\.githooks/',p) else 'breaker' if p.endswith('breakers.sh') else 'other tools and workflows')]+=int(size)
    if k in('rs?','product','test'):
        L=blob(sha).split('\n'); L=L[:-1] if L[-1]=='' else L
        mk=testmask(sha) if k=='rs?' else set()
        for i,x in enumerate(L,1):
            t=x.strip(); kind='blank' if not t else 'comment' if p.endswith('.rs') and t.startswith('//') else 'code'
            if k=='test' or i in mk: T[('rust ' if p.endswith('.rs') else 'data/golden ')+kind]+=1
            else: P[kind]+=1
print(c,'product',dict(P),'total',sum(P.values()));print('tests',dict(T),'total',sum(T.values()));print('tools bytes',dict(TB))
pc=P['code'];pa=sum(P.values());tr=sum(v for k,v in T.items() if k.startswith('rust'));trc=T['rust code']
print(f'tests a line: as printed {sum(T.values())/pa:.2f} | rust files only over all product {tr/pa:.2f} | rust code over product code {trc/pc:.2f} | all tests over product code {sum(T.values())/pc:.2f}')
b=TB['check']+TB['breaker'];print(f'checks a line: as printed {b/pa:.2f} | checks alone {TB["check"]/pa:.2f} | over product code {b/pc:.2f} | every tool and workflow over product code {sum(TB.values())/pc:.2f}')
