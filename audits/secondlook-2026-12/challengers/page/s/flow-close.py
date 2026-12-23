"""Flow over the last 14 and 30 days. usage, from the worktree: python3 -I flow.py [today]"""
import subprocess,re,sys,os,json,datetime,difflib
here=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,here);import churn
g=lambda *a:subprocess.run(['git',*a],capture_output=True,text=True).stdout
today=datetime.date.fromisoformat(sys.argv[1]) if len(sys.argv)>1 else datetime.date.today()
def reg(c):
    E=set();R=set();N=[]
    for p in g('ls-tree','--name-only',c,'AGENTS.md','decisions/').split():
        if not p.endswith('.md'): continue
        sec=''
        for e in re.split(r'\n(?=## |- )',g('show',f'{c}:{p}')):
            if e.startswith('## '): sec=e[3:].split('\n')[0]
            m=re.match(r'- \*\*(C\d+) — ',e)
            if m: (R if '*Held by:*' in e else E).add(m[1])
            elif e.startswith('- ') and sec=='Not doing': N.append(' '.join(e.split('\n\n')[0].split()))
    return E,R,N
steps=[];churn.START=str(today-datetime.timedelta(80));C=[]
churn.SWAP=set(g('log','--format=%H','playground-end..HEAD').split())
prod={c['h']:sum(c['k']['product'][:2]) if 'product' in c['k'] else 0 for c in churn.walk()}
for r in g('log','origin/main','--no-merges',f'--since={churn.START}','--name-only','--format=%x01%H%x02%at%x02%ct%x02%s%x02%b%x02').split('\x01')[1:]:
    h,a,ct,s,b,f=r.split('\x02');C.append((h,int(a),int(ct),s,b,f.split()))
for i,(h,a,ct,s,b,_) in enumerate(C):
    m=re.search(r'^Step: *(\S+)',b,re.M)
    if not m: continue
    sid=m[1].strip('.,');iss=re.search(r'^[a-z]+-(\d{2,3})$',sid);pat=re.compile(re.escape(sid)+r'(?![\w-]*\w-)(?!\d)');P=0
    for h2,a2,_,s2,b2,fs in C[i:]:
        if a-a2>45*86400: continue
        if (re.search(r'[\d-]',sid) and pat.search(s2+' '+b2)) or any(x.startswith((f'roadmap/briefs/{sid}.',f'roadmap/briefs/{sid}-',f'roadmap/reviews/{sid}-')) for x in fs) or (iss and re.search('#'+iss[1]+r'\b',s2)): P+=(prod.get(h2,0) if h2==h else 0)
    steps.append((ct,sid,P))
I=json.loads(subprocess.run(['gh','issue','list','--state','all','--limit','2000','--json','number,createdAt,closedAt,stateReason'],capture_output=True,text=True).stdout)
E1,R1,N1=reg('origin/main')
for d in (14,30):
    s=today-datetime.timedelta(d);t0=datetime.datetime.combine(s,datetime.time()).timestamp()
    c0=g('rev-list','-1','--first-parent',f'--before={s}T00:00','origin/main').strip();E0,R0,N0=reg(c0)
    gone=[x for x in N0 if x not in N1];new=[x for x in N1 if x not in N0];am=0
    for x in list(gone):
        m=max(new,key=lambda y:difflib.SequenceMatcher(None,x,y,autojunk=False).ratio(),default=None)
        if m and difflib.SequenceMatcher(None,x,m,autojunk=False).ratio()>=.55: gone.remove(x);new.remove(m);am+=1
    ts=lambda z:datetime.datetime.fromisoformat(z.replace('Z','+00:00')).timestamp()
    W=[x for x in steps if x[0]>=t0]
    print(f'last {d} days (from {s} 00:00 local, base {c0[:9]}): rulings added {len((E1|R1)-(E0|R0))}, retired {len(R1-R0)}, vanished {len((E0|R0)-(E1|R1))}; '
          f'Not doing added {len(new)}, removed {len(gone)}, reworded {am}; issues opened {sum(ts(x["createdAt"])>=t0 for x in I)}, closed {sum(bool(x["closedAt"]) and ts(x["closedAt"])>=t0 for x in I)} (not planned {sum(bool(x["closedAt"]) and ts(x["closedAt"])>=t0 and x["stateReason"]=="NOT_PLANNED" for x in I)}); '
          f'steps closed {len(W)}, with product src lines changed {sum(x[2]>0 for x in W)}')
    if d==14: print('  steps with none:',[x[1] for x in W if not x[2]])
