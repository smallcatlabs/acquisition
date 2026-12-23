"""Real-API sends in every journal under the main checkout's runs/ and target/dev-logs/, each send once
(key: instant, pid, method, path), mock journals and the C++ app's captures left out.
usage: python3 -I journals.py      (prints counts only, no path that names an account or a tab)"""
import json,os,re,collections,subprocess
# the journals are gitignored and lie in the main checkout: ACQ_MAIN names it, else it is found from git
M=(os.environ.get('ACQ_MAIN') or os.path.dirname(subprocess.run(['git','rev-parse','--path-format=absolute','--git-common-dir'],capture_output=True,text=True).stdout.strip()))+'/'
S={};files=0
for r in('runs','target/dev-logs'):
    for d,_,F in os.walk(M+r):
        if '/mock' in d or '/secondlook' in d: continue
        for f in F:
            if f!='sends.jsonl': continue
            files+=1
            for l in open(os.path.join(d,f),errors='replace'):
                try: x=json.loads(l)
                except ValueError: continue
                if 'method' in x: S[x['ts'],x['pid'],x['method'],x['path']]=x
V=sorted(S.values(),key=lambda x:x['ts'])
C=collections.Counter
print('journal files',files,'| distinct sends',len(V),'| first',V[0]['ts'],'| last',V[-1]['ts'])
print('by method',dict(C(x['method'] for x in V)))
print('by status',dict(C(str(x['status']) for x in V)))
CF=re.compile(r'cloudflare|cf-ray|cf-mitigated|just a moment|attention required',re.I)
print('rows whose text names Cloudflare',sum(bool(CF.search(json.dumps(x))) for x in V),
      '| of them answered 2xx',sum(bool(CF.search(json.dumps(x))) and bool(x['ok']) for x in V))
print('not 2xx, by day, method, status, route class:')
for k,n in sorted(C((x['ts'][:10],x['method'],str(x['status']),x['route'].split('@')[0]) for x in V if not(x['status'] and 200<=x['status']<300)).items()): print('  ',*k,n)
print('sends by UTC day:',' '.join(f'{k}:{n}' for k,n in sorted(C(x['ts'][:10] for x in V).items())))
print('the daemon\'s own verdict on a bad answer (field shape):',dict(C(str(x.get('shape')) for x in V if not x['ok'])))
