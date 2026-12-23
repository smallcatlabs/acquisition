#!/usr/bin/env python3
"""What reviews cost and changed. For every build/brief review: the commits after the one that saved it, up to the step's next saved
review (at most 12, sweeps over 2,500 lines left out; for a brief only commits that change a brief and no code), whose message names the step or the reviewed hash (or, failing both, the first commit after).
Lines by class (answers.cls). Then per step: hours from first build review saved to the last answer; review bytes; answer commits."""
import csv,subprocess,collections,datetime,os,re,statistics as st,sys
here=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,here)
from answers import cls
raw=subprocess.run(["git","log","--first-parent","--reverse","--since=2026-10-15","--format=%x01%H%x02%aI%x02%s%x02%b%x03","--numstat"],capture_output=True,text=True,errors="replace").stdout
L=[]
for x in raw.split("\x01")[1:]:
    h,d,s,rest=x.split("\x02",3); b,ns=rest.split("\x03",1); c=collections.Counter(); only=True
    for l in ns.strip().splitlines():
        a,m,p=l.split("\t"); k=cls(p); 
        if a!="-": c[k,"+"]+=int(a); c[k,"-"]+=int(m)
        if k!="review": only=False
    L.append((h,d,s,s+b,c,only))
pos={x[0][:9]:i for i,x in enumerate(L)}
R=[r for r in csv.DictReader(open(here+"/reviews.tsv"),delimiter="\t") if r["prompt"]=="0" and r["kind"]!="odd"]
by=collections.defaultdict(list)
for r in R:
    if r["commit"] in pos: by[r["step"],r["kind"]].append(r)
miss=len([r for r in R if r["commit"] not in pos])
T={"brief":collections.Counter(),"build":collections.Counter()}; N=collections.Counter(); hrs=[]; closeprod=0
for (s,k),l in by.items():
    l.sort(key=lambda r:pos[r["commit"]]); used=set()
    for i,r in enumerate(l):
        a=pos[r["commit"]]; z=pos[l[i+1]["commit"]] if i+1<len(l) else a+13
        got=[j for j in range(a+1,min(z,a+13,len(L))) if not L[j][5] and (r["target"][:8] in L[j][3] or re.search(re.escape(s)+r"\b",L[j][2]) ) and not re.search(r"(?m)^Step: ",L[j][3])]
        if k=="build" : got=[j for j in got if L[j][4]["brief","+"]==0 or sum(v for (q,_),v in L[j][4].items() if q!="brief")>0]
        got=[j for j in got if sum(L[j][4].values())<2500 and (k=="build" or (L[j][4]["brief","+"]>0 and L[j][4]["prod","+"]==0))]   # drops sweeps and whole builds
        N[k,"reviews"]+=1; N[k,"answered"]+=bool(got)
        for j in got:
            if j in used: continue
            used.add(j); N[k,"commits"]+=1; T[k].update(L[j][4])
    if k=="build":
        j=max(used) if used else pos[l[-1]["commit"]]
        h=(datetime.datetime.fromisoformat(L[j][1])-datetime.datetime.fromisoformat(l[0]["added"])).total_seconds()/3600; hrs.append((h,s,len(l)))
print("not first-parent:",miss); print(dict(N))
for k in T: print(k,{f"{a}{b}":v for (a,b),v in sorted(T[k].items())})
v=[max(h,0) for h,_,_ in hrs]; print("hours first review saved -> last answer: median",round(st.median(v),2),"p90",round(sorted(v)[int(.9*len(v))],1),"max",sorted(hrs)[-5:])
for n in (1,2,3): w=[h for h,_,m in hrs if (m==n if n<3 else m>=3)]; print(n,len(w),"median h",round(st.median(w),2))
