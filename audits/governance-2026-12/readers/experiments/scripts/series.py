#!/usr/bin/env python3
"""Sizes of the governance text at every first-parent commit since 2026-08-16.
Run from the worktree root: python3 -I <this> > tables/series.tsv
Paths before the root swap are read under spikes/rust-playground/.
live/retired entries: bullets '- **C<n>' above/below a '## Retired' heading, in
decisions/*.md, AGENTS.md and CONTEXT.md."""
import subprocess,re,sys
def git(*a): return subprocess.run(['git',*a],capture_output=True,text=True,check=True).stdout
P='spikes/rust-playground/'
commits=[l.split('|') for l in git('log','--first-parent','--reverse','--since=2026-08-16','--format=%H|%cI','HEAD').splitlines()]
cat=subprocess.Popen(['git','cat-file','--batch'],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
cache={}
def entries(sha):
    if sha in cache: return cache[sha]
    cat.stdin.write((sha+'\n').encode());cat.stdin.flush()
    n=int(cat.stdout.readline().split()[2]);t=cat.stdout.read(n).decode();cat.stdout.read(1)
    live=ret=0;inret=False
    for l in t.splitlines():
        if l.startswith('## '): inret=l.strip().lower().startswith('## retired')
        if re.match(r'- \*\*C\d+',l):
            if inret: ret+=1
            else: live+=1
    cache[sha]=(live,ret);return cache[sha]
cols=['agents','context','decisions','process','road','ledger','skills','checklist','briefs','reviews','briefs_reviews_files','audits','slices','checks','breakers','bothy','gate','testing_notes','rs_src','rs_tests','live','retired']
print('\t'.join(['commit','time']+cols))
last=None
for h,t in commits:
    m=dict.fromkeys(cols,0)
    for l in git('ls-tree','-r','-l',h).splitlines():
        meta,path=l.split('\t',1);_,_,sha,sz=meta.split()
        if sz=='-':continue
        sz=int(sz)
        if path.startswith(P): p=path[len(P):]
        elif path.startswith(('spikes/','src/','deps/','docs/')): continue
        else: p=path
        def add(k): m[k]+=sz
        if p=='AGENTS.md': add('agents')
        elif p=='CONTEXT.md': add('context')
        elif p.startswith('decisions/'):
            add('decisions')
            if p=='decisions/process.md': add('process')
        elif p=='roadmap/README.md': add('road')
        elif p=='roadmap/LEDGER.md': add('ledger')
        elif p.startswith('.claude/skills/') and p.endswith('.md'): add('skills')
        elif p=='REVIEW-CHECKLIST.md': add('checklist')
        elif p.startswith('roadmap/briefs/'): add('briefs');m['briefs_reviews_files']+=1
        elif p.startswith('roadmap/reviews/'): add('reviews');m['briefs_reviews_files']+=1
        elif p.startswith('audits/'): add('audits')
        elif re.fullmatch(r'[A-Z-]+-SLICE\.md',p): add('slices')
        elif re.fullmatch(r'tools/.*breakers.*\.sh',p): add('breakers')
        elif re.fullmatch(r'tools/[a-z]+-check\.sh',p): add('checks')
        elif p.startswith('tools/bothy'): add('bothy')
        elif p=='tools/gate.sh': add('gate')
        elif p=='TESTING-NOTES.md': add('testing_notes')
        elif p.endswith('.rs') and (p.startswith('acquisition-') or p.startswith('crates/')):
            add('rs_tests' if '/tests' in p else 'rs_src')
        if p in('AGENTS.md','CONTEXT.md') or p.startswith('decisions/'):
            a,b=entries(sha);m['live']+=a;m['retired']+=b
    row=[m[c] for c in cols]
    if row!=last: print('\t'.join([h[:9],t]+[str(x) for x in row]))
    last=row
