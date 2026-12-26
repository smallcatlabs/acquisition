import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
# python3 -I build_ledgers.py [E]  -- runs.tsv, seats.tsv, history.tsv from the tree's markdown tables
import sys,re,csv,os
D=os.path.dirname(os.path.abspath(__file__))
E=sys.argv[1] if len(sys.argv)>1 else os.environ['ACQ_REPO']
def split(line):
    cells=[];cur='';tick=False
    for ch in line.strip()[1:-1]:
        if ch=='`': tick=not tick
        if ch=='|' and not tick: cells.append(cur.strip());cur=''
        else: cur+=ch
    cells.append(cur.strip()); return cells
def table(path):
    rows=[];hdr=None
    for ln in open(path,encoding='utf8'):
        if not ln.startswith('|'): continue
        c=split(ln)
        if hdr is None: hdr=c;continue
        if all(set(x)<=set('- ') for x in c): continue
        rows.append(c)
    return hdr,rows
def out(name,hdr,rows):
    with open(f'{D}/{name}','w',newline='') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n'); w.writerow(hdr)
        for r in rows: w.writerow([x.replace('\t',' ').replace('\n',' ') for x in r])
DT=re.compile(r'\d{4}-\d\d-\d\d')
for src,dst,dcol in (('RUN-LEDGER.md','runs.tsv',0),('SEAT-LEDGER.md','seats.tsv',0)):
    h,rows=table(f'{E}/{src}')
    bad=[r for r in rows if len(r)!=len(h)]
    out(dst,['row_date_iso','row_date_end_iso']+h,[[ (DT.search(r[dcol]) or [''])[0], (DT.findall(r[dcol])[-1] if DT.findall(r[dcol]) else '')]+r for r in rows])
    after=sum(1 for r in rows if DT.search(r[dcol]) and DT.search(r[dcol])[0]>'2026-10-27')
    on=sum(1 for r in rows if DT.search(r[dcol]) and DT.search(r[dcol])[0]=='2026-10-27')
    print(src,'rows',len(rows),'badcols',len(bad),'after 2026-10-27:',after,'on 2026-10-27:',on)
h,rows=table(f'{E}/HISTORY.md')
out('history.tsv',h,rows); print('HISTORY rows',len(rows),sum(1 for r in rows if r[2]>'2026-10-27'))
