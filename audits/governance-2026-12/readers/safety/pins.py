"""Every test name (snake_case, backticked, 3+ words) in a ruling's or an invariant's `*Pinned:*`
text: does a `fn <name>` or the string (a wire-table row) stand in the tree?  Run from the root:
python3 -I audits/governance-2026-12/readers/safety/pins.py"""
import re,subprocess,glob
src=subprocess.run(['git','grep','-hoE',r'\b[a-z][a-z0-9_]{9,}\b','--','crates/*.rs','tools/*','crates/**/*.toml'],capture_output=True,text=True).stdout.split()
words=set(src)
ent=[]
for f in ['AGENTS.md']+sorted(glob.glob('decisions/*.md')):
    t=open(f).read()
    live=t.split('\n## Not doing')[0] if f!='AGENTS.md' else t
    for m in re.finditer(r'^- \*\*(C\d+) — (.*?)(?=^- \*\*|\n\n|\Z)',live,re.M|re.S): ent.append((m[1],m[2],f))
    if f=='AGENTS.md':
        inv=t.split('## Invariants')[1].split('## Hard rules')[0]
        for m in re.finditer(r'^(\d)\. (.*?)(?=^\d\. |\Z)',inv,re.M|re.S): ent.append(('Inv'+m[1],m[2],f))
none=names=miss=0; tot=0; missing=[]; nonel=[]; files_bad=[]
for i,b,f in ent:
    tot+=1
    if '*Pinned:*' not in b: nonel.append(i+'(no field)'); continue
    p=b.split('*Pinned:*')[1]
    if re.match(r'\s*nothing yet',p): nonel.append(i)
    for n in re.findall(r'`([a-z][a-z0-9_]*(?:_[a-z0-9]+){2,})_?`',p):
        names+=1
        if n not in words and not any(w.startswith(n) for w in words): missing.append((i,n))
    for n in re.findall(r'`([\w./-]+\.(?:rs|sh|py|toml))`',p):
        if not subprocess.run(['git','ls-files','*'+n],capture_output=True,text=True).stdout: files_bad.append((i,n))
print('entries',tot,'| pinned to nothing',len(nonel),'| test names',names,'| names absent',len(missing),missing,'| files absent',files_bad)
print('nothing:',' '.join(nonel))
