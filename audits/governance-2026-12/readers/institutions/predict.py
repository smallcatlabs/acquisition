#!/usr/bin/env python3
"""Checks of the two properties the report names. python3 -I predict.py"""
import csv,collections,re,subprocess,os
H=os.path.dirname(os.path.abspath(__file__))
g=lambda *a: subprocess.run(["git",*a],capture_output=True,text=True,errors="replace").stdout
R=list(csv.DictReader(open(H+"/lifecycle.tsv"),delimiter="\t",quoting=csv.QUOTE_NONE))
b=[r for r in R if r["born"]>"2026-09-03"]          # after the registry's founding import (2 and 3 September)
print("founding import",len(R)-len(b),"; born after",len(b),"on",len({r['born'] for r in b}),"days, in",len({r['born_commit'] for r in b}),"commits")
e=[r for r in R if r["status"]=="retired"]
print("retired",len(e),"on",len({r['end_date'] for r in e}),"days:",dict(collections.Counter(r['end_date'] for r in e)))
# the Pinned of each retired entry in the parent of the commit that retired it
P=collections.Counter();un=[]
for r in e:
    s=g("show",f"{r['end_commit']}^:{r['area']}"); m=re.search(rf"^- \*\*{r['id']} .*$",s,re.M)
    pin=m.group(0).split("*Pinned:*")[-1] if m else "?"
    k="nothing yet" if "nothing yet" in pin else "pinned" if m else "not found"
    P[k]+=1
    if k!="pinned": un.append(r["id"])
print("last Pinned of the retired:",dict(P),un)
live=collections.Counter();ny=collections.Counter()
for f in ["AGENTS.md"]+["decisions/"+x for x in os.listdir("decisions") if x.endswith(".md")]:
    for l in open(f):
        if re.match(r"- \*\*C\d+ ",l) and "*Why:*" in l:
            live[f]+=1; ny[f]+="nothing yet" in l.split("*Pinned:*")[-1]
print("live entries / pinned by nothing:",{f:(live[f],ny[f]) for f in sorted(live)},sum(live.values()),sum(ny.values()))
# held-by lines of the retired: how many holders
