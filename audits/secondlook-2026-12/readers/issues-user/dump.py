import json,sys
d=json.load(open('runs/overnight-2026-12-22/secondlook/data/open-issues.json'))
s=[i for i in d if any(l['name'] in('trigger:user','trigger:seat') for l in i['labels'])]
s.sort(key=lambda i:i['number'])
from collections import Counter
print(Counter(l['name'] for i in s for l in i['labels']),len(s))
for i in s:
    print('='*20,i['number'],i['title'],'|',[l['name'] for l in i['labels']],i['createdAt'][:10],'upd',i['updatedAt'][:10])
    print(i['body'])
    for c in i['comments']:
        print('--- comment',c['createdAt'][:16],(c.get('author')or{}).get('login'));print(c['body'])
