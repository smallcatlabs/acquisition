#!/usr/bin/env python3
"""Does a chain end clean? Per build: labels of the last review; third reviews since 2026-11-12 with a P1/P2 and whether a 4th followed.
Umbrellas: reviews (briefs too) by the work a step belongs to."""
import csv,collections,sys,os,re
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); from blame import findings
S=sys.argv[1]; here=os.path.dirname(os.path.abspath(__file__))
R=[r for r in csv.DictReader(open(here+"/reviews.tsv"),delimiter="\t") if r["prompt"]=="0" and r["kind"]!="odd"]
by=collections.defaultdict(list); U=collections.Counter(); B=collections.Counter()
import datetime
for r in R:
    r["f"]="".join(x[0] for x in findings(open(f"{S}/rv/{r['file']}").read()))
    if r["kind"]=="build": by[r["step"]].append(r)
    m=re.match(r"(lanes|t5|2g|4-full-1|desktop-window|desktop-578|transport-seam|plans-559|place-473|layout|frontends-479|values|cut-293|frontends-246|policy-630)",r["step"]); U[m[1] if m else r["step"]]+=1; B[m[1] if m else r["step"]]+=int(r["bytes"])
for lo,hi in(("2026-10-19","2026-11-12"),("2026-11-12","2026-12-06"),("2026-12-06","2026-12-24")):
    L=[sorted(l,key=lambda r:datetime.datetime.fromisoformat(r["added"])) for l in by.values()]; L=[l for l in L if lo<=l[0]["added"][:10]<hi]
    M=[l for l in L if len(l)>1]; last=lambda l:any(c in l[-1]["f"] for c in "12")
    print(lo,hi,"builds",len(L),"last review still has P1/P2:",sum(map(last,L)),"| of one-review builds",sum(last(l) for l in L if len(l)==1),"/",sum(len(l)==1 for l in L),"| of chains",sum(map(last,M)),"/",len(M),"| exactly 3:",sum(len(l)==3 for l in L),"with P1/P2 in the 3rd:",sum(any(c in l[2]["f"] for c in"12") for l in L if len(l)>=3),"/",sum(len(l)>=3 for l in L),"4+:",sum(len(l)>3 for l in L))
    print("   3rd had P1/P2 and no 4th:",[l[0]["step"] for l in L if len(l)==3 and any(c in l[2]["f"] for c in "12")])
print(U.most_common(14)); print([(k,B[k]) for k,_ in U.most_common(8)])
