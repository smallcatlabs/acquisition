#!/usr/bin/env python3
"""pins.py <dir>: every ruling that ever said "nothing yet", and what became of it."""
import csv,sys,collections,datetime as D
d=sys.argv[1]
ev=list(csv.DictReader(open(d+"/events.tsv"),delimiter="\t",quoting=csv.QUOTE_NONE))
ru={r["key"]:r for r in csv.DictReader(open(d+"/rules.tsv"),delimiter="\t",quoting=csv.QUOTE_NONE) if r["kind"]=="ruling"}
E=collections.defaultdict(list)
for e in ev:
    if e["kind"]=="ruling": E[e["key"]].append(e)
out=[];LAST=D.date(2026,12,22)
for k,r in ru.items():
    if r["ever_unpinned"]!="1": continue
    st=None;sp=None;spells=[]
    for e in E[k]:
        if e["what"] in("born","reborn") and r["unpinned_at_birth"]=="1": st=e["cdate"]
        elif "+unpinned" in e["what"]: st=e["cdate"]
        elif "+pinned" in e["what"] and st: spells.append((st,e["cdate"],e["commit"],e["what"]));st=None
        elif e["what"] in("retired","deleted") and st: spells.append((st,e["cdate"],e["commit"],e["what"]));st=None
    fate="still unpinned" if st else spells[-1][3]
    end=LAST if st else D.date.fromisoformat(spells[-1][1]); start=D.date.fromisoformat(st or spells[-1][0])
    out.append((k,r["area"],r["born"],start.isoformat(),fate,"" if st else spells[-1][1],"" if st else spells[-1][2],(end-start).days,r["fate"],r["headline"][:100]))
with open(d+"/pins.tsv","w") as f:
    f.write("key\tarea\tborn\tunpinned_since\twhat_ended_it\tended\tcommit\tdays_unpinned\truling_now\theadline\n")
    for o in out: f.write("\t".join(map(str,o))+"\n")
c=collections.Counter("still" if o[4]=="still unpinned" else "retired/deleted unpinned" if o[4] in("retired","deleted") else "pinned" for o in out)
print(len(out),"ever said nothing yet",dict(c))
p=sorted(o[7] for o in out if "pinned" in o[4] and o[4]!="still unpinned"); print("days to a pin: median",p[len(p)//2],"p90",p[int(len(p)*.9)],"same day",sum(x==0 for x in p),"of",len(p))
s=[o for o in out if o[4]=="still unpinned"]; print("still, by area",collections.Counter(o[1] for o in s)); 
for o in sorted(s,key=lambda o:-o[7]): print(o[0],o[1],o[3],o[7],o[9])
