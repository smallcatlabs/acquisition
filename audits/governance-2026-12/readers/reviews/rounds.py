#!/usr/bin/env python3
"""Rounds per step from reviews.tsv: distribution by first-review week, longest chains, bytes."""
import csv,collections,datetime,os,statistics as st
here=os.path.dirname(os.path.abspath(__file__))
R=[r for r in csv.DictReader(open(here+"/reviews.tsv"),delimiter="\t") if r["prompt"]=="0" and r["kind"]!="odd"]
wk=lambda d:datetime.date.fromisoformat(d[:10]).strftime("%G-W%V")
S=collections.defaultdict(lambda:{"brief":[],"build":[]})
for r in R:S[r["step"]][r["kind"]].append(r)
for kind in("brief","build"):
    print("==",kind); W=collections.defaultdict(list)
    for s,d in S.items():
        if d[kind]: W[wk(min(x["added"] for x in d[kind]))].append(len(d[kind]))
    for w in sorted(W): v=W[w]; print(w,"artifacts",len(v),"mean",round(st.mean(v),2),"median",st.median(v),"max",max(v),"1/2/3/4+",[sum(x==k for x in v) for k in(1,2,3)]+[sum(x>3 for x in v)])
    v=sum(W.values(),[]); print("all",len(v),"reviews",sum(v),"mean",round(st.mean(v),2),sorted(collections.Counter(v).items()))
    for s,d in sorted(S.items(),key=lambda x:-len(x[1][kind]))[:16]:
        a=sorted(x["added"] for x in d[kind]); print("  ",len(a),s,a[0][:16],a[-1][:16],sum(int(x["bytes"]) for x in d[kind]))
print("bytes",sum(int(r["bytes"]) for r in R),"median",st.median(int(r["bytes"]) for r in R),"files",len(R),"steps",len(S))
W=collections.defaultdict(list)
for r in R:W[wk(r["added"])].append(int(r["bytes"]))
for w in sorted(W):print(w,len(W[w]),sum(W[w]),st.median(W[w]))
