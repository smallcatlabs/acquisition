"""Runs of each loop per ISO week, from git and the ledgers. Run at the repository root.
reviews: files first added under any path matching reviews/ (roadmap/reviews, spikes' review dirs), split brief / build by name.
seats: SEAT-LEDGER rows that ran (not 'fates' rows) plus the pre-ledger seat REPORT files.
live: RUN-LEDGER rows. closes: commits with a 'Step:' trailer. fixes: subjects naming a fix."""
import subprocess,re,collections,datetime
def git(*a): return subprocess.run(['git',*a],capture_output=True,text=True).stdout
wk=lambda d:(lambda x:f'{x[0]}-W{x[1]:02d}')(datetime.date.fromisoformat(d).isocalendar())
T=collections.defaultdict(collections.Counter); S='--since=2026-08-16'
for l in git('log',S,'--format=%ad|%s','--date=short').splitlines(): T[wk(l[:10])]['commits']+=1
seen=set();d=None
for l in git('log',S,'--reverse','--diff-filter=A','--name-only','--format=@%ad','--date=short').splitlines():
    if l.startswith('@'): d=l[1:]; continue
    if re.search(r'(^|/)reviews?/',l) and l.endswith(('.md','.txt')):
        b=l.rsplit('/',1)[1]
        if b in seen: continue
        seen.add(b); T[wk(d)]['review:brief' if 'brief' in b or 'design' in b else 'review:build']+=1
    if l.startswith('audits/') and re.search(r'/seat[^/]*/.*REPORT',l): T[wk(d)]['seat-report']+=1
for f,k in (('RUN-LEDGER.md','live'),('SEAT-LEDGER.md','seat')):
    for l in open(f):
        m=re.match(r'\| (2026-\d\d-\d\d)',l)
        if m and not('fates' in l[:120]): T[wk(m[1])][k]+=1
for l in git('log',S,'--grep=^Step: ','--format=%ad','--date=short').splitlines(): T[wk(l)]['closes']+=1
# the owner's sittings at a surface of the tool, read by hand from the record (OWNER in uses.tsv)
import os
for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'sittings.tsv')):
    if l[:4]=='2026': T[wk(l[:10])]['owner sits']+=1
C=['commits','closes','review:brief','review:build','seat','seat-report','live','owner sits']
print('week    ',*[f'{c:>12}' for c in C])
for w in sorted(T): print(w,*[f'{T[w][c]:>12}' for c in C])
print('total   ',*[f'{sum(T[w][c] for w in T):>12}' for c in C])
