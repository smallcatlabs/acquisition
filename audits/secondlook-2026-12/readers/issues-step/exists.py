# every path, backticked identifier and ruling id of each issue (body + comments): is it in the tree at each ref?
import json,re,subprocess,sys
W='.'
def git(*a): return subprocess.run(['git','-C',W,*a],capture_output=True,text=True,errors='replace').stdout
refs=['e48b4fce4','origin/main','main']
files={r:git('ls-tree','-r','--name-only',r).split('\n') for r in refs}
blob={}
for r in refs:
    blob[r]=git('grep','-hI','-e','','--full-name',r,'--','crates','tools','.github','decisions','docs','AGENTS.md','README.md','CLI-REFERENCE.md','MCP-REFERENCE.md','Cargo.toml','clippy.toml','.claude','roadmap/README.md','RUN-LEDGER.md','.cargo','.config','search/trade-query/data')
live=set(re.findall(r'^- \*\*(C\d+) —',blob['main'],re.M))
out={}
for i in sorted(json.load(open('../data/open-issues.json')),key=lambda i:i['number']):
    if not any(l['name']=='trigger:step' for l in i['labels']): continue
    t=i['body']
    toks=set()
    for x in re.findall(r'`([^`\n]+)`',t): toks.add(x.strip())
    for x in re.findall(r'\b[\w./-]+/[\w.-]+\.(?:rs|py|sh|md|toml|yml|json|js|sql|txt)\b',t): toks.add(x)
    miss=[]
    for x in sorted(toks):
        if re.fullmatch(r'[0-9a-f]{7,10}',x):
            if not git('cat-file','-t',x).strip(): miss.append((x,'no such commit'))
            continue
        if ' ' in x: continue
        isfile=re.search(r'\.(rs|py|sh|md|toml|yml|json|js|sql|txt)$',x)
        res=[]
        for r in refs:
            if isfile: ok=any(f==x or f.endswith('/'+x) for f in files[r])
            else:
                k=re.split(r'::|\(',x.rstrip('()'))
                k=[p for p in k if p]
                last=k[-1] if k else x
                ok=last.strip('.') in blob[r] or any(('/'+x.strip('/')+'/') in '/'+f for f in files[r])
            res.append('y' if ok else 'n')
        if 'n' in res[1:]: miss.append((x,''.join(res)))
    rul=sorted({c for c in re.findall(r'\bC\d+\b',t)} - live)
    print(i['number'],'MISSING(e48/origin/main):',miss,'| rulings not live on main:',rul)
