import json,sys
D='runs/overnight-2026-12-22/secondlook/data/open-issues.json'
d={i['number']:i for i in json.load(open(D))}
for n in map(int,sys.argv[1:]):
    i=d[n];print('=====',n,i['title'],i.get('createdAt'),[l['name'] for l in i['labels']]);print(i['body'])
    for c in i['comments']:print('--- comment',c.get('createdAt'),c['author']['login']);print(c['body'])
