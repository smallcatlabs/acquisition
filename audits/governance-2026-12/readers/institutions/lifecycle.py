#!/usr/bin/env python3
"""Every registry entry (C<n>) over the whole history: birth, amendments, end.
Reads git only. Usage: python3 -I lifecycle.py > lifecycle.tsv ; summary on stderr.
Walks `git log --reverse --first-parent` (a merge counts as one step, so a parallel branch never flaps the state) over AGENTS.md, CONTEXT.md, decisions/ at both roots,
taking the registry's whole state after each touching commit and diffing entry text."""
import subprocess,re,sys,collections
def g(*a): return subprocess.run(["git",*a],capture_output=True,text=True,errors="replace").stdout
P="spikes/rust-playground/"
paths=["AGENTS.md","CONTEXT.md","decisions",P+"AGENTS.md",P+"CONTEXT.md",P+"decisions"]
seen=[];
for l in g("log","--reverse","--first-parent","-m","--since=2026-08-15","--format=%H%x09%ad%x09%s","--date=short","HEAD","--",*paths).splitlines():
    seen.append(l.split("\t",2))
ENT=re.compile(r"^- \*\*(C\d+)\b[^\n]*(?:\n(?!- |#|\n)[^\n]*)*",re.M)
def state(h):
    tree=g("ls-tree","-r","--name-only",h).splitlines()
    root=P if any(t.startswith(P) for t in tree) else ""
    out={}
    fs=[t for t in tree if t in (root+"AGENTS.md",root+"CONTEXT.md") or (t.startswith(root+"decisions/") and t.endswith(".md"))]
    size=0
    for f in fs:
        s=g("show",f"{h}:{f}"); size+=len(s.encode())
        sec=""
        cur=None
        for line in s.split("\n"):
            m=re.match(r"^#+ (.*)",line)
            if m: sec=m.group(1); cur=None; continue
            m=re.match(r"^- \*\*(C\d+)\b",line)
            if m:
                cur=m.group(1); out.setdefault(cur,[f.replace(root,""),sec,line]); 
                continue
            if cur and line.strip() and not line.startswith("- "): out[cur][2]+="\n"+line
            elif not line.strip() or line.startswith("- "): cur=None
    return out,size
prev={};birth={};am=collections.defaultdict(list);end={};last={};ret={};sizes=[]
for h,d,s in seen:
    st,size=state(h)
    n=lambda t:re.sub(r"\s+"," ",t)
    for c,(f,sec,t) in st.items():
        isret=sec.lower().startswith("retired")
        if c not in birth: birth[c]=(h[:9],d,s,f)
        elif c in prev and n(prev[c][2])!=n(t): 
            (ret.__setitem__(c,(h[:9],d,s)) if isret and not prev[c][1].lower().startswith("retired") else am[c].append((h[:9],d,s,len(t)-len(prev[c][2]))))
        end.pop(c,None)
        last[c]=(f,sec,t)
    for c in prev:
        if c not in st: end[c]=(h[:9],d,s)
    live=sum(1 for c,v in st.items() if not v[1].lower().startswith("retired"))
    sizes.append((d,h[:9],live,len(st)-live,size)); prev=st
import json,os
print("id\tborn\tborn_commit\tarea\tamends\tstatus\tend_date\tend_commit\tbytes\tend_subject\tborn_subject")
for c in sorted(birth,key=lambda x:int(x[1:])):
    b=birth[c]; e=end.get(c); r=ret.get(c)
    stt="gone" if e else "retired" if r or last[c][1].lower().startswith("retired") else "live"
    x=e or r or ("","","")
    print("\t".join(map(str,[c,b[1],b[0],last[c][0],len(am[c]),stt,x[1],x[0],len(last[c][2].encode()),x[2],b[2]])))
with open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"registry-size.tsv"),"w") as f:
    f.write("date\tcommit\tlive\tretired\tbytes\n"); [f.write("\t".join(map(str,r))+"\n") for r in sizes]
with open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"amendments.tsv"),"w") as f:
    f.write("id\tdate\tcommit\tdelta_chars\tsubject\n")
    for c in sorted(am,key=lambda x:int(x[1:])):
        for h,d,s,k in am[c]: f.write(f"{c}\t{d}\t{h}\t{k}\t{s}\n")
