"""What "a held entry is one line" would move, and who cites it from elsewhere.
Run from the worktree root: python3 -I audits/governance-2026-12/challengers/cases/held.py [--sample]
A pinned file is matched by the path written, from the tree, from crates/, or as a path's tail."""
import re,glob,subprocess,random,sys
ents={}
for f in ['AGENTS.md']+sorted(glob.glob('decisions/*.md')):
    live=open(f).read().split('\n## Retired')[0]
    for m in re.finditer(r'^- \*\*(C\d+) — (.*?)\*\*(.*)$',live,re.M):
        ents[m.group(1)]=(f,m.group(2),m.group(3))
held={k:v for k,v in ents.items() if '*Pinned:* nothing yet' not in v[2]}
files=subprocess.run(['git','ls-files'],capture_output=True,text=True).stdout.split('\n')
SKIP=('audits/','decisions/','roadmap/','search/','AGENTS.md','HISTORY.md','RUN-LEDGER.md','SEAT-LEDGER.md')
texts={}
for p in files:
    if not p or p.startswith(SKIP): continue
    try: texts[p]=open(p,encoding='utf8').read()
    except Exception: pass
body=0;why=0;n_else=0;pairs=0;nocite=0;uncited_pin=[];two=0
rows=[]
for k,(f,h,t) in held.items():
    b,_,rest=t.partition('*Why:*'); w,_,pin=rest.partition('*Pinned:*')
    body+=len(b.encode());why+=len(w.encode())
    pins=[x for x in re.findall(r'`([^`]+)`',pin) if '/' in x or re.search(r'\.(rs|sh|py|toml|yml|md|json)$',x)]
    hold=[p for p in texts for x in pins if p==x or p.endswith('/'+x.rstrip('/')) or p.startswith(x) or p.startswith('crates/'+x)]
    cit=[p for p in texts if re.search(r'\b'+k+r'\b',texts[p])]
    other=[p for p in cit if p not in hold]
    if other: n_else+=1
    pairs+=len(other)
    if hold and not any(p in cit for p in hold): uncited_pin.append(k)
    if len(set(hold))>1: two+=1
    rows.append((k,f,len(b.encode()),len(w.encode()),len(set(hold)),len(cit),len(other)))
print('live',len(ents),'held',len(held))
print('bytes between headline and Why:',body,' bytes of Why:',why)
print('held entries cited by a file that is no pinned holder:',n_else,' such (file, entry) pairs:',pairs)
print('held entries none of whose pinned files names the id:',len(uncited_pin),' '.join(uncited_pin))
print('held entries with more than one holder file:',two)
if '--sample' in sys.argv:
    random.seed(20261223)
    for k in sorted(random.sample(sorted(held,key=lambda k:int(k[1:])),10),key=lambda k:int(k[1:])): print([r for r in rows if r[0]==k][0])
