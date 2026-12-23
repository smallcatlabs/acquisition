#!/usr/bin/env python3
"""For each ruling: files outside the registry, audits and roadmap that cite it today (code, tests, tools, skills), and
commit messages that cite it since it was born, leaving out commits that touch decisions/ or AGENTS.md. python3 -I cites.py > cites.tsv"""
import subprocess,re,csv,os,collections
H=os.path.dirname(os.path.abspath(__file__))
g=lambda *a: subprocess.run(["git",*a],capture_output=True,text=True,errors="replace").stdout
R=list(csv.DictReader(open(H+"/lifecycle.tsv"),delimiter="\t",quoting=csv.QUOTE_NONE))
F=collections.defaultdict(set)
for l in g("grep","-n","-I","-o","-w","-E",r"C[0-9]{1,3}","HEAD","--","crates","tools",".claude",".githooks",".github","*.md",":!audits",":!roadmap",":!decisions",":!AGENTS.md",":!search",":!docs").splitlines():
    p=l.split(":"); F[p[-1]].add(p[1])
M=collections.Counter();W=collections.Counter()
for c in g("log","--no-merges","--since=2026-09-02","--format=%x1e%h%x1f%s%x1f%b%x1d","--name-only","HEAD").split("\x1e")[1:]:
    h,fs=c.split("\x1d",1); reg=bool(re.search(r"^(spikes/rust-playground/)?(decisions/|AGENTS\.md|CONTEXT\.md)",fs,re.M))
    for i in set(re.findall(r"\bC\d{1,3}\b",h)): (W if reg else M)[i]+=1
print("id\tstatus\tarea\tborn\tfiles\tmsgs_plain\tmsgs_registry")
for r in R: print("\t".join(map(str,[r["id"],r["status"],r["area"],r["born"],len(F[r["id"]]),M[r["id"]],W[r["id"]]])))
