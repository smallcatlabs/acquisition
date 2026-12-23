#!/usr/bin/env python3
"""Labelled findings (P1/P2/P3) per build review and numbered/bulleted findings per brief review, by week and by round."""
import csv,collections,datetime,sys,re,os
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); from blame import findings
here=os.path.dirname(os.path.abspath(__file__)); S=sys.argv[1]
R=[r for r in csv.DictReader(open(here+"/reviews.tsv"),delimiter="\t") if r["prompt"]=="0" and r["kind"]!="odd"]
by=collections.defaultdict(list)
for r in R: by[r["step"],r["kind"]].append(r)
W=collections.defaultdict(collections.Counter); N=collections.defaultdict(collections.Counter); E=collections.Counter(); B=collections.defaultdict(list)
rows=[]; UN=[]
for (s,k),l in by.items():
    l.sort(key=lambda r:datetime.datetime.fromisoformat(r["added"]))
    for i,r in enumerate(l):
        t=open(f"{S}/rv/{r['file']}").read(); wk=datetime.date.fromisoformat(r["added"][:10]).strftime("%G-W%V")
        if k=="brief":
            B[wk].append((len(re.findall(r"changes what gets built",t)),len(re.findall(r"\*\*[^*]*— wording|\*\*[^*]*wording\.?\*\*",t)))); continue
        f=[x[0] for x in findings(t)]
        clean=not f and bool(re.search(r"(?i)findings\W{0,8}(none|no )|no findings|no (p1|defect)|findings?:?\W* ?none|there are no",t))
        if not f and not clean: UN.append(r["file"]); continue   # findings without P labels: left out of the means
        c=W[wk]; c["n"]+=1; c["clean"]+=not f
        n=N[min(i+1,4)]; n["n"]+=1; n["clean"]+=not f
        for x in f: c["P"+x]+=1; n["P"+x]+=1
        rows.append([r["file"],i+1,len(f),*[f.count(x) for x in"123"]])
print("build reviews by week: n, share with no labelled finding, P1,P2,P3 per review")
for w in sorted(W): c=W[w]; print(w,c["n"],round(c["clean"]/c["n"],2),*[round(c["P"+x]/c["n"],2) for x in"123"])
print("by round of the step (4 = 4th and later)")
for w in sorted(N): c=N[w]; print(w,c["n"],round(c["clean"]/c["n"],2),*[round(c["P"+x]/c["n"],2) for x in"123"],"total",[c["P"+x] for x in "123"])
print("brief reviews by week: n, mean 'changes what gets built', mean 'wording'")
for w in sorted(B): v=B[w]; print(w,len(v),round(sum(a for a,_ in v)/len(v),1),round(sum(b for _,b in v)/len(v),1))
csv.writer(open(here+"/counts.tsv","w"),delimiter="\t",lineterminator="\n").writerows([["file","round","findings","P1","P2","P3"],*rows])
print("left out, findings carry no label:",len(UN),*UN)
