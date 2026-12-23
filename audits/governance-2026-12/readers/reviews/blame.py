#!/usr/bin/env python3
"""For every later build review (2nd+ of its step): each finding's first file:line, blamed at the reviewed commit.
A line is 'fix' if the commit that wrote it is not an ancestor of the previous review's target (written since that review),
'near' if not but a line within 15 was, 'old' otherwise. 'rewritten': the previous target is no ancestor of this one (a replayed branch or a parallel part). usage: blame.py <scratch>; -> blame.tsv + summary"""
import csv,re,subprocess,os,sys,collections,datetime
here=os.path.dirname(os.path.abspath(__file__)); S=sys.argv[1] if len(sys.argv)>1 else ""
def g(*a): return subprocess.run(["git",*a],capture_output=True,text=True,errors="replace")
R=[r for r in csv.DictReader(open(here+"/reviews.tsv"),delimiter="\t") if r["prompt"]=="0" and r["kind"]=="build"]
by=collections.defaultdict(list)
for r in R: by[r["step"]].append(r)
F=re.compile(r"^\s*(?:[-*]|\d+\.|#+)?\s*\W*(?:\[?\**P([123])\b|Finding \d)")
CIT=re.compile(r"((?:[\w.@-]+/)*\.?[\w.-]+\.(?:rs|sh|py|js|css|md|toml|yml|html|txt|sql)|(?:\.githooks|hooks)/[\w-]+)`?(?::|#L|`?, line )(\d+)")
def findings(t):
    out=[];cur=None
    for l in t.splitlines():
        m=re.match(r"^\s{0,1}(?:[-*]|\d+\.)\s",l) or re.match(r"^\*\*P[123]",l) or re.match(r"^#",l)
        if m:
            cur=None
            p=re.search(r"\bP([123])\b",l[:90])
            if p and not re.match(r"^\s*[-*]\s+\**(Not|Nit|Brief|Plan|Prompt)",l): cur=[p[1],l]; out.append(cur)
        elif cur is not None: cur[1]+="\n"+l
    return out
tree={}
def files(c):
    if c not in tree: tree[c]=g("ls-tree","-r","--name-only",c).stdout.splitlines()
    return tree[c]
if __name__=="__main__":
    w=csv.writer(open(here+"/blame.tsv","w"),delimiter="\t",lineterminator="\n"); w.writerow("week file round sev path line class".split())
    T=collections.Counter(); W=collections.defaultdict(collections.Counter)
    for s,l in by.items():
        l.sort(key=lambda r:datetime.datetime.fromisoformat(r["added"]))
        for i,r in enumerate(l):
            if i==0: continue
            t=open(f"{S}/rv/{r['file']}").read(); prev=l[i-1]
            wk=datetime.date.fromisoformat(r["added"][:10]).strftime("%G-W%V")
            linear=g("merge-base","--is-ancestor",prev["target"],r["target"]).returncode==0
            for sev,txt in findings(t):
                c=CIT.search(txt); cl="nocite"; p=ln=""
                if c:
                    p,ln=c[1],int(c[2]); fs=[f for f in files(r["target"]) if f==p or f.endswith("/"+p)]
                    if not fs: 
                        q=re.sub(r"^.*?(crates|tools|decisions|roadmap)/",r"\1/",p); fs=[f for f in files(r["target"]) if f.endswith(q)]
                    if not linear: cl="rewritten"
                    elif len(fs)!=1: cl="ambiguous" if fs else "nofile"
                    else:
                        b=g("blame","-l","-s","-L",f"{ln},{ln}",r["target"],"--",fs[0]).stdout
                        if not b: cl="noline"
                        else:
                            h=b.split()[0].lstrip("^"); 
                            anc={}
                            def new(h):
                                if h not in anc: anc[h]=g("merge-base","--is-ancestor",h,prev["target"]).returncode!=0
                                return anc[h]
                            cl="fix" if new(h) else "old"
                            if cl=="old":
                                m=len(g("show",f"{r['target']}:{fs[0]}").stdout.splitlines())
                                bb=g("blame","-l","-s","-L",f"{max(1,ln-15)},{min(m,ln+15)}",r["target"],"--",fs[0]).stdout.splitlines()
                                if any(new(x.split()[0].lstrip("^")) for x in bb): cl="near"
                w.writerow([wk,r["file"],i+1,sev,p,ln,cl]); T[cl]+=1; W[wk][cl]+=1
    print(T); 
    for k in sorted(W): print(k,dict(W[k]))
