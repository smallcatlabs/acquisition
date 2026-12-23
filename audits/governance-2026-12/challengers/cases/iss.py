import json,sys
I={i['number']:i for i in json.load(open('/tmp/claude-1001/s/144213572588/scratchpad/issues/issues.json'))}
n=int(sys.argv[2]) if sys.argv[1]=='-c' else 0
nums=sys.argv[3:] if sys.argv[1]=='-c' else sys.argv[1:]
cap=n or 2500
for x in nums:
    i=I[int(x)]
    print('=====',x,i['title'],i['state'],[l['name'] for l in i['labels']],i['createdAt'][:16],(i['closedAt'] or '')[:16])
    print(i['body'][:cap])
    for c in i['comments']:
        print('--c',c['createdAt'][:16]); print(c['body'][:cap])
