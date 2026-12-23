#!/usr/bin/env python3
"""Every ticked token in a live entry's or invariant's Pinned line that looks like a test name:
is it a fn, a prefix of fns, a string (a table row's label), or only words in a comment?"""
import re,glob,subprocess,collections
src='\n'.join(open(f,encoding='utf-8',errors='replace').read() for f in subprocess.run(['git','ls-files','crates'],capture_output=True,text=True).stdout.split() if f.endswith('.rs'))
fns=set(re.findall(r'fn (\w+)',src)); T=collections.Counter(); odd=[]
def chk(k,p):
    for t in re.findall(r'`([^`]+)`',p):
        t=t.split('::')[-1]
        if '/' in t or '.' in t or not re.fullmatch(r'[a-z0-9_]+',t) or '_' not in t: continue
        if t in fns: T['fn']+=1
        elif any(f.startswith(t) for f in fns): T['prefix']+=1
        elif re.search(r'["\']%s'%t,src): T['row label']+=1; odd.append((k,t,'label'))
        elif t in src: T['other']+=1; odd.append((k,t,'other'))
        else: T['absent from crates']+=1; odd.append((k,t,'absent'))
for f in ['AGENTS.md']+sorted(glob.glob('decisions/*.md')):
    for l in open(f):
        m=re.match(r'- \*\*(C\d+) — ',l)
        if m and '*Pinned:*' in l: chk(m.group(1),l.split('*Pinned:*')[1])
print(T); print(*odd,sep='\n')
