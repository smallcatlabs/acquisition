"""Findings (a bullet or numbered line carrying **) in build and fix-round reviews, by the first path in the finding."""
import glob,re,sys,collections,os
S=sys.argv[1]; C=collections.defaultdict(collections.Counter); P=collections.defaultdict(collections.Counter); R=collections.Counter(); n1=0
for r in open(S+"/reviews.tsv"):
    d,k,n=r.split("\t")[:3]
    if k not in("build","fixes"): continue
    t=open(f"{S}/reviews/{n}").read(); p1=0
    for l in re.split(r"\n(?=\s*(?:[-*]|\d+\.) )",t):
        if not re.search(r"\bP[0-3]\b",l[:80]): continue
        sev=re.search(r"\bP([0-3])\b",l[:80])[1]
        l=re.sub(r"\(/[^)]*\)","",l)
        m=re.search(r"((?:[\w.-]+/)*[\w.-]+\.(?:rs|sh|py|md|yml|toml|js|sql|json|snap|txt|css|html|tsv))\b|(pre-push|commit-msg)",l)
        p=m[0] if m else "?"
        b=os.path.basename(p)
        if p=="?": g="unnamed"
        elif b.endswith((".rs",".js",".sql",".css",".html")): g="test code" if "/tests" in p or "test" in b else "product code"
        elif b.endswith((".sh",".yml")) or b in("bothy.py","road.py","mutants.toml","pre-push","commit-msg","mutants-compare.py"): g="checks/tools"
        elif b.endswith(".py"): g="checks/tools"
        elif b.endswith(".md"): g="README/reference/docs/design" if b in("README.md","CLI-REFERENCE.md","MCP-REFERENCE.md","network-ground-truth.md") and "roadmap" not in p else "governance text"
        else: g="other"
        C[d[:7]][g]+=1; P["P"+sev][g]+=1; p1|=sev in"01"
    R[(d[:7],bool(p1))]+=1
for k in sorted(C): print(k,sum(C[k].values()),dict(C[k].most_common()))
for k in sorted(P): print(k,sum(P[k].values()),dict(P[k].most_common()))
print(sorted(R.items()))
