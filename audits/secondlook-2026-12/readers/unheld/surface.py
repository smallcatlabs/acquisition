"""Verbs, flags and MCP tools against seat calls (every calls*.csv in history), the run ledger, the live driver, tonight's download and the player walk."""
import shlex,csv,io,json,re,subprocess,collections
R='.'
O='runs/overnight-2026-12-22'
g=lambda *a:subprocess.run(['git','-C',R,*a],capture_output=True,text=True,errors='replace').stdout
ref=open(R+'/CLI-REFERENCE.md').read()
verbs={}
for b in re.split(r'\n## ',ref)[1:]:
    n=re.match(r'`(.*?)`',b)[1]; opts=re.findall(r'^\s+(?:-\w, )?(--[a-z-]+)',b.split('Options:')[-1],re.M) if 'Options:' in b else []
    verbs[n]=set(opts)-{'--help'}
names=sorted((v for v in verbs if v!='acq'),key=len,reverse=True); glob=verbs['acq']
paths=sorted({p for p in g('log','--no-renames','--format=','--name-only','--diff-filter=A','--','*calls*.csv').split('\n') if p})
V=collections.Counter();F=collections.defaultdict(collections.Counter);T=collections.Counter();TA=collections.defaultdict(collections.Counter);src=collections.defaultdict(set);bad=[];tot=0;seen=set();dup=[]
def cli(args,s):
    pos=[a for a in args if not a.startswith('-')]
    v=None
    for n in names:
        w=n.split()[1:]
        if [a for a in args if not a.startswith('-')][:len(w)]==w: v=n;break
    if not v: return
    if '--help' in args or '-h' in args: V[v+' (help)']+=1; return
    V[v]+=1;src[v].add(s)
    for a in args:
        if a.startswith('--'): F[v][a.split('=')[0]]+=1
for p in paths:
    h=g('log','-1','--no-renames','--diff-filter=AM','--format=%h','--',p).strip()
    t=g('show',f'{h}:{p}')
    if 'governance' in p or 'reading-2026-11' in p: continue
    b_=re.sub(r'^#.*\n','',t,flags=re.M)
    if b_ in seen: dup.append(p); continue
    seen.add(b_)
    t='\n'.join(l for l in t.split('\n') if not l.startswith('#'))
    k=0
    for r in csv.DictReader(io.StringIO(t)):
        tot+=1;k+=1
        if r.get('surface')=='mcp': r['tool']=r['verb_or_tool'].split()[0]
        if r.get('tool'):
            T[r['tool']]+=1;src['mcp:'+r['tool']].add(p)
            try: 
                for a in json.loads(r['args'] or '{}'): TA[r['tool']][a]+=1
            except Exception: bad.append((p,r.get('n')))
        else:
            a=r.get('args') or r.get('command') or r.get('argv') or ''
            try: a=json.loads(a)
            except Exception:
                try: a=shlex.split(a)
                except Exception: a=a.split()
            if not isinstance(a,list): bad.append((p,r.get('n'),str(a)[:40])); continue
            if a and a[0]=='acq': a=a[1:]
            if a: cli(a,p)
    if k==0: bad.append(p)
if __name__=='__main__':
    print(len(seen),'distinct tool-call files of',len(paths),'paths; same content',dup,';',tot,'calls;',sum(V.values()),'to a verb;',sum(T.values()),'to a tool; unread',bad[:8],len(bad))
    led=open(R+'/RUN-LEDGER.md').read(); drv=open(R+'/tools/tracer-rung.sh').read()+open(R+'/tools/preflight.sh').read()
    dl=open(O+'/download/run.sh').read(); walk=g('show','origin/study/player:audits/player-2026-12/walk.py')+g('show','origin/study/player:audits/player-2026-12/NOTE-LONG.md'); rd=open(R+'/README.md').read()
    def hits(v,t):
        s=v[4:]; return len(re.findall(r'(?:acq"?|\$\{?ACQ\}?"?|\$B/acq|ACQ\]?,?)[ ,]+(?:--json )?["\']?'+re.escape(s).replace(r'\ ',r'["\']?,? ["\']?')+r'\b',t))
    par={n for n in names if any(m.startswith(n+' ') for m in names)}
    print('verb seats(files) help ledger driver download walk readme')
    for v in sorted(names):
        print(v,'*parent' if v in par else '',V[v],f'({len(src[v])})',V[v+' (help)'],hits(v,led),hits(v,drv),hits(v,dl),hits(v,walk),hits(v,rd))
    print('\nflags never passed in a seat call:')
    for v in sorted(names):
        m=[f for f in sorted(verbs[v]) if not F[v][f]]
        if m and v not in par: print(v,len(verbs[v]),m)
    print('\nglobal',{f:sum(F[v][f] for v in F) for f in glob})
    mcp=open(R+'/MCP-REFERENCE.md').read()
    for b in re.split(r'\n### ',mcp)[1:]:
        n=re.match(r'`(.*?)`',b)[1];ar=re.findall(r'^- `(\w+)`',b,re.M)
        print(n,T[n],f"({len(src['mcp:'+n])})",'never passed:',[a for a in ar if not TA[n][a]])
    print('tools called no longer in reference',{t:c for t,c in T.items() if f'### `{t}`' not in mcp})
