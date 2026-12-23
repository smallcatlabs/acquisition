#!/usr/bin/env python3
"""For every sampled review: the next commits (up to 12 on the line after the one that saved it) that touch the answer.
Counts lines added/removed in: prod (crates non-test .rs/.js/.css/.html/.sql), test, golden, tools, text.
usage: answers.py <list.tsv with file,commit cols> <n commits>; prints subject + numstat classes."""
import subprocess,csv,re,sys,collections
g=lambda *a:subprocess.run(["git",*a],capture_output=True,text=True,errors="replace").stdout
order=g("log","--first-parent","--reverse","--format=%h").split(); 
full=g("log","--first-parent","--reverse","--format=%H").split(); pos={h:i for i,h in enumerate(full)}
def cls(p):
    if "goldens/" in p or p.endswith("REFERENCE.md") : return "golden"
    if re.search(r"/(tests?|unit)/|tests?\.rs$|/benches/",p) or p.startswith("tests/"): return "test"
    if p.startswith(("tools/",".githooks",".github",".cargo",".config")) : return "tools"
    if p.startswith("crates/") and not p.endswith(".md"): return "prod"
    if p.startswith("roadmap/reviews"): return "review"
    if p.startswith("roadmap/briefs"): return "brief"
    if p.startswith("decisions") or p=="AGENTS.md": return "rules"
    return "text"
if __name__=="__main__":
    n=int(sys.argv[2])
    for r in csv.DictReader(open(sys.argv[1]),delimiter="\t"):
        h=g("rev-parse",r["commit"]).strip(); i=pos.get(h)
        print("##",r["file"],r["commit"],"" if i is not None else "NOT FIRST-PARENT")
        if i is None:continue
        for c in full[i:i+n+1]:
            st=collections.Counter()
            for l in g("show","--numstat","--format=",c).splitlines():
                a,d,p=l.split("\t"); k=cls(p)
                if a!="-": st[k+"+"]+=int(a); st[k+"-"]+=int(d)
            print("  ",g("log","-1","--format=%h %ad %s","--date=format:%m-%d %H:%M",c).strip()[:170],dict(st))
