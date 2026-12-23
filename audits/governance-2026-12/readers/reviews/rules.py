#!/usr/bin/env python3
"""Before/after each rule or prompt change: first-review builds started in the window: rounds; first-round P1+P2; and net product
lines of the commits that answer a build review (answers.cls prod), share with net removal. Windows by author time."""
import csv,datetime,collections,statistics as st,os,sys,subprocess,re
here=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,here)
from blame import findings
S=sys.argv[1]; D=datetime.datetime.fromisoformat
CH=[("2026-10-19","prompt written"),("2026-11-09","C176: at most 3, a 4th the owner's"),("2026-11-12","build 3, brief 2, spike's brief 1"),("2026-11-25","prompt: rule or removal, not smallest fix"),("2026-11-27","brief 1"),("2026-11-29","a fix under its own issue is its own build"),("2026-12-06",""),("2026-12-10","prompt: who meets it; accepted cases listed"),("2026-12-18",""),("2026-12-24","")]
R=[r for r in csv.DictReader(open(here+"/reviews.tsv"),delimiter="\t") if r["prompt"]=="0" and r["kind"]!="odd"]
by=collections.defaultdict(list)
for r in R: by[r["step"],r["kind"]].append(r)
for (a,n),(b,_) in zip(CH,CH[1:]):
    o={"brief":[],"build":[]}; f=[];sizes=[]
    for (s,k),l in by.items():
        l.sort(key=lambda r:D(r["added"])); d=l[0]["added"][:10]
        if a<=d<b:
            o[k].append(len(l))
            if k=="build":
                x=[y[0] for y in findings(open(f"{S}/rv/{l[0]['file']}").read())]; f.append((x.count("1"),x.count("2"),x.count("3")))
    q=lambda v:(len(v),round(st.mean(v),2),"over3:",sum(x>3 for x in v)) if v else 0
    print(a,n,"| brief",q(o["brief"]),"| build",q(o["build"]),"| first round P1,P2,P3 per review",[round(st.mean(c),2) for c in zip(*f)],"with P1/P2",round(sum(x+y>0 for x,y,_ in f)/len(f),2))
