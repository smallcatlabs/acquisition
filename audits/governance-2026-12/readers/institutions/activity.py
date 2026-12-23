#!/usr/bin/env python3
"""Per ISO week since 2026-08-16 (non-merge commits reachable from HEAD, the C++ tree's paths left out):
commits by kind of path, `retired X; held by Y` lines and those naming no holder, registry births/amendments/ends.
python3 -I activity.py > activity.tsv"""
import subprocess,re,collections,datetime,csv,os
H=os.path.dirname(os.path.abspath(__file__))
P="spikes/rust-playground/"
o=subprocess.run(["git","log","--no-merges","--since=2026-08-16","--format=%x1e%h%x1f%as%x1f%s%x1f%b%x1d","--name-only","HEAD"],capture_output=True,text=True,errors="replace").stdout
W=collections.defaultdict(collections.Counter)
def wk(d): 
    y=datetime.date.fromisoformat(d); return (y-datetime.timedelta(days=y.weekday())).isoformat()
def kind(p):
    p=p[len(P):] if p.startswith(P) else p
    if re.match(r"crates/|Cargo\.|deny\.toml|rust-toolchain|\.cargo/|\.config/",p): return "code"
    if re.match(r"tools/|\.github/|\.githooks/|\.claude/settings",p): return "tool"
    if re.match(r"docs/design/|search/|brainstorming-notes/",p): return "research"
    return "doc"
rl=[]; seen=set(); dup=0
for c in o.split("\x1e")[1:]:
    head,files=c.split("\x1d",1); h,d,s,b=head.split("\x1f",3); w=W[wk(d)]
    fs=[f for f in files.split("\n") if f.strip()]
    if not fs: continue
    if (d,s) in seen: dup+=1; continue   # a commit replayed on another line of history, same day and subject
    seen.add((d,s))
    ks={kind(f) for f in fs}
    w["commits"]+=1
    w["code" if "code" in ks else "tool" if "tool" in ks else "doc" if "doc" in ks else "research"]+=1
    txt=re.sub(r"\n(?!retired |\n)"," ",b)
    for m in re.finditer(r"^retired (.+)$",txt,re.M):
        t=m.group(1)
        if not re.search(r"held by|not held",t): continue
        w["retired_lines"]+=1
        if re.search(r"not held|held by nothing",t): w["retired_unheld"]+=1; rl.append((d,h,t[:300]))
for r in csv.DictReader(open(H+"/lifecycle.tsv"),delimiter="\t",quoting=csv.QUOTE_NONE):
    W[wk(r["born"])]["rule_births"]+=1
    if r["end_date"]: W[wk(r["end_date"])]["rule_ends"]+=1
for r in csv.DictReader(open(H+"/amendments.tsv"),delimiter="\t",quoting=csv.QUOTE_NONE): W[wk(r["date"])]["rule_amends"]+=1
K=["commits","code","tool","doc","research","rule_births","rule_amends","rule_ends","retired_lines","retired_unheld"]
print("week\t"+"\t".join(K))
for w in sorted(W): print(w+"\t"+"\t".join(str(W[w][k]) for k in K))
print("total\t"+"\t".join(str(sum(W[w][k] for w in W)) for k in K))
with open(H+"/retired-unheld.tsv","w") as f:
    for r in sorted(rl): f.write("\t".join(r)+"\n")

import sys; print("replayed commits left out:",dup,file=sys.stderr)
