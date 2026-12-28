import subprocess,re,random,collections
g=lambda *a:subprocess.run(["git",*a],capture_output=True,text=True).stdout
# every review ever added (last add wins), with its add commit and date
out=g("log","--diff-filter=A","--no-renames","--format=@%h %as","--name-only","--","roadmap/reviews")
rows={};c=None
for l in out.splitlines():
    if l.startswith("@"): c=l[1:].split()
    elif l.strip(): rows.setdefault(l.strip(),c)
tree=set(g("ls-files","roadmap/reviews").split("\n"))
names=sorted(p for p in rows if p.endswith(".md") and p not in tree and not p.endswith("-prompt.md"))
kind=lambda p:"brief" if re.search(r"-brief-",p) else "design" if "design" in p else "fixes" if "-fixes" in p else "build"
print(len(names),collections.Counter(map(kind,names)),collections.Counter(rows[p][1][:7] for p in names))
names.sort(key=lambda p:(rows[p][1],p))
random.seed(538)
for k,n in (("build",20),("fixes",10),("brief",10)):
    pool=[p for p in names if kind(p)==k]
    step=len(pool)/n; off=random.random()*step
    for i in range(n):
        p=pool[int(off+i*step)]; print(k,rows[p][0],rows[p][1],p,len(g("show",rows[p][0]+":"+p)),sep="\t")
