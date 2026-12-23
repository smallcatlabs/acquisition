"""Before / after / +2w / +4w / +8w (and HEAD) of what a clean-up cleaned.
usage: regrowth.py tables/series.tsv > tables/regrowth.tsv
'before' is the last row strictly before the first clean-up commit's day began to move the measure
(given as a timestamp), 'after' the last row at or before the end timestamp."""
import csv,sys,datetime as d
R=list(csv.DictReader(open(sys.argv[1]),delimiter='\t'))
for r in R:
    r['t']=d.datetime.fromisoformat(r['time'].replace('Z','+00:00'))
    g=lambda *k:sum(int(r[x]) for x in k)
    r['entry_docs']=g('agents','context')
    r['standing']=g('agents','context','decisions','road','skills','checklist','testing_notes','slices')
    r['road+ledger']=g('road','ledger')
    r['checkers']=g('checks','breakers','bothy','gate')
    r['papers']=g('briefs','reviews')
def at(t):
    p=None
    for r in R:
        if r['t']<=t:p=r
    return p
T=lambda s:d.datetime.fromisoformat(s+'+00:00')
C=[# name, start, end, measures
('settle the record, 09-02','2026-09-02T12:00','2026-09-04T06:00',['entry_docs','decisions','standing','live']),
('governance reset, 10-20','2026-10-20T00:00','2026-10-21T06:00',['entry_docs','decisions','standing','live','slices','checkers']),
('governance rebuild, 11-09','2026-11-09T18:00','2026-11-11T06:00',['road','road+ledger','agents','decisions','standing','live','papers','checkers']),
('registry retirement, 11-27','2026-11-27T05:00','2026-11-28T06:00',['decisions','live','standing','agents']),
('road as numbers, 12-06','2026-12-06T12:00','2026-12-07T18:00',['road','standing','decisions','process']),
]
print('\t'.join(['clean-up','measure','before','after','+1w','+2w','+4w','+8w','HEAD','day it passed the before']))
end=R[-1]['t']
for n,s,e,ms in C:
    b,a=at(T(s)),at(T(e))
    for m in ms:
        row=[n,m,str(b[m]),str(a[m])]
        for w in (1,2,4,8):
            t=T(e)+d.timedelta(weeks=w);row.append(str(at(t)[m]) if t<=end else '-')
        row.append(str(R[-1][m]))
        p=next((r['time'][:10] for r in R if r['t']>T(e) and int(r[m])>=int(b[m])),'never') if int(a[m])<int(b[m]) else 'n/a'
        row.append(p);print('\t'.join(row))
