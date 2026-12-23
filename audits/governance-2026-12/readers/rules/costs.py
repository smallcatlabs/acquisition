#!/usr/bin/env python3
"""costs.py <dir> (run with plain python3: it imports moved.py): what an addition cost and what a departure cost, on the registry's side.
Addition: every ruling born alone in its commit since 2026-10-21 (all cases).
Departure: every commit of the steps that retired rulings, found by the step's issue number in the message."""
import csv,sys,subprocess,re,collections,statistics as S
sys.path.insert(0,sys.argv[0].rsplit("/",1)[0] if "/" in sys.argv[0] else ".")
from moved import one
d=sys.argv[1]
git=lambda *a:subprocess.run(["git",*a],capture_output=True,text=True,errors="replace").stdout
words=lambda c:len(re.sub(r"(?m)^(Assisted-by|Co-Authored-By|Claude-Session).*$","",git("log","-1","--format=%B",c)).split())
ru=list(csv.DictReader(open(d+"/rules.tsv"),delimiter="\t",quoting=csv.QUOTE_NONE));ev=list(csv.DictReader(open(d+"/events.tsv"),delimiter="\t",quoting=csv.QUOTE_NONE))
B=collections.defaultdict(list)
for r in ru:
    if r["kind"]=="ruling" and r["born"]>="2026-10-21": B[r["born_commit"]].append(r["key"])
tot=lambda c:sum(sum(x.values()) for x in one(c))
reg=lambda c:sum(x["registry"]+x["root docs"] for x in one(c))
rows=[]
import datetime as D
for c,k in B.items():
    if len(k)!=1: continue
    e=[x for x in ev if x["key"]==k[0]]; b=D.date.fromisoformat(e[0]["cdate"])
    later=sum(1 for x in e[1:] if (D.date.fromisoformat(x["cdate"])-b).days<=14)
    rows.append((k[0],c,e[0]["cdate"],words(c),reg(c),tot(c),later,e[0]["bytes_after"]))
print("ADDITIONS, one ruling a commit, since 2026-10-21:",len(rows))
for i,n in((3,"words of message"),(4,"registry patch bytes"),(5,"whole patch bytes"),(6,"further commits to the entry in 14 days"),(7,"bytes of the entry at birth")):
    v=sorted(int(r[i]) for r in rows); print("  ",n.ljust(42),"median",v[len(v)//2],"p90",v[int(len(v)*.9)],"sum",sum(v))
with open(d+"/costs-additions.tsv","w") as f:
    f.write("key\tcommit\tdate\twords\tregistry_patch\tpatch\tlater_commits_14d\tentry_bytes\n"); [f.write("\t".join(map(str,r))+"\n") for r in rows]
print("\nDEPARTURES by step"); 
out=open(d+"/costs-departures.tsv","w"); out.write("step\tretired\tcommits\twords\tpatch_bytes\treview_files\tnew_tests_commits\n")
for n,k in((337,7),(340,10),(343,15),(345,20),(347,0),(349,0),(350,0)):
    cs=[l for l in git("log","--first-parent","--since=2026-11-24","--until=2026-12-01",f"--grep=#{n}\\b\\|process-{n}\\b","--format=%h").split()]
    rf=set(x for c in cs for x in git("show","--format=","--name-only","--diff-filter=A",c).split() if x.startswith("roadmap/reviews/"))
    t=sum(1 for c in cs if any(x.endswith(".rs") for x in git("show","--format=","--name-only",c).split()) and one(c)[0]["rust code"]>0)
    r=(n,k,len(cs),sum(map(words,cs)),sum(map(tot,cs)),len(rf),t); print("  ",*r); out.write("\t".join(map(str,r))+"\n")
