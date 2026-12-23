#!/usr/bin/env python3
"""After each cut of the entry file + registry: the peak before, the trough, and when the peak was passed again.
Then the direction of amendments. python3 -I regrowth.py"""
import csv,os,subprocess,datetime,collections
H=os.path.dirname(os.path.abspath(__file__))
S=[(r["date"],r["commit"],int(r["bytes"])) for r in csv.DictReader(open(H+"/registry-size.tsv"),delimiter="\t")]
def n(a,b): return subprocess.run(["git","rev-list","--count","--no-merges",f"{a}..{b}"],capture_output=True,text=True).stdout.strip()
for name,a,b in (("split into areas","2026-09-01","2026-09-03"),("governance reset","2026-10-19","2026-10-20"),("retirement campaign","2026-11-24","2026-11-27")):
    w=[s for s in S if a<=s[0]<=b]; pk=max(w,key=lambda s:s[2]); aft=[s for s in S[S.index(pk):] if s[0]<=b]; tr=min(aft,key=lambda s:s[2])
    back=next((s for s in S[S.index(tr):] if s[2]>pk[2]),None)
    d=lambda x: datetime.date.fromisoformat(x)
    print(name,"| peak",pk,"| trough",tr,"| cut %d%%"%(100*(pk[2]-tr[2])/pk[2]),"| passed again",back and (back,(d(back[0])-d(tr[0])).days,"days",n(tr[1],back[1]),"commits"))
A=list(csv.DictReader(open(H+"/amendments.tsv"),delimiter="\t",quoting=csv.QUOTE_NONE))
A=[r for r in A if r["date"]>"2026-10-20"]   # after the reset's rewrite of every entry
k=[int(r["delta_chars"]) for r in A]
print("amendments since 2026-10-21:",len(k),"longer",sum(x>0 for x in k),"shorter",sum(x<0 for x in k),"same",k.count(0),"net chars",sum(k))
for lo,hi in (("2026-10-21","2026-11-24"),("2026-11-25","2026-11-28"),("2026-11-29","2026-12-31")):
    z=[int(r["delta_chars"]) for r in A if lo<=r["date"]<=hi]; print(lo,hi,len(z),"longer",sum(x>0 for x in z),"shorter",sum(x<0 for x in z),"net",sum(z))
