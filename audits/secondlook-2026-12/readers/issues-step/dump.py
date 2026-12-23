import json,sys
d=json.load(open('../data/open-issues.json'))
s=sorted([i for i in d if any(l['name']=='trigger:step' for l in i['labels'])],key=lambda i:i['number'])
want=[int(a) for a in sys.argv[1:]]
for i in s:
    if i['number'] in want:
        print('\n=====',i['number'],i['title'],i['createdAt'][:10],[l['name'] for l in i['labels']]);print(i['body'])
        for c in i['comments']: print('--- comment',c['createdAt'][:10],(c.get('author') or {}).get('login'));print(c['body'])
