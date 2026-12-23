"""Print issues (body and comments) from the fetched json: issue.py N [N..] [--max bytes]"""
import json,sys
a=sys.argv[1:];m=100000
if '--max' in a: i=a.index('--max');m=int(a[i+1]);a=a[:i]
I={x['number']:x for x in json.load(open('/tmp/claude-1001/s/144213572588/scratchpad/issues/issues.json'))}
for n in a:
    x=I[int(n)];print(f"##### {n} {x['state']} {x['createdAt'][:16]} {x['closedAt']} {x['title']}")
    t=x['body']+''.join(f"\n--- {c['author']['login']} {c['createdAt'][:16]}\n{c['body']}" for c in x['comments'])
    print(t[:m])
