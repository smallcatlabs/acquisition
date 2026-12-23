#!/usr/bin/env python3
"""checks.py: for each numbered check in the header of tools/{arch,docs,trade}-check.sh, and each
gate.sh stage name, the commit where it first and last stood, and its subject."""
import subprocess,re
def git(*a): return subprocess.run(['git',*a],capture_output=True,text=True,cwd='../../../..').stdout
def hist(path):
    rows=[]
    for p in ('spikes/rust-playground/'+path,path):
        for l in git('log','--no-merges','--reverse','--format=%H\t%at\t%as\t%s','--',p).splitlines():
            h,t,d,s=l.split('\t',3);x=git('show',f'{h}:{p}')
            if x: rows.append((int(t),h[:9],d,s,x))
    return sorted(rows)
def report(name,rows,items):
    first={};last={};title={}
    for t,h,d,s,x in rows:
        cur=items(x)
        for k,v in cur.items():
            if k not in first: first[k]=(d,h,s);title[k]=v
            last[k]=(d,h)
            if re.match('Retired',v) : title.setdefault('R'+k,f'retired {d} {h} {s}')
        for k in first:
            if k not in cur and k not in title.get('gone',{}): title.setdefault('gone',{})[k]=(d,h,s)
            if k in cur: title.get('gone',{}).pop(k,None)
    print(f'\n== {name}: {len(rows)} commits, {rows[0][2]} to {rows[-1][2]}')
    for k,(d,h,s) in sorted(first.items(),key=lambda z:z[1][0]):
        g=title.get('gone',{}).get(k);r=title.get('R'+k)
        print(f'{k:>10} {d} {h} {title[k][:70]!r} <- {s[:110]}'+(f'\n             GONE {g[0]} {g[1]} {g[2][:100]}' if g else '')+(f'\n             {r[:150]}' if r else ''))
num=lambda x:{m.group(1):m.group(2) for m in re.finditer(r'^#\s{1,4}(\d+[a-z]?)\. (.*)$',x[:9000] if True else x,re.M)}
for f in ('arch','docs','trade'): report(f+'-check',hist(f'tools/{f}-check.sh'),num)
report('gate stages',hist('tools/gate.sh'),lambda x:{m.group(1):'' for m in re.finditer(r'^\s{4}([a-z]+)\) ',x,re.M)})
for f in ('tools/bothy.py',)+tuple('tools/'+b+'-breakers.sh' for b in 'arch-check bothy docs-check gate githooks mutants-compare preflight sign-acqd tracer-rung trade-check'.split())+tuple('.github/workflows/'+w for w in 'breakers.yml committer.yml gate-linux.yml gate-windows.yml keyring-macos.yml release.yml weekly.yml'.split()):
    r=hist(f);print(f, len(r),r[0][2],r[0][1],r[0][3][:110])
print('deleted tools/workflows/hooks:');print(git('log','--no-merges','--diff-filter=D','--since=2026-08-16','--format=@%h %as %s','--name-only','--','tools','spikes/rust-playground/tools','.github','.githooks'))
