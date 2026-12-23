import json,re,sys
B='runs/overnight-2026-12-22/secondlook/'
o=json.load(open(B+'data/open-issues.json'));c=json.load(open(B+'notdoing-b/closed-full.json'))
w1,w2=140,260
for p in sys.argv[1:]:
  r=re.compile(p,re.I);print('##',p)
  for st,l in(('open',o),('CLOSED',c)):
   for i in l:
    t=[('title',i['title']),('body '+i['createdAt'][:10],i['body'] or '')]+[('c '+m['createdAt'][:10],m['body']) for m in i['comments']]
    for w,s in t:
      for m in list(r.finditer(s))[:2]: print(' ',st,i['number'],w,'|',s[max(0,m.start()-w1):m.end()+w2].replace('\n',' '))
