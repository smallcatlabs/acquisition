# One send journal read: sends by route and answer, the limits as reported, the
# closest starts, the fullest windows and the waits. python3 -I journal.py <sends.jsonl>
import json,sys,collections
from datetime import datetime as D
rows=[json.loads(l) for l in open(sys.argv[1])]
op=[r for r in rows if r.get("event")]; s=[r for r in rows if "method" in r]
print("events",[(r['event'],r['ts'],r['pid']) for r in op],"sends",len(s))
p=lambda t:D.fromisoformat(t.replace("Z","+00:00")).timestamp()
g=collections.defaultdict(list)
for r in s: g[(r['route'].split('@')[0],r['method'])].append(r)
for k,v in g.items():
  print(k,len(v),"status",dict(collections.Counter(r['status'] for r in v)),"first",v[0]['ts'],"last",v[-1]['ts'])
lim=collections.defaultdict(collections.Counter)
for r in s:
  h=r['rate']; 
  lim[(r['route'].split('@')[0], h.get('x-rate-limit-policy'))][tuple((x.lower(),h.get('x-rate-limit-'+x.lower())) for x in (h.get('x-rate-limit-rules')or'').split(',') if x)]+=1
for k,v in lim.items(): print(k,dict(v))
s.sort(key=lambda r:p(r['start']))
gaps=[(p(b['start'])-p(a['start']))*1000 for a,b in zip(s,s[1:])]
print("min start gap ms",min(gaps),sorted(gaps)[:5])
over=0;mx=collections.Counter();pen=0
for r in s:
  h=r['rate']
  for x in (h.get('x-rate-limit-rules')or'').split(','):
    if not x: continue
    for a,b in zip(h['x-rate-limit-'+x.lower()].split(','),h['x-rate-limit-'+x.lower()+'-state'].split(',')):
      L,P,_=map(int,a.split(':'));n,_,q=map(int,b.split(':'))
      over+=n>L;pen+=q>0;mx[(h['x-rate-limit-policy'],x,P,L)]=max(mx[(h['x-rate-limit-policy'],x,P,L)],n)
print("over",over,"penalised",pen);[print(" fullest",k,v) for k,v in mx.items()]
w=[r.get('wait_ms',0) for r in s];print("waits>1s",[(r['route'].split('@')[0],r['wait_ms'])for r in s if r.get('wait_ms',0)>1000][:40],"longest",max(w))
print("answer ms by route",{k[0]+k[1]:sorted(round((p(r['heard'])-p(r['start']))*1000) for r in v)[len(v)//2] for k,v in g.items()}, "max",max(round((p(r['heard'])-p(r['start']))*1000) for r in s))
print("keys",collections.Counter(k for r in s for k in r), "routes",len({r['route'] for r in s}))
