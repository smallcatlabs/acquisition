import json,collections,re,sys
p=sys.argv[1]
r=[json.loads(l) for l in open(p)]
s=[x for x in r if 'method' in x]
print('lines',len(r),'sends',len(s), 'counted',collections.Counter(x['counted'] for x in s))
def shape(x):
  q=x['path'].split('?')[0]; q=re.sub(r'^https?://[^/]+','',q); a=q.strip('/').split('/')
  if a[0]=='stash': 
    a=a[1:]; realm=a.pop(0) if a and a[0] in('poe2','xbox','sony','pc') else '-'
    return f"stash realm={realm} segs={len(a)}"
  if a[0]=='character':
    a=a[1:]; realm=a.pop(0) if a and a[0] in('poe2','xbox','sony','pc') else '-'
    return f"character realm={realm} segs={len(a)}"
  return a[0]
c=collections.Counter((x['method'],shape(x),x['status']) for x in s)
for k,v in sorted(c.items(),key=str): print(v,k)
print('non2xx',sum(not(200<=(x['status'] or 0)<300) for x in s),'error',sum(bool(x['error']) for x in s))
print('ok',collections.Counter(str(x['ok']) for x in s))
print('ts',s[0]['ts'],s[-1]['ts'])
def names(x):
  t=json.dumps(x['rate'])
  return t
print('rate type',type(s[5]['rate']).__name__)
pol=collections.defaultdict(set); 
for x in s:
  ra=x['rate']
  if isinstance(ra,dict): pol[(shape(x),str(ra.get('policy')))].add(re.sub(r'"(state|.*state.*)": "[^"]*"','',json.dumps({k:v for k,v in ra.items() if 'state' not in k.lower()})))
  else: pol[(shape(x),'?')].add(str(ra)[:200])
for k,v in pol.items(): print(k,len(v),[a[:400] for a in list(v)[:2]])
