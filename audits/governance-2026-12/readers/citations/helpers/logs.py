import json,subprocess,re,concurrent.futures as cf,collections
S='/tmp/claude-1001/s/144213572588/scratchpad/readers/citations/'
R=[]
for w in('gate-linux.yml','gate-windows.yml'):
    for x in json.load(open(S+'fail-%s.json'%w)): R.append((w,x))
def g(t):
    w,x=t
    p=subprocess.run(['gh','run','view',str(x['databaseId']),'--log-failed'],capture_output=True,text=True,errors='replace')
    o=re.sub(r'\x1b\[[0-9;]*m','',p.stdout)
    f=sorted(set(re.findall(r'(?:FAIL|TIMEOUT|SIGABRT|ABORT) \[[^\]]*\]\s+(?:\([^)]*\)\s*)?(\S+ \S+)',o)))
    old=sorted(set(re.findall(r'test (\S+) \.\.\. FAILED',o)))
    ad=sorted(set(re.findall(r'RUSTSEC-\d+-\d+',o)))
    er=sorted(set(re.findall(r'error(?:\[\w+\])?: ([^\n]{0,110})',o)))[:4]
    return dict(w=w,d=x['createdAt'][:10],sha=x['headSha'][:8],br=x['headBranch'],fail=f or old,adv=ad,err=er,n=len(o),e=p.stderr[:80])
with cf.ThreadPoolExecutor(6) as e: out=list(e.map(g,R))
json.dump(out,open(S+'cilogs.json','w'),indent=0)
print(len(out),sum(x['n']==0 for x in out),collections.Counter(x['e'] for x in out if x['n']==0))
t=collections.Counter(f.split('::')[-1] for x in out for f in x['fail']); print(len(t)); print(*[f'{v} {k}' for k,v in t.most_common(70)],sep='\n')
