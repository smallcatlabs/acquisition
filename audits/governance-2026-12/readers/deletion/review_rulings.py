"""How many saved reviews name each ruling id in a finding line (P-marked, or numbered/bulleted bold), by kind; and which live rulings no review named.
Usage: review_rulings.py <scratch>"""
import re,sys,collections,csv
S=sys.argv[1]; B=collections.defaultdict(set); Br=collections.defaultdict(set); nb=nr=0; ex=collections.defaultdict(list)
for r in open(S+"/reviews.tsv"):
    d,k,n=r.split("\t")[:3]
    if k=="prompt": continue
    t=open(f"{S}/reviews/{n}").read(); nr+=1; hit=0
    for l in re.split(r"\n(?=\s*(?:[-*]|\d+\.|#+) ?)",t):
        if not (re.search(r"\bP[0-3]\b",l[:90]) or re.match(r"\s*(?:[-*]|\d+\.) \*\*",l)): continue
        for i in set(re.findall(r"\bC\d+\b",l)):
            hit=1; (Br if k=="brief" else B)[i].add(n); ex[i].append((n," ".join(l.split())[:220]))
    nb+=hit
rows=[x.rstrip("\n").split("\t") for x in open("audits/governance-2026-12/readers/deletion/rulings.tsv")][1:]
print("reviews",nr,"with a finding naming a ruling",nb)
area=collections.defaultdict(lambda:[0,0,0])
none=[]
for a,i,s,*_ in rows:
    if s!="live": continue
    x=area[a]; x[0]+=1; x[1]+=bool(B[i]); x[2]+=bool(B[i] or Br[i])
    if not(B[i] or Br[i]): none.append(a+":"+i)
for a,x in area.items(): print(a,"live",x[0],"named in a build/fix finding",x[1],"in any finding",x[2])
print("top",[(i,len(B[i]),len(Br[i])) for i in sorted(B,key=lambda i:-len(B[i]))[:25]])
print("never",len(none),none)
if len(sys.argv)>2:
    for i in sys.argv[2:]:
        for e in ex[i][:4]: print(i,*e)
