#!/usr/bin/env python3
"""Extract every review ever saved under roadmap/reviews/ into scratch, with one row per file.
usage: extract.py <scratch>  (run at the worktree root) -> reviews.tsv beside this script"""
import subprocess,re,sys,os,datetime,csv
S=sys.argv[1]; here=os.path.dirname(os.path.abspath(__file__))
g=lambda *a:subprocess.run(["git",*a],capture_output=True,text=True,errors="replace").stdout
out=os.path.join(S,"rv"); os.makedirs(out,exist_ok=True)
cur=None; rows=[]
for l in g("log","--reverse","--diff-filter=A","--format=C %H %aI","--name-only","--","roadmap/reviews/").splitlines():
    if l.startswith("C "): _,h,d=l.split(); continue
    if not l.strip(): continue
    t=g("show",f"{h}:{l}"); n=os.path.basename(l); open(os.path.join(out,n),"w").write(t)
    m=re.match(r"(.*?)(-fixes-?\d{0,1})?(-brief)?(-fixes-?\d{0,1})?-([0-9a-f]{7,9})(-prompt)?\.md$",n)
    if m:
        step=m[1]; prompt=bool(m[6]); tgt=m[5]
        kind="brief" if m[3] else "build"; fix=bool(m[2] or m[4])
    else: step,prompt,tgt,kind,fix=n[:-3],n.endswith("-prompt.md"),"","odd",False
    p=[len(re.findall(rf"\bP{i}\b",t)) for i in (1,2,3)]
    rows.append([d,h[:9],n,step,kind,int(fix),int(prompt),tgt,len(t.encode()),*p])
w=csv.writer(open(os.path.join(here,"reviews.tsv"),"w"),delimiter="\t",lineterminator="\n")
w.writerow("added commit file step kind fix prompt target bytes P1w P2w P3w".split()); w.writerows(rows)
print(len(rows))
