#!/usr/bin/env python3
"""steps.py: one row per close commit with a `Step:` trailer.
first = earliest commit, in the 45 days before the close, that names the step id (in its
message) or touches roadmap/briefs/<id>*.md or roadmap/reviews/<id>-*; for an id ending in an
issue number (area-NNN) a message naming #NNN in its subject counts too; an id of one plain word is matched by paths alone.
n = such commits, close included. days = first to close by author time (three rebased batches carry one committer time)."""
import subprocess,re
raw=subprocess.run(['git','log','--no-merges','--since=2026-10-01','--name-only','--date=format:%G-W%V','--format=\x01%H\x02%at\x02%cd\x02%s\x02%b\x02'],capture_output=True,text=True).stdout
C=[]
for r in raw.split('\x01')[1:]:
    h,ct,w,s,b,files=r.split('\x02');C.append((h,int(ct),w,s,b,files.split()))
f=open('steps.tsv','w');f.write('commit\tweek\tstep\tdays\tn\treviews\tsubject\n');t=open('steps-text.txt','w')
for i,(h,ct,w,s,b,_) in enumerate(C):
    m=re.search(r'^Step: *(\S+)',b,re.M)
    if not m: continue
    sid=m.group(1).strip('.,');iss=re.search(r'^[a-z]+-(\d{2,3})$',sid)
    pat=re.compile(re.escape(sid)+r'(?![\w-]*\w-)(?!\d)')
    hits=[]
    for (h2,c2,w2,s2,b2,fs) in C[i:]:
        if ct-c2>45*86400: continue
        if (re.search(r'[\d-]',sid) and pat.search(s2+' '+b2)) or any(x.startswith((f'roadmap/briefs/{sid}.',f'roadmap/briefs/{sid}-',f'roadmap/reviews/{sid}-')) for x in fs) or (iss and re.search('#'+iss.group(1)+r'\b',s2)): hits.append(c2)
    f.write(f"{h[:10]}\t{w}\t{sid}\t{(ct-min(hits or [ct]))/86400:.2f}\t{len(hits) or 1}\t{len(re.findall('^Review: ',b,re.M))}\t{s}\n")
    t.write(f"## {h[:9]} {w} {sid} | {s}\n{re.sub(chr(10),' ',b)[:330]}\n")
