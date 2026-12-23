#!/usr/bin/env python3
"""Every saved review ever added under roadmap/reviews/ since 2026-11-09, grouped by step stem and by kind."""
import subprocess,re,collections
o=subprocess.run(['git','log','--reverse','--diff-filter=A','--name-only','--format=@%h %cs %s','--','roadmap/reviews/'],capture_output=True,text=True).stdout
g=collections.defaultdict(list); cur=None
for l in o.splitlines():
    if l.startswith('@'): cur=l[1:]; continue
    if not l.strip(): continue
    n=l.split('/')[-1][:-3]
    m=re.match(r'(.+?)(-fixes(?:-?\d+)?|-brief(?:-\d+)?|-round-?\d+|-r\d+)*-([0-9a-f]{6,10})$',n)
    stem=m.group(1) if m else n
    kind='brief' if '-brief' in n else 'build'
    g[(stem,kind)].append((n,cur[:20]))
for k,v in sorted(g.items(),key=lambda x:x[1][0][1][10:]):
    lim=1 if k[1]=='brief' else 3
    if len(v)>lim: print(len(v),k); [print('     ',a,'|',b) for a,b in v]
print('stems',len(g))
