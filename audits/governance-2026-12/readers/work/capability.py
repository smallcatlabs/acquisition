#!/usr/bin/env python3
"""capability.py: surface counts at each week's end and what each week added or dropped.
verbs = '## `acq ...`' heads of CLI-REFERENCE.md (groups included); flags = distinct (verb, --flag)
pairs there, the global ones once per verb if printed; tools and tool parameters from
MCP-REFERENCE.md; pages = GET routes of acq web that are no asset; desktop js+rs lines.
Before the CLI reference exists (2026-09-10) clap's enums are not counted: '-'."""
import subprocess,datetime,re
TOP=subprocess.run(['git','rev-parse','--show-toplevel'],capture_output=True,text=True).stdout.strip()
g=lambda *a:subprocess.run(['git','-C',TOP,*a],capture_output=True,text=True).stdout
prev=None;d=datetime.date(2026,8,24)
print('week_end   verbs flags tools params pages | commits  +verbs -verbs +flags -flags +tools +params +pages')
while d<=datetime.date(2026,12,28):
    c=g('rev-list','-1',f'--before={d}T00:00','HEAD','--','spikes/rust-playground','crates','AGENTS.md').strip()
    P='' if g('ls-tree',c,'crates') else 'spikes/rust-playground/'
    s=lambda f:g('show',f'{c}:{P}{f}')
    V=set();F=set();v=None
    for l in s('CLI-REFERENCE.md').splitlines():
        m=re.match(r'## `(acq[^`]*)`',l)
        if m: v=m.group(1);V.add(v)
        m=re.match(r'\s+(?:-\w, )?(--[a-z][a-z-]*)',l)
        if m and v and m.group(1) not in('--help','--version'): F.add((v,m.group(1)))
    T=set();Q=set();t=None
    for l in s('MCP-REFERENCE.md').splitlines():
        m=re.match(r'###? `([a-z_]+)`',l)
        if m: t=m.group(1);T.add(t)
        m=re.match(r'\s*[-|] ?`([a-z_]+)`',l)
        if m and t:Q.add((t,m.group(1)))
    W=set(re.findall(r'\.route\("([^"]+)", get',s('crates/acquisition-cli/src/web/mod.rs') or s('crates/acquisition-cli/src/web.rs')))
    W={x for x in W if '/assets' not in x}
    n=g('rev-list','--count','--no-merges',f'--since={d-datetime.timedelta(7)}T00:00',f'--until={d}T00:00','HEAD').strip()
    cur=(V,F,T,Q,W)
    p=prev or (set(),)*5
    print(d-datetime.timedelta(1),*(f'{len(x):5}' for x in cur),'|',f'{n:>5}',f'  +{len(V-p[0])} -{len(p[0]-V)}  +{len(F-p[1])} -{len(p[1]-F)}  +{len(T-p[2])}  +{len(Q-p[3])}  +{len(W-p[4])}  ',' '.join(sorted(x[4:] for x in V-p[0]))[:110] if prev and prev[0] else '')
    prev=cur;d+=datetime.timedelta(7)
