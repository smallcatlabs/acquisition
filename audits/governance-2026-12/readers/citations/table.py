#!/usr/bin/env python3
"""rulings.tsv: one row per ruling. births from the first registry line, citations counted once per
(source, ruling): a commit, a review file, an issue (body or comments), a brief file.
'last' = last source of any class but list/name; weeks silent are measured to 2026-12-22."""
import pickle,re,collections,csv,os,datetime as dt
S='/tmp/claude-1001/s/144213572588/scratchpad/readers/citations/'; D=os.path.dirname(os.path.abspath(__file__))
c,o=pickle.load(open(S+'class.pkl','rb'))
tree={r['id']:r for r in csv.DictReader(open(D+'/tree.tsv'),delimiter='\t')}
coding={}
if os.path.exists(D+'/coding.tsv'): coding={r['id']:r for r in csv.DictReader(open(D+'/coding.tsv'),delimiter='\t')}
birth={};amend=collections.defaultdict(set)
h=None;path=''
for l in open(S+'patches.txt',errors='replace'):
    if l[0]=='\x01': h=l[1:].strip()
    elif l.startswith('+++ b/'): path=l[6:].strip()
    elif l.startswith('+- **C') and (re.search(r'(^|/)decisions/|AGENTS\.md|CONTEXT\.md',path)):
        m=re.match(r'\+- \*\*C(\d+)\b',l)
        if m:
            k='C'+m.group(1); d=c[h]['ad'][:10]
            if d>='2026-09-02':
                birth[k]=min(birth.get(k,d),d); amend[k].add(h)
L=[l.split(None,3) for l in open(S+'list.txt') if re.match(r'C\d',l)]
area={x[0]:x[1] for x in L}; ret={x[0]:x[2]=='retired:' for x in L}
MON=['2026-09','2026-10','2026-11','2026-12']
rows=[]
for n in range(1,238):
    k='C%d'%n; r=dict(id=k,area=area[k],retired=int(ret[k]),born=birth.get(k,''),entry_edits=len(amend[k]))
    X=[x for x in o if x[4]==k]
    for m in MON: r['commits_'+m[5:]]=len({x[2] for x in X if x[0].startswith('msg') and x[1][:7]==m})
    r['commits']=len({x[2] for x in X if x[0].startswith('msg')})
    r['reviews']=len({x[3] for x in X if x[0]=='review'})
    r['issues']=len({x[2] for x in X if x[0] in('issue','comment')})
    r['briefs']=len({x[3] for x in X if x[0]=='brief'})
    r['review_conflict']=len({x[3] for x in X if x[0]=='review' and x[5]=='decide'})
    t=tree[k]
    for a in('test_named','test_fn','src_comment','tool_line','skill','registry_xref'): r[a]=t[a]
    use=[x[1] for x in X if (x[0].startswith('msg') or x[0] in('review','issue','comment','brief')) and x[5] not in('list','name','keep')]
    code=[x[1] for x in X if x[0] in('src','test','tool')]
    r['last_prose_use']=max(use) if use else ''
    r['last_code_add']=max(code) if code else ''
    f=lambda d:'' if not d else round((dt.date(2026,12,22)-dt.date.fromisoformat(d)).days/7,1)
    r['weeks_prose']=f(r['last_prose_use']); r['weeks_code']=f(r['last_code_add'])
    q=coding.get(k,{}); r['decided']=q.get('code',''); r['evidence']=q.get('evidence','')
    rows.append(r)
with open(D+'/rulings.tsv','w') as f:
    w=csv.DictWriter(f,rows[0].keys(),delimiter='\t'); w.writeheader(); w.writerows(rows)
live=[r for r in rows if not r['retired']]
print('live',len(live))
def ge(r,k,w): return r[k]=='' or r[k]>=w
for w in(4,8): 
    a=[r['id'] for r in live if ge(r,'weeks_prose',w)]; b=[r['id'] for r in live if ge(r,'weeks_prose',w) and ge(r,'weeks_code',w)]
    print(w,'weeks no prose use',len(a),a,'\n   and no code added',len(b),b)
    y=[i for i in b if (dt.date(2026,12,22)-dt.date.fromisoformat(birth[i])).days/7<w]; print('   (too young)',y)
print('no birth',[r['id'] for r in rows if not r['born']])
for k in('commits','reviews','issues','briefs','review_conflict','entry_edits'):
    s=sorted(rows,key=lambda r:-r[k]); tot=sum(r[k] for r in rows); print(k,tot,[(r['id'],r[k]) for r in s[:14]],'top10 share %.2f'%(sum(r[k] for r in s[:10])/tot),'zero',sum(r[k]==0 for r in rows))
print('live w/o any test_fn',sum(int(r['test_fn'])==0 for r in live),[r['id'] for r in live if int(r['test_fn'])==0])
