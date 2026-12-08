import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
# python3 -I build_gh.py   -- builds tables 1-6,9(part),10 from raw/ (fetched by the gh commands in README.md)
import json,glob,os,re,datetime,statistics,collections,csv
D=os.path.dirname(os.path.abspath(__file__)); RAW=D+'/raw'
def L(f): return [x for p in json.load(open(f'{RAW}/{f}.json')) for x in p]
def tsv(name,header,rows):
    with open(f'{D}/{name}','w',newline='') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n')
        w.writerow(header)
        for r in rows: w.writerow([str(c).replace('\t',' ').replace('\n','\\n').replace('\r','') if c is not None else '' for c in r])
def dt(s): return datetime.datetime.fromisoformat(s.replace('Z','+00:00')) if s else None
def wk(s):
    y,w,_=dt(s).isocalendar(); return f'{y}-W{w:02d}'
def blen(s): return len((s or '').encode())
def lab(i,p): return ';'.join(sorted(l['name'] for l in i['labels'] if l['name'].startswith(p)))
def other(i): return ';'.join(sorted(l['name'] for l in i['labels'] if not l['name'].startswith(('area:','trigger:'))))

# ---- Rust issues
iss=[i for i in L('r_issues') if 'pull_request' not in i]
ev=L('r_events'); comments=L('r_comments')
closing=collections.defaultdict(list)
for e in ev:
    if e['event']=='closed': closing[e['issue']['number']].append(e)
rows=[]
for i in sorted(iss,key=lambda i:i['number']):
    ce=sorted(closing.get(i['number'],[]),key=lambda e:e['created_at'])
    last=ce[-1] if ce else None
    rows.append([i['number'],i['title'],i['state'],i.get('state_reason') or '',i['created_at'],i['closed_at'] or '',i['user']['login'],
      lab(i,'area:'),lab(i,'trigger:'),other(i),blen(i['body']),i['comments'],(last or {}).get('commit_id') or '',(last or {}).get('actor',{}).get('login','') if last else '',len(ce)])
tsv('issues.tsv',['number','title','state','state_reason','created_at','closed_at','author','area_labels','trigger_labels','other_labels','body_bytes','comments','closing_commit','closed_by_login','closed_events'],rows)

# ---- ruling issues
SIG=re.compile(r'(owner|Tom\b|Assisted-by|Co-Authored|Claude|Opus|Fable|Sonnet|^\s*>|^\s*[—–-]{1,2}\s*\w+\s*$|decided|ruling:|answer)',re.I|re.M)
def signals(b):
    out=[]
    for ln in (b or '').splitlines():
        if SIG.search(ln): out.append(ln.strip()[:160])
        if len(out)>=4: break
    return ' || '.join(out)
def first(b,n=300): return (b or '')[:n].replace('\r','')
byn={i['number']:i for i in iss}
rrows=[];crows=[]
for f in sorted(glob.glob(RAW+'/timelines/*.json'),key=lambda f:int(os.path.basename(f)[:-5])):
    n=int(os.path.basename(f)[:-5]); i=byn[n]
    tl=[e for p in json.load(open(f)) for e in p]
    adds=[(e['created_at'],e['actor']['login']) for e in tl if e['event']=='labeled' and e['label']['name']=='trigger:ruling']
    rems=[(e['created_at'],e['actor']['login']) for e in tl if e['event']=='unlabeled' and e['label']['name']=='trigger:ruling']
    cm=[e for e in tl if e['event']=='commented']
    clos=[e for e in tl if e['event']=='closed']
    reop=[e for e in tl if e['event']=='reopened']
    refs=[e for e in tl if e['event']=='cross-referenced']
    rrows.append([n,i['title'],i['created_at'],i['user']['login'],';'.join(a for a,_ in adds),';'.join(b for _,b in adds),';'.join(a for a,_ in rems),';'.join(b for _,b in rems),
      'yes' if any(l['name']=='trigger:ruling' for l in i['labels']) else 'no',i['state'],i.get('state_reason') or '',i['closed_at'] or '',';'.join(e['created_at'] for e in reop),
      (clos[-1].get('commit_id') or '') if clos else '',lab(i,'area:'),lab(i,'trigger:'),blen(i['body']),len(cm),
      ';'.join(e['created_at'] for e in cm),';'.join((e['actor']['login'] if e.get('actor') else (e.get('user') or {}).get('login','')) for e in cm),';'.join(str(blen(e['body'])) for e in cm),
      len(refs),signals(i['body']),first(i['body']),' ## '.join(first(e['body']) for e in cm)])
    for k,e in enumerate(cm):
        a=(e.get('actor') or e.get('user') or {}).get('login','')
        crows.append([n,k+1,e['created_at'],a,e.get('author_association',''),blen(e['body']),signals(e['body']),first(e['body'])])
tsv('ruling-issues.tsv',['number','title','opened_at','opened_by','label_added_at','label_added_by','label_removed_at','label_removed_by','label_on_now','state','state_reason','closed_at','reopened_at','closing_commit','area_labels','trigger_labels_now','body_bytes','n_comments','comment_times','comment_authors','comment_bytes','n_cross_references','body_signals','body_first300','comments_first300_joined_by_##'],rrows)
tsv('ruling-comments.tsv',['number','comment_no','created_at','author_login','author_association','bytes','signals','first300'],crows)

# ---- weekly issues
def weeks(a,b):
    d=a;out=[]
    while d<=b: y,w,_=d.isocalendar(); out.append(f'{y}-W{w:02d}'); d+=datetime.timedelta(days=7)
    return out
def wend(w):
    y,wn=w.split('-W'); return datetime.datetime.combine(datetime.date.fromisocalendar(int(y),int(wn),7),datetime.time(23,59,59),datetime.timezone.utc)
def weekly_issues(iss,fn):
    allw=weeks(dt(min(i['created_at'] for i in iss)).date(),dt('2026-12-07T00:00:00Z').date())
    trig=sorted({l['name'] for i in iss for l in i['labels'] if l['name'].startswith('trigger:')})
    area=sorted({l['name'] for i in iss for l in i['labels'] if l['name'].startswith('area:')})
    labs=trig+area
    hdr=['week','opened','closed','open_at_week_end']+['opened:'+x for x in labs]+['closed:'+x for x in labs]+['opened:no_trigger_label','closed:no_trigger_label']
    rows=[]
    for w in allw:
        op=[i for i in iss if wk(i['created_at'])==w]; cl=[i for i in iss if i['closed_at'] and wk(i['closed_at'])==w]
        e=wend(w); oe=sum(1 for i in iss if dt(i['created_at'])<=e and not (i['closed_at'] and dt(i['closed_at'])<=e))
        has=lambda i,x: any(l['name']==x for l in i['labels'])
        notr=lambda i: not any(l['name'].startswith('trigger:') for l in i['labels'])
        rows.append([w,len(op),len(cl),oe]+[sum(has(i,x) for i in op) for x in labs]+[sum(has(i,x) for i in cl) for x in labs]+[sum(notr(i) for i in op),sum(notr(i) for i in cl)])
    tsv(fn,hdr,rows)
weekly_issues(iss,'issues-weekly.tsv')

# ---- PRs
def prrows(d,extra=False,rev=None):
    rows=[]
    for f in sorted(glob.glob(f'{RAW}/{d}/*.json'),key=lambda f:int(os.path.basename(f)[:-5])):
        p=json.load(open(f))
        end=p['merged_at'] or p['closed_at']
        r=[p['number'],p['title'],p['user']['login'],p['created_at'],p['merged_at'] or '',p['closed_at'] or '','merged' if p['merged_at'] else p['state'],p['changed_files'],p['additions'],p['deletions'],p['commits'],p['base']['ref'],p['head']['ref'],p.get('draft','')]
        if extra:
            nrev=sum(len(x) for x in json.load(open(f'{RAW}/{rev}/{p["number"]}.json')))
            hrs=round((dt(p['merged_at'])-dt(p['created_at'])).total_seconds()/3600,2) if p['merged_at'] else ''
            r+=[hrs,p['review_comments'],p['comments'],nrev]
        rows.append(r)
    return rows
H=['number','title','author','created_at','merged_at','closed_at','state','files_changed','additions','deletions','commits','base','head','draft']
tsv('prs.tsv',H,prrows('pr_r'))
tsv('qt-prs.tsv',H+['hours_open_to_merge','review_comments','issue_comments','reviews'],prrows('pr_q',True,'rev_q'))

# ---- releases
def rel(name,fn):
    rows=[]
    for r in L(name):
        base=[r['tag_name'],r['name'] or '',r['created_at'],r['published_at'] or '',r['draft'],r['prerelease'],r['target_commitish'],r['author']['login']]
        if not r['assets']: rows.append(base+['','','',''])
        for a in r['assets']: rows.append(base+[a['name'],a['size'],a['download_count'],a['updated_at']])
    tsv(fn,['tag','name','created_at','published_at','draft','prerelease','target_commitish','author','asset_name','asset_size_bytes','asset_download_count','asset_updated_at'],rows)
rel('r_releases','releases.tsv'); rel('q_releases','qt-releases.tsv')

# ---- CI
runs={}
for f in glob.glob(RAW+'/runs/*.json'):
    for p in json.load(open(f)):
        for r in p['workflow_runs']: runs[r['id']]=r
jobs={}
jrows=[]
for f in glob.glob(RAW+'/jobs/*.json'):
    rid=int(os.path.basename(f)[:-5])
    js=json.load(open(f)).get('jobs',[]); jobs[rid]=js
    for j in js:
        q=(dt(j['started_at'])-dt(j['created_at'])).total_seconds() if j['started_at'] and j['created_at'] else ''
        d=(dt(j['completed_at'])-dt(j['started_at'])).total_seconds() if j['completed_at'] and j['started_at'] else ''
        jrows.append([rid,j['name'],j['workflow_name'],','.join(j['labels']),j['runner_name'] or '',j['runner_group_name'] or '',j['conclusion'] or '',j['created_at'],j['started_at'] or '',j['completed_at'] or '',q,d])
tsv('ci-jobs-sample.tsv',['run_id','job_name','workflow','labels','runner_name','runner_group','conclusion','job_created','job_started','job_completed','queue_seconds','job_seconds'],sorted(jrows))
def wf(r): return 'dependabot (dynamic)' if r['event']=='dynamic' else r['name']
def dur(r): return (dt(r['updated_at'])-dt(r['run_started_at'] or r['created_at'])).total_seconds()
crow=[]
for r in sorted(runs.values(),key=lambda r:r['created_at']):
    js=jobs.get(r['id'])
    sh=''; lbl=''
    if js is not None:
        s={('self-hosted' in j['labels']) for j in js}
        sh='yes' if s=={True} else 'no' if s=={False} else 'mixed' if s else 'nojobs'
        lbl=';'.join(sorted({','.join(j['labels']) for j in js}))
    crow.append([r['id'],wf(r),r['name'] if r['event']=='dynamic' else '',r['event'],r['head_branch'],r['head_sha'],r['conclusion'] or '',r['status'],r['created_at'],r['run_started_at'] or '',r['updated_at'],round(dur(r)),r['run_attempt'],sh,lbl])
tsv('ci-runs.tsv',['run_id','workflow','dependabot_run_name','event','branch','head_sha','conclusion','status','created_at','run_started_at','updated_at','duration_s','run_attempt','self_hosted_sampled','job_labels_sampled'],crow)
g=collections.defaultdict(list)
for r in runs.values(): g[(wk(r['created_at']),wf(r))].append(r)
def pct(v,q):
    v=sorted(v);k=(len(v)-1)*q;f=int(k);c=min(f+1,len(v)-1);return round(v[f]+(v[c]-v[f])*(k-f))
conc=sorted({(r['conclusion'] or 'none') for r in runs.values()})
rows=[]
for (w,n),rs in sorted(g.items()):
    d=[dur(r) for r in rs]; c=collections.Counter(r['conclusion'] or 'none' for r in rs)
    rows.append([w,n,len(rs)]+[c.get(x,0) for x in conc]+[round(statistics.median(d)),pct(d,.9),round(max(d))])
tsv('ci-weekly.tsv',['week','workflow','runs']+['n_'+x for x in conc]+['median_s','p90_s','max_s'],rows)
print(len(iss),len(runs),len(jobs),len(rrows),len(crows))
