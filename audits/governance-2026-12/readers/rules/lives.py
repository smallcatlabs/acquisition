#!/usr/bin/env python3
"""lives.py <dir>: births, departures and amendments a week for each kind; age; size."""
import csv,sys,collections,datetime as D,statistics as S
d=sys.argv[1]
rd=lambda n:list(csv.DictReader(open(f"{d}/{n}"),delimiter="\t",quoting=csv.QUOTE_NONE))
ru=rd("rules.tsv");ev=rd("events.tsv")
wk=lambda s:(lambda x:(x+D.timedelta(days=6-x.weekday())).isoformat())(D.date.fromisoformat(s))
K="ruling principle hardrule invariant park notdoing checklist decision".split()
b=collections.Counter();g=collections.Counter();am=collections.Counter()
for r in ru:
    b[wk(r["born"]),r["kind"]]+=1
    if r["fate"]!="live": g[wk(r["ended"]),r["kind"]]+=1
for e in ev:
    if e["what"].startswith("amend"): am[wk(e["cdate"]),e["kind"]]+=1
W=sorted({w for w,_ in b}|{w for w,_ in g})
print("week_end\t"+"\t".join(K)+"   (born/gone/amended)")
for w in W: print(w,*[f"{b[w,k]}/{g[w,k]}/{am[w,k]}" for k in K],sep="\t")
print("\nkind\tborn\tgone\tlive\tmedian age of gone\tmedian age of live\tamendments/rule\tbytes birth\tbytes now")
for k in K:
    R=[r for r in ru if r["kind"]==k];G=[int(r["days"]) for r in R if r["fate"]!="live"];L=[int(r["days"]) for r in R if r["fate"]=="live"]
    print(k,len(R),len(G),len(L),S.median(G) if G else "-",S.median(L) if L else "-",round(sum(int(r["amendments"]) for r in R)/len(R),2),S.median(int(r["bytes_birth"]) for r in R),S.median(int(r["bytes_last"]) for r in R),sep="\t")
# amendments that are not mass rewrites
mass={"2f9537527","81cc5a1fe","56bec9546","12faa649f","0d9fee642"}
R=[r for r in ru if r["kind"]=="ruling"];n=collections.Counter()
own=[e for e in ev if e["kind"]=="ruling" and e["what"].startswith("amend") and e["commit"] not in mass]
for e in own:n[e["key"]]+=1
print("\nrulings: amendments outside",sorted(mass),len(own),"; never amended",sum(n[r["key"]]==0 for r in R),"of",len(R),"; top",n.most_common(14))
gr=sum(int(e["bytes_after"])-int(e["bytes_before"]) for e in own);up=sum(int(e["bytes_after"])>int(e["bytes_before"]) for e in own)
print("of those, grew",up,"net bytes",gr)
for a,z in(("2026-10-21","2026-11-08"),("2026-11-09","2026-11-25"),("2026-11-26","2026-11-29"),("2026-11-30","2026-12-22")):
    x=[int(e["bytes_after"])-int(e["bytes_before"]) for e in own if a<=e["cdate"]<=z]; print(a,z,"amendments",len(x),"net",sum(x),"shrank",sum(i<0 for i in x))
print("\nlast amendment of live rulings (own): untouched 30d+",sum(1 for r in R if r["fate"]=="live" and max([e["cdate"] for e in ev if e["key"]==r["key"]])<"2026-11-22"))
