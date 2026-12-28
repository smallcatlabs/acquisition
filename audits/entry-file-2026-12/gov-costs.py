import subprocess,re,collections
g=lambda *a:subprocess.run(["git",*a],capture_output=True,text=True,errors="replace").stdout
log=g("log","--since=2026-10-19","--no-merges","--format=\x01%h %as %s","--name-only").split("\x01")[1:]
wk=collections.defaultdict(lambda:[0,0,0])
for e in log:
    ls=[l for l in e.split("\n") if l]; h,d,s=ls[0].split(" ",2); fs=ls[1:]
    gov=bool(fs) and all(re.match(r"(AGENTS|CLAUDE|HISTORY|REVIEW-CHECKLIST|SEAT-LEDGER|RUN-LEDGER|GLOSSARY)\.md|decisions/|roadmap/|audits/|\.claude/|tools/(bothy|docs-check|road|gate|arch-check|githooks|breakers)|\.githooks",f) for f in fs)
    rev=bool(fs) and all(f.startswith("roadmap/reviews/") for f in fs)
    k=d[:7]; wk[k][0]+=1; wk[k][1]+=gov; wk[k][2]+=rev
for k in sorted(wk): print(k,"commits",wk[k][0],"governance-only",wk[k][1],"%.0f%%"%(100*wk[k][1]/wk[k][0]),"save-a-review-only",wk[k][2])
st=g("log","--grep=^Step: ","--format=%h%x00%as%x00%B%x01").split("\x01")
st=[x.strip().split("\0") for x in st if "\0" in x]
print("closes",len(st),st[-1][1],st[0][1])
print("Review: hash",sum(bool(re.search(r"(?m)^Review: [0-9a-f]{7}",x[2])) for x in st),"No review:",sum(bool(re.search(r"(?mi)^No review:",x[2])) for x in st))
rec=[x for x in st if x[1]>="2026-12-14"]; print("since 12-14",len(rec),"hash",sum(bool(re.search(r"(?m)^Review: [0-9a-f]{7}",x[2])) for x in rec),"none",sum(bool(re.search(r"(?mi)^No review:",x[2])) for x in rec))
print("not met/unverified admitted",sum(bool(re.search(r"(?i)not met|not verified|not run|not shown|does not hold|unmet",x[2])) for x in st))
allm=g("log","--since=2026-10-19","--format=%b").splitlines()
print("lines 'retired X; held by Y'",sum(bool(re.search(r"(?i)^\s*-?\s*retired .*held by",l)) for l in allm))
c=g("log","--since=2026-10-19","--format=%h","--grep=taken","-i").split(); 
