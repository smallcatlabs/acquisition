#!/usr/bin/env python3
"""sizes.py <out.tsv>: tree sizes at the end of each ISO week (last commit on HEAD's
history before Monday 00:00 local), using churn.py's classes on whole blobs."""
import subprocess,sys,re,collections,datetime
import churn
from churn import blob,testmask,klass,SPIKE,norm
def git(*a): return subprocess.run(['git',*a],capture_output=True,text=True).stdout
top=git('rev-parse','--show-toplevel').strip()
import os; os.chdir(top)
TEST=re.compile(r'^\s*#\[(tokio::)?test\b',re.M)
rows=[];d=datetime.date(2026,8,24)
ends=[]
while d<=datetime.date(2026,12,28): ends.append(d); d+=datetime.timedelta(7)
info={}
def stat(sha,path):
    if (sha,path) in info: return info[sha,path]
    t=blob(sha);L=t.split('\n');r=collections.Counter()
    q=path;k=klass(q,True)
    n=len(L)-(L[-1]=='')
    if q.endswith('.rs'):
        m=testmask(sha) if k=='rs?' else None
        for i,l in enumerate(L[:n],1):
            kk=k if m is None else('test' if i in m else 'product')
            s=l.strip();r[kk]+=1
            if s and not s.startswith('//'): r[kk+'_code']+=1
            elif s: r[kk+'_comment']+=1
        r['tests']=len(TEST.findall(t))
    else:
        r[k]+=n
        if k in('rules','record','userdoc','research'): r[k+'_bytes']=len(t.encode())
        if k=='tools': r['tools_'+q.split('/')[0]]+=n; r['tools_lines']+=0
    info[sha,path]=r;return r
out=open(os.path.join(top,'audits/governance-2026-12/readers/work',sys.argv[1]),'w');keys=[]
for e in ends:
    c=git('rev-list','-1',f'--before={e}T00:00','HEAD').strip()
    T=collections.Counter()
    root=subprocess.run(['git','merge-base','--is-ancestor','e7b813b89',c]).returncode==0
    # before the swap the spike lived on side branches too: take the last commit that touched it
    if not root: c=git('rev-list','-1',f'--before={e}T00:00','HEAD','--',SPIKE).strip()
    for l in git('ls-tree','-r',c).splitlines():
        meta,p=l.split('\t');sha=meta.split()[2]
        if meta.split()[1]!='blob': continue
        if not root:
            if not p.startswith(SPIKE): continue
            p=norm(p)
        if p.endswith(('.png','.zst','.gz')) : continue
        T.update(stat(sha,p)); T['files_'+klass(p,True).replace('rs?','product')]+=1
    rows.append((str(e-datetime.timedelta(1)),c[:9],T))
ks=['product','product_code','product_comment','mock','test','test_code','tests','data','manifest','tools','tools_tools','tools_.github','tools_.githooks','rules','rules_bytes','record','record_bytes','files_record','research','research_bytes','userdoc','userdoc_bytes']
out.write('week_end\tcommit\t'+'\t'.join(ks)+'\n')
for a,b,T in rows: out.write('\t'.join([a,b]+[str(T[k]) for k in ks])+'\n')
