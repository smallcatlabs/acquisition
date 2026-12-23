#!/usr/bin/env python3
"""Bytes of each kind of governing text at the first-parent commit nearest the end of each week. python3 -I bulk.py > bulk.tsv"""
import subprocess,re,datetime
g=lambda *a: subprocess.run(["git",*a],capture_output=True,text=True,errors="replace").stdout
P="spikes/rust-playground/"
K=[("entry+registry",r"^(AGENTS|CONTEXT)\.md$|^decisions/"),("skills+prompts",r"^\.claude/skills/|^roadmap/briefs/(TEMPLATE|.*PROMPT)|^LIVE-TESTING\.md$"),
("checklist",r"^REVIEW-CHECKLIST\.md$"),("checks",r"^tools/(gate|.*-check)\.sh$|^tools/(bothy|road)\.py$|^\.githooks/"),("breakers",r"breakers\.sh$"),("workflows",r"^\.github/workflows/"),
("slice+road",r"^[A-Z0-9-]+SLICE\.md$|^NETWORK-CLEANUP\.md$|^roadmap/README\.md$"),("audits",r"^audits/"),("briefs+reviews",r"^roadmap/(briefs|reviews)/"),("ledgers",r"LEDGER\.md$"),("rust src+tests",r"^crates/.*\.rs$")]
print("week_end\tcommit\t"+"\t".join(k for k,_ in K))
d=datetime.date(2026,8,30)
while d<=datetime.date(2026,12,27):
    h=g("log","--first-parent","-1","--format=%h",f"--until={d}T23:59:59","HEAD").strip()
    t=g("ls-tree","-r","-l",h).splitlines(); fs=[(x.split("\t")[1],x.split()[3]) for x in t]
    root=P if any(f.startswith(P) for f,_ in fs) else ""
    c={k:0 for k,_ in K}
    for f,s in fs:
        if root and not f.startswith(root): continue
        q=f[len(root):]
        for k,r in K:
            if re.search(r,q): c[k]+=int(s) if s!="-" else 0; break
    print(f"{d}\t{h}\t"+"\t".join(str(c[k]) for k,_ in K)); d+=datetime.timedelta(days=7)
