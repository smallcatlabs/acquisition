#!/usr/bin/env python3
"""reading.py: bytes a session was told to read before acting, at each week's end.
builder  = change crates/acquisition-daemon/src/daemon.rs (and one test file) under a brief
closer   = order and close a step
answerer = answer a user's question about the tool
What is in each sum follows the entry file's own words at that date (see RULES).
From 2026-11-29 the tree's own `bothy.py pack --path` at that commit is run on a scratch copy."""
import subprocess,datetime,re,os,sys,statistics
S='/tmp/claude-1001/s/144213572588/scratchpad/readers/work/r';TOP=subprocess.run(['git','rev-parse','--show-toplevel'],capture_output=True,text=True).stdout.strip()
g=lambda *a:subprocess.run(['git','-C',TOP,*a],capture_output=True).stdout
def moddoc(b):
    n=0
    for l in b.split(b'\n'):
        if l.startswith(b'//!'): n+=len(l)+1
        elif n: break
    return n
print('week_end   builder closer answerer | parts of builder')
d=datetime.date(2026,8,24)
while d<=datetime.date(2026,12,28):
    c=g('rev-list','-1',f'--before={d}T00:00','HEAD','--','spikes/rust-playground','crates','AGENTS.md').decode().strip()
    root=subprocess.run(['git','-C',TOP,'cat-file','-e',c+':crates'],capture_output=True).returncode==0;P='' if root else 'spikes/rust-playground/'
    b=lambda f:g('show',f'{c}:{P}{f}');z=lambda f:len(b(f))
    ag=z('AGENTS.md')+z('CLAUDE.md') ;e=str(d)
    df=next((f for f in('crates/acquisition-daemon/src/daemon.rs','crates/acquisition-core/src/daemon.rs') if z(f)),'')
    md=moddoc(b(df)) if df else 0
    # briefs added in the week ending here
    since=str(d-datetime.timedelta(7));br=[]
    for l in g('log','--no-merges','--diff-filter=A','--format=%x01%H','--name-only',f'--since={since}T00:00',f'--until={e}T00:00','HEAD','--','roadmap/briefs/*.md').decode().split('\x01')[1:]:
        h,*fs=l.split()
        br+=[len(g('show',f'{h}:{f}')) for f in fs if 'PROMPT' not in f and 'TEMPLATE' not in f]
    brief=int(statistics.median(br)) if br else 0
    B={'entry':ag};C={'entry':ag};A={'entry':ag}
    if d<=datetime.date(2026,9,3):
        for X in(B,C,A): X.update(readme=z('README.md'),context=z('CONTEXT.md'),live=z('LIVE-TESTING.md'),testing=z('TESTING-NOTES.md'))
    elif d<=datetime.date(2026,10,19):
        for X in(B,C,A): X.update(readme=z('README.md'),context=z('CONTEXT.md'))
        B.update(rulings=z('decisions/daemon.md'),testing=z('TESTING-NOTES.md'),slice=z('DAEMON-SPLIT-SLICE.md'))
        sl=[x for x in g('log','--no-merges','--format=','--name-only',f'--since={since}T00:00',f'--until={e}T00:00','HEAD').decode().split() if x.endswith('-SLICE.md')]
        cur=max(set(sl),key=sl.count).split('/')[-1] if sl else None
        C.update(skill=z('.claude/skills/session-close/SKILL.md'),slice=z(cur) if cur else 0)
        A.update(cli=z('CLI-REFERENCE.md'))
    else:
        ck=b('REVIEW-CHECKLIST.md').decode();m=re.search(r'^## [^\n]*[Dd]aemon.*?(?=^## |\Z)',ck,re.M|re.S)
        pr=b('decisions/process.md').decode();s1=len(pr.split('\n## A step')[0].encode()) if pr else 0
        road=z('roadmap/README.md')
        C.update(process=len(pr.encode()),road=road,close=z('.claude/skills/session-close/SKILL.md'),review=z('.claude/skills/cold-review/SKILL.md'),template=z('roadmap/briefs/TEMPLATE.md'))
        A.update(process1=s1 if d>=datetime.date(2026,11,29) else 0,mock=z('.claude/skills/mock-session/SKILL.md'),cli=z('CLI-REFERENCE.md'))
        if d<datetime.date(2026,11,29):
            B.update(road=road,rulings=z('decisions/daemon.md'),checklist=len(m.group(0).encode()) if m else 0,process=len(pr.encode()),brief=brief)
        else:
            subprocess.run(['rm','-rf',S]);os.makedirs(S);t=subprocess.Popen(['git','-C',TOP,'archive',c],stdout=subprocess.PIPE);subprocess.run(['tar','x','-C',S],stdin=t.stdout)
            T='crates/acquisition-daemon/src/daemon/tests/dispatch.rs'
            r=subprocess.run(['python3','-I','tools/bothy.py','pack','--path',df,T],cwd=S,capture_output=True)
            B.update(process1=s1,pack=len(r.stdout) if r.returncode==0 else -1,brief=brief)
            if d<datetime.date(2026,12,5): B['road']=road
    B['moduledoc']=md
    f=lambda X:sum(X.values())
    print(d-datetime.timedelta(1),f'{f(B):7} {f(C):7} {f(A):7} | ',' '.join(f'{k}={v}' for k,v in B.items()),' closer:',' '.join(f'{k}={v}' for k,v in C.items() if k not in('entry',)))
    d+=datetime.timedelta(7)
