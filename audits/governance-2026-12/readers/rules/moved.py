#!/usr/bin/env python3
"""Bytes removed and added by a commit, by where: moved.py <commit>...
Diff lines of `git show -M -w`; a Rust line is a comment when it starts with //, else code."""
import subprocess,sys,collections
def cls(p,l):
    if p.startswith("spikes/rust-playground/"): p=p[23:]
    if p.startswith("decisions/") : return "registry"
    if p in("AGENTS.md","CONTEXT.md","REVIEW-CHECKLIST.md"): return "root docs"
    if p.startswith("roadmap/") or p.startswith("audits/") or p.startswith("brainstorming"): return "records"
    if p.endswith(".rs"):
        s=l.strip()
        return "rust comment" if s.startswith("//") else "rust code"
    if p.startswith("tools/") or p.startswith(".git") or p.startswith(".cargo"): return "tools+hooks"
    if p.startswith(".claude/"): return "skills"
    return "other"
K=["registry","root docs","skills","rust comment","rust code","tools+hooks","records","other"]
def one(c):
    out=subprocess.run(["git","show","--format=","-M","--first-parent",c],capture_output=True,text=True,errors="replace").stdout
    a=collections.Counter();r=collections.Counter();p="";hdr=False
    for l in out.splitlines():
        if l.startswith("diff --git"): hdr=True; p=l.split(" b/")[-1]; continue
        if l.startswith("@@"): hdr=False; continue
        if hdr: continue
        if l.startswith("+"): a[cls(p,l[1:])]+=len(l.encode())
        elif l.startswith("-"): r[cls(p,l[1:])]+=len(l.encode())
    return a,r
if __name__=="__main__":
    print("commit\tdate\t"+"\t".join(f"{k} -/+" for k in K)+"\tsubject")
    TA=collections.Counter();TR=collections.Counter()
    for c in sys.argv[1:]:
        a,r=one(c); TA+=a;TR+=r
        d,s=subprocess.run(["git","log","-1","--format=%as\t%s",c],capture_output=True,text=True).stdout.strip().split("\t",1)
        print(c[:9],d,*[f"-{r[k]}/+{a[k]}" for k in K],s[:60],sep="\t")
    print("total","",*[f"-{TR[k]}/+{TA[k]}" for k in K],"",sep="\t")
