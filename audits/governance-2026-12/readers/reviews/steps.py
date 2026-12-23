#!/usr/bin/env python3
"""Closed steps (a commit with a Step: trailer) by month half: reviewed (a file saved under the step's name) or not; and what the
unreviewed closes say of why. Later 'fault' = a later commit or issue naming the step's close hash is NOT attempted here."""
import subprocess,csv,re,collections,os
here=os.path.dirname(os.path.abspath(__file__))
R=collections.Counter(r["step"] for r in csv.DictReader(open(here+"/reviews.tsv"),delimiter="\t") if r["prompt"]=="0" and r["kind"]=="build")
raw=subprocess.run(["git","log","--reverse","--grep=^Step: ","--format=%x01%h%x02%as%x02%B"],capture_output=True,text=True,errors="replace").stdout
C=collections.defaultdict(collections.Counter); un=[]
for x in raw.split("\x01")[1:]:
    h,d,b=x.split("\x02"); m=re.findall(r"(?m)^Step: *(\S+)",b)
    if not m: continue
    s=m[-1].strip("`.,"); n=R.get(s,0); 
    if not n: n=sum(v for k,v in R.items() if k.startswith(s+"-") or s.startswith(k+"-") and len(k)>4)
    C[d[:7]]["reviewed" if n else "unreviewed"]+=1
    if not n: un.append((h,d,s,next((l.strip() for l in b.splitlines() if re.search(r"(?i)no (cold )?review|review: none|C175",l)),"-")[:150]))
for k in sorted(C): print(k,dict(C[k]))
print(len(un)); print(*un,sep="\n")
