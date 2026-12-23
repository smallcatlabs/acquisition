"""Every saved review ever added under roadmap/reviews/, written to <scratch>/reviews/ from the commit that added it.
Then: size, date, kind, count of findings by crude severity words, mention of the checklist, 'clean' verdicts."""
import subprocess,sys,os,re,collections
S=sys.argv[1]; os.makedirs(S+"/reviews",exist_ok=True)
o=subprocess.run(["git","log","--reverse","--diff-filter=A","--format=%x01%h %ad","--date=short","--name-only","--","roadmap/reviews"],capture_output=True,text=True).stdout.split("\x01")[1:]
rows=[]
for c in o:
    h,*fs=[x for x in c.split("\n") if x.strip()]; sha,d=h.split()
    for f in fs:
        if not f.startswith("roadmap/reviews/"): continue
        t=subprocess.run(["git","show",f"{sha}:{f}"],capture_output=True,text=True).stdout
        n=os.path.basename(f); open(f"{S}/reviews/{n}","w").write(t)
        k="prompt" if "prompt" in n else "brief" if "-brief" in n else "fixes" if "-fixes" in n else "build"
        rows.append((d,k,n,len(t.encode()),len(re.findall(r"(?i)checklist",t)),bool(re.search(r"(?i)no findings|no (?:new )?(?:defects?|faults?)(?: found)?|found nothing",t)),t.count("changes what gets built")))
open(S+"/reviews.tsv","w").write("\n".join("\t".join(map(str,r)) for r in rows))
C=collections.defaultdict(list)
for r in rows: C[(r[0][:7],r[1])].append(r)
for k,v in sorted(C.items()): print(k,"n",len(v),"bytes",sum(r[3] for r in v),"checklist",sum(r[4]>0 for r in v),"no-finding words",sum(r[5] for r in v))
