import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
# python3 -I build_qt.py [E]  -- qt-weekly.tsv, qt-commit-trailers.tsv, qt-instructions.tsv (+ rust-instructions.tsv, same method on $E)
import sys,subprocess,csv,os,json,collections,datetime,re
D=os.path.dirname(os.path.abspath(__file__)); RAW=D+'/raw'
E=sys.argv[1] if len(sys.argv)>1 else os.environ['ACQ_REPO']
Q=os.environ['ACQ_QT_REPO']
def git(repo,*a): return subprocess.run(['git','-C',repo,*a],capture_output=True,text=True,check=True).stdout
def dt(s): return datetime.datetime.fromisoformat(s.replace('Z','+00:00'))
def wk(s): y,w,_=dt(s).isocalendar(); return f'{y}-W{w:02d}'
def tsv(name,h,rows):
    with open(f'{D}/{name}','w',newline='') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n'); w.writerow(h)
        for r in rows: w.writerow(r)
SINCE='2026-07-01'
# commits: committer date (strict ISO); UTC week by converting
fmt='%H%x1f%P%x1f%cI%x1f%aI%x1f%(trailers:key=Assisted-by,valueonly,separator=%x1e)%x1f%(trailers:key=Co-Authored-By,valueonly,separator=%x1e)%x1d'
raw=git(Q,'log','origin/master','--since='+SINCE+'T00:00:00Z',f'--format={fmt}')
com=[]
for rec in raw.split('\x1d'):
    rec=rec.strip('\n')
    if not rec: continue
    h,p,c,a,t1,t2=rec.split('\x1f')
    com.append(dict(h=h,merge=len(p.split())>1,c=c,a=a,tr=[('Assisted-by',x.strip()) for x in t1.split('\x1e') if x.strip()]+[('Co-Authored-By',x.strip()) for x in t2.split('\x1e') if x.strip()]))
def utcwk(s): return wk(dt(s).astimezone(datetime.timezone.utc).isoformat())
issues=[i for p in json.load(open(RAW+'/q_issues.json')) for i in p if 'pull_request' not in i]
prs=[json.load(open(f'{RAW}/pr_q/{n}.json')) for n in open(RAW+'/pr_q_nums.txt').read().split()]
rels=[r for p in json.load(open(RAW+'/q_releases.json')) for r in p]
W=collections.defaultdict(lambda:collections.defaultdict(int)); tags=collections.defaultdict(list); tr=collections.Counter()
for c in com:
    w=utcwk(c['c']); W[w]['commits']+=1; W[w]['nonmerge']+=0 if c['merge'] else 1
    W[w]['with_model_trailer']+=1 if c['tr'] else 0
    for k,v in set(c['tr']): tr[(w,k,v)]+=1
for i in issues:
    if i['created_at']>=SINCE: W[wk(i['created_at'])]['issues_opened']+=1
    if i['closed_at'] and i['closed_at']>=SINCE: W[wk(i['closed_at'])]['issues_closed']+=1
for p in prs:
    if p['created_at']>=SINCE: W[wk(p['created_at'])]['prs_opened']+=1
    if p['merged_at'] and p['merged_at']>=SINCE: W[wk(p['merged_at'])]['prs_merged']+=1
for r in rels:
    if r['published_at'] and r['published_at']>=SINCE: W[wk(r['published_at'])]['releases']+=1; tags[wk(r['published_at'])].append(r['tag_name'])
rows=[]
for w in sorted(W):
    m=collections.Counter()
    for (ww,k,v),n in tr.items():
        if ww==w: m[re.sub(r'\s*<.*','',v)]+=n
    d=W[w]; rows.append([w]+[d[k] for k in ('commits','nonmerge','with_model_trailer','prs_opened','prs_merged','issues_opened','issues_closed','releases')]+[';'.join(tags[w][:40])+(f';...(+{len(tags[w])-40})' if len(tags[w])>40 else ''),';'.join(f'{k}={v}' for k,v in sorted(m.items()))])
tsv('qt-weekly.tsv',['week_iso_utc','commits','nonmerge_commits','commits_with_model_trailer','prs_opened','prs_merged','issues_opened','issues_closed','releases_published','release_tags','model_trailer_counts(commit_count_per_name)'],rows)
tsv('qt-commit-trailers.tsv',['week','trailer','value','commits'],[[w,k,v,n] for (w,k,v),n in sorted(tr.items())])
print('qt commits since',SINCE,len(com),'check rev-list',git(Q,'rev-list','--count','origin/master','--since='+SINCE+'T00:00:00Z').strip())

# instruction sizes at each week's last commit
def sizes(repo,ref,docdirs):
    ls=git(repo,'ls-tree','-r','-l',ref)
    s=collections.Counter(); n=collections.Counter()
    for ln in ls.splitlines():
        meta,path=ln.split('\t',1); sz=meta.split()[3]
        if sz=='-': continue
        sz=int(sz)
        if path in('AGENTS.md','CLAUDE.md'): s[path]=sz
        for d in docdirs:
            if path.startswith(d+'/'): s[d]+=sz; n[d]+=1
    return s,n
def weekly(repo,ref,docdirs,fn,start):
    log=git(repo,'log',ref,'--format=%H %cI').splitlines()
    byw={}
    for ln in log:
        h,c=ln.split(); w=utcwk(c)
        if c[:10]<start: continue
        if w not in byw: byw[w]=(h,c)   # log is newest-first, so first seen = last commit of week
    rows=[]
    for w in sorted(byw):
        h,c=byw[w]; s,n=sizes(repo,h,docdirs)
        rows.append([w,h[:10],c]+[s['AGENTS.md'],s['CLAUDE.md']]+[x for d in docdirs for x in (s[d],n[d])])
    tsv(fn,['week_iso_utc','last_commit','commit_time','AGENTS.md_bytes','CLAUDE.md_bytes']+[y for d in docdirs for y in (d+'_bytes',d+'_files')],rows)
weekly(Q,'origin/master',['docs'],'qt-instructions.tsv','2026-07-01')
weekly(E,'HEAD',['docs','decisions','roadmap','audits'],'rust-instructions.tsv','2026-10-19')
