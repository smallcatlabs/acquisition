"""Print issues whole, with comments: issue.py N [N...]"""
import json,sys
I={i['number']:i for i in json.load(open('/tmp/claude-1001/s/144213572588/scratchpad/issues/issues.json'))}
for n in map(int,sys.argv[1:]):
    i=I[n]; print('=====',n,i['title'],'|',i['createdAt'][:16],i['closedAt'],[l['name'] for l in i['labels']]); print(i['body'])
    for c in i['comments']: print('--- comment',c['createdAt'][:16]); print(c['body'])
