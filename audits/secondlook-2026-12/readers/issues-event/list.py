import json,sys
d=json.load(open('../data/open-issues.json'))
print(len(d),d[0].keys())
c={}
for i in d:
  L=[l['name'] if isinstance(l,dict) else l for l in i['labels']]
  for t in ['live','gui','consumer','ci','ruling']:
    if 'trigger:'+t in L: c.setdefault(t,[]).append(i)
for t,v in c.items(): print(t,len(v),[x['number'] for x in v])
if len(sys.argv)>1:
  for t in sys.argv[1:]:
    for i in c[t]:
      print('\n=====',t,i['number'],i['title'],i.get('createdAt'),[l['name'] if isinstance(l,dict) else l for l in i['labels']]);print(i['body'])
      for k in i.get('comments',[]): print('--- comment',k.get('createdAt'),(k.get('author') or {}).get('login') if isinstance(k.get('author'),dict) else '');print(k['body'])
