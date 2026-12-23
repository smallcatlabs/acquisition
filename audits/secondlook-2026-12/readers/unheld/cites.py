"""Citations of each unheld ruling by kind of place. Tree = origin/main worktree, registry excluded; commits, issues to today."""
import json,re,subprocess,collections,datetime
from entries import unheld,R
import iss
tree=collections.defaultdict(collections.Counter)
kind=lambda p: ('test' if '/tests/' in p or p.endswith('tests.rs') else 'code') if p.startswith('crates/') else 'tool/hook/CI' if p.startswith(('tools/','.github','.githooks')) else 'skill' if p.startswith('.claude/') else 'brief/prompt' if p.startswith('roadmap/briefs') else 'record' if p.startswith(('audits/','roadmap/','HISTORY','RUN-L','SEAT-L','search/','docs/')) else 'other doc'
U=[e['id'] for e in unheld()]
o=subprocess.run(['git','-C',R,'grep','-noE',r'\bC[0-9]+\b','--','.',':!decisions',':!audits/lanes-2026-12'],capture_output=True,text=True,errors='replace').stdout
for l in o.split('\n'):
    m=l.rsplit(':',2)
    if len(m)==3 and m[2] in U: 
        if m[0]=='AGENTS.md':
            s=open(R+'AGENTS.md').read().split('\n')[int(m[1])-1]
            if s.startswith('- **C'): continue
        tree[m[2]][kind(m[0])]+=1
log=[c.strip() for c in open('log.txt').read().split('\x01') if c.strip()]
cut=(datetime.date(2026,12,23)-datetime.timedelta(60)).isoformat()
P=json.load(open('papers.json'))
print('id','code test tool/hook/CI skill brief/prompt other record | commits60 commitsAll | reviews briefs | issues',sep='\t')
for u in U:
    rx=re.compile(rf'\b{u}\b')
    c60=sum(1 for c in log if rx.search(c) and c.split()[1]>=cut);ca=sum(1 for c in log if rx.search(c))
    rv=sum(1 for p in P if '/reviews/' in p['path'] and rx.search(p['text']));br=sum(1 for p in P if '/briefs/' in p['path'] and rx.search(p['text']))
    isn=sum(1 for i in iss.R if any(rx.search(t) for _,_,t in iss.texts(i)))
    t=tree[u];print(u,*[t[k] for k in ['code','test','tool/hook/CI','skill','brief/prompt','other doc','record']],'|',c60,ca,'|',rv,br,'|',isn,sep='\t')
