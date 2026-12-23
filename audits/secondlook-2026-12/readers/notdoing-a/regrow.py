#!/usr/bin/env python3
"""Per-crate running total of test lines (*.rs under a tests/ dir or tests.rs) from git log --numstat --no-renames,
origin/main; prints each commit that cut a crate's total by >=250 lines, the total before, after, now,
and the first later commit at which the total was back at 'before'."""
import subprocess,re,collections,sys
ref=sys.argv[1] if len(sys.argv)>1 else 'origin/main'
o=subprocess.run(['git','log','--reverse','--no-renames','--numstat','--format=@%h %cs %s',ref,'--','crates/'],capture_output=True,text=True).stdout
tot=collections.Counter(); series=collections.defaultdict(list); cur=None; d=collections.Counter()
def flush():
    for c,v in d.items():
        if v: tot[c]+=v; series[c].append((cur,v,tot[c]))
for l in o.splitlines():
    if l.startswith('@'): flush() if cur else None; cur=l[1:]; d=collections.Counter(); continue
    m=re.match(r'(\d+)\t(\d+)\tcrates/([^/]+)/(.*\.rs)$',l)
    if m and ('tests/' in m[4] or m[4].endswith('tests.rs')): d[m[3][12:]]+=int(m[1])-int(m[2])
flush()
for c,s in series.items():
    for i,(h,v,t) in enumerate(s):
        if v<=-250:
            back=next((x for x in s[i+1:] if x[2]>=t-v),None)
            print(f"{c}: {t-v}->{t} ({v}) {h[:90]} | now {s[-1][2]} | back: {back[0][:70] if back else 'no'}")
