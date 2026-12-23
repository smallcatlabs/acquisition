#!/usr/bin/env python3
"""Do answers to a review remove more since the prompt stopped asking for "the smallest fix" (6062ff90c, 2026-11-25)?
Net lines of commits whose message says they answer a review (by words, so approximate; <1,500 net lines)."""
import subprocess,re,sys,os,collections,statistics as st
sys.dont_write_bytecode=True
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); from answers import cls
raw=subprocess.run(["git","log","--first-parent","--since=2026-10-19","--format=\x01%H\x02%as\x02%s\x02%b\x03","--numstat"],capture_output=True,text=True,errors="replace").stdout
o=collections.defaultdict(list)
for x in raw.split("\x01")[1:]:
    h,d,s,r=x.split("\x02",3); b,ns=r.split("\x03",1)
    if not re.search(r"(?i)cold review (of|at|answered)|review'?s? (answered|finding)|answers? (the|its|roadmap/reviews)|fix round|review at [0-9a-f]{7}",s+"\n"+b[:400]) or re.search(r"(?m)^Step: ",b) or re.search(r"(?i)^(reviews?|roadmap|briefs?|decisions|audits):",s): continue
    c=collections.Counter()
    for l in ns.strip().splitlines():
        a,m,p=l.split("\t")
        if a!="-": c[cls(p)]+=int(a)-int(m)
    if sum(abs(v) for v in c.values())<1500 and (c["prod"] or c["test"]): o["before" if d<"2026-11-25" else "after"].append((c["prod"],c["test"]))
for k,v in o.items(): print(k,len(v),"net product lines: median",st.median(a for a,_ in v),"| net test lines: median",st.median(b for _,b in v),"| share where product shrinks",round(sum(a<0 for a,_ in v)/len(v),2))
