#!/usr/bin/env python3
"""uses.py <dir>: where each ruling's id is cited: files under crates/tools/.github/.githooks/skills today, other rulings, and commit messages (since its birth, and since 2026-11-28)."""
import csv,sys,subprocess,re,collections
d=sys.argv[1]
git=lambda *a:subprocess.run(["git",*a],capture_output=True,text=True,errors="replace").stdout
ru=[r for r in csv.DictReader(open(d+"/rules.tsv"),delimiter="\t",quoting=csv.QUOTE_NONE) if r["kind"]=="ruling"]
ids=re.compile(r"\bC\d{1,3}\b")
code=collections.defaultdict(set);reg=collections.Counter()
for l in git("grep","-n","-o","-w","-E","C[0-9]{1,3}","HEAD","--","crates","tools",".github",".githooks",".claude",".config",".cargo").splitlines():
    _,p,_,i=l.split(":",3); code[i].add(p)
low=re.compile(r"\bc(\d{1,3})_")
for l in git("grep","-n","-o","-E",r"\bc[0-9]{1,3}_","HEAD","--","crates").splitlines():
    _,p,_,i=l.split(":",3); code["C"+i[1:-1]].add(p)
for l in git("grep","-h","-E",r"^- \*\*C","HEAD","--","decisions","AGENTS.md").splitlines():
    x=ids.findall(l.split(":",1)[-1]); 
    for i in set(x[1:]):
        if i!=x[0]: reg[i]+=1
A=collections.Counter();N=collections.Counter()
for m in git("log","--first-parent","--since=2026-09-02","--format=%cs%x01%B%x00").split("\0"):
    if "\x01" not in m: continue
    dt,b=m.strip().split("\x01",1)
    for i in set(ids.findall(b)): A[i]+=1; N[i]+= dt>="2026-11-28"
with open(d+"/uses.tsv","w") as f:
    f.write("key\tarea\tfate\tborn\tunpinned\tcode_files\tcited_by_rulings\tcommits_naming\tcommits_since_1128\theadline\n")
    for r in ru:
        k=r["key"].rstrip("ab"); f.write("\t".join(map(str,[r["key"],r["area"],r["fate"],r["born"],r["unpinned_last"],len(code[k]),reg[k],A[k],N[k],r["headline"][:110]]))+"\n")
