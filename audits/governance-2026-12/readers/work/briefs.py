#!/usr/bin/env python3
"""briefs.py: the largest size each brief reached, by the week it was added; share within 500 bytes under C174's 8,000."""
import subprocess,collections,statistics
g=lambda *a:subprocess.run(['git',*a],capture_output=True,text=True).stdout
S=collections.defaultdict(int);F={}
for r in g('log','--no-merges','--reverse','--raw','--no-abbrev','--format=\x01%as %ad','--date=format:%G-W%V','--since=2026-10-15','--',':(top)roadmap/briefs').split('\x01')[1:]:
    d,*L=r.strip().split('\n');w=d.split()[1]
    for l in L:
        if not l.startswith(':'): continue
        m,p=l.split('\t',1);sha=m.split()[3];p=p.split('\t')[-1]
        if 'PROMPT' in p or 'prompt' in p or 'TEMPLATE' in p or not p.endswith('.md') or set(sha)=={'0'}: continue
        F.setdefault(p,w);S[p]=max(S[p],int(g('cat-file','-s',sha)))
W=collections.defaultdict(list)
for p,w in F.items(): W[w].append(S[p])
for w,v in sorted(W.items()): print(w,len(v),'median peak',int(statistics.median(v)),'over 8000:',sum(x>8000 for x in v),'7500-8000:',sum(7500<=x<=8000 for x in v))
