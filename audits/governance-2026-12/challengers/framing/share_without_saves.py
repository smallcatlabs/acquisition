"""Share of commits by week that change shipping code, as counted and with the commits that only save a review
or a brief left out. usage: python3 -I share_without_saves.py <readers>/work/churn.tsv"""
import csv,sys,collections,subprocess
prod=set();allc={}
for r in csv.DictReader(open(sys.argv[1]),delimiter='\t'):
    allc[r['commit']]=r['week']
    if r['class']=='product' and int(r['code_add'])+int(r['code_del'])>0: prod.add(r['commit'])
o=subprocess.run(['git','log','--no-merges','--since=2026-08-16','--format=%x01%H','--name-only'],capture_output=True,text=True).stdout
rev=set();bri=set()
for r in o.split('\x01')[1:]:
    h,*f=[x for x in r.split('\n') if x]
    if f and all('roadmap/reviews/' in x for x in f): rev.add(h)
    if f and all('roadmap/reviews/' in x or 'roadmap/briefs/' in x for x in f): bri.add(h)
W=collections.defaultdict(lambda:[0,0,0,0])
for h,w in allc.items():
    for k in (w,'all since W43' if w>='2026-W43' else 'before W43'):
        a=W[k];a[0]+=1;a[1]+=h in prod;a[2]+=h in rev;a[3]+=h in bri
print('week commits product% | review-only% product% without them | review-or-brief-only% product% without them')
for w in sorted(W):
    n,p,r,b=W[w];print(w,n,round(100*p/n),'|',round(100*r/n),round(100*p/(n-r)),'|',round(100*b/n),round(100*p/(n-b)))
