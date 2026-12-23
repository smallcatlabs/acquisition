"""Per live ruling: bytes, bytes of Why, of Pinned, whether nothing pins it, citations in crates/ and tools/,
commits citing the id outside its first commit. rulings.py > rulings.tsv"""
import re,glob,subprocess,collections,sys
log=subprocess.run(["git","log","--since=2026-10-12","--format=%x01%h%x02%B"],capture_output=True,text=True).stdout.split("\x01")
cm=collections.Counter()
for c in log:
    for i in set(re.findall(r"\bC\d+\b",c)): cm[i]+=1
code=collections.Counter()
for f in subprocess.run(["git","ls-files","crates","tools",".github",".githooks",".cargo"],capture_output=True,text=True).stdout.split():
    try: t=open(f).read()
    except Exception: continue
    for i in re.findall(r"\bC\d+\b",t): code[i]+=1
rows=[]
for f in ["AGENTS.md"]+sorted(glob.glob("decisions/*.md")):
    a="cross" if f=="AGENTS.md" else f[10:-3]
    for l in open(f):
        m=re.match(r"- \*\*(C\d+) — (.*)",l)
        if not m: continue
        ret="*Held by:*" in l
        w=re.search(r"\*Why:\*(.*?)(?=\*Pinned:\*|$)",l); p=re.search(r"\*Pinned:\*(.*)",l)
        rows.append((a,m[1],"retired" if ret else "live",len(l.encode()),len(w[0].encode()) if w else 0,len(p[0].encode()) if p else 0,"nothing" if p and "nothing yet" in p[0] else "",code[m[1]],cm[m[1]]))
print("area id state bytes why pinned nothing code_cites msgs".replace(" ","\t"))
for r in rows: print(*r,sep="\t")
A=collections.defaultdict(lambda:[0]*7)
for r in rows:
    if r[2]!="live":A[r[0]][6]+=1;continue
    x=A[r[0]];x[0]+=1;x[1]+=r[3];x[2]+=r[4];x[3]+=r[5];x[4]+=r[6]!="";x[5]+=r[7]==0
for k,v in A.items(): print(k,"live",v[0],"bytes",v[1],"why",v[2],"pinned",v[3],"nothing-yet",v[4],"no code cite",v[5],"retired",v[6],file=sys.stderr)
