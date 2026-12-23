#!/usr/bin/env python3
"""Every real send journal on disk (path under /ggg/ or a run bundle not under mock):
sends, statuses, 429s, sends with an error, and the same method+path answered 2xx twice within 1 h
by two pids or one. Prints counts only, never a path of the owner's."""
import json,os,re,sys,hashlib,collections,datetime
import subprocess
root=os.environ.get('ACQ_MAIN') or os.path.dirname(subprocess.run(['git','rev-parse','--path-format=absolute','--git-common-dir'],capture_output=True,text=True).stdout.strip())
seen=set(); rows=[]
for base in ('runs','target/dev-logs'):
    for d,_,fs in os.walk(os.path.join(root,base)):
        for f in fs:
            if not(f.startswith('sends') and f.endswith('.jsonl')): continue
            p=os.path.join(d,f)
            rel=os.path.relpath(p,root)
            if '/mock/' in '/'+rel or 'w-' in rel or 'player-study' in rel or 'sitting-582' in rel: continue
            b=open(p,'rb').read()
            h=hashlib.sha256(b).hexdigest()
            if h in seen: continue
            seen.add(h); rows.append((rel,b))
tot=collections.Counter(); allsends={}
for rel,b in sorted(rows):
    st=collections.Counter(); errs=0; opens=0
    for l in b.decode(errors='replace').splitlines():
        try:j=json.loads(l)
        except Exception: st['unreadable']+=1; continue
        if j.get('event'): opens+=j['event']=='open'; 
        if 'method' not in j: continue
        key=(j.get('ts'),j.get('pid'),j.get('method'),j.get('path'))
        st[j.get('status')]+=1; errs+=bool(j.get('error'))
        allsends[key]=j
    print(rel.replace('imported-mac-2026-12-08','imported-mac'),'opens',opens,'errors',errs,dict(st))
print('distinct sends',len(allsends))
print('by status',collections.Counter(j.get('status') for j in allsends.values()))
print('span',min(k[0] for k in allsends if k[0]),max(k[0] for k in allsends if k[0]))
def t(s): return datetime.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
last={}; dup=collections.Counter(); ex=[]
for k in sorted((k for k in allsends if k[0]),key=lambda k:t(k[0])):
    j=allsends[k]
    if j['method']!='GET' or j.get('status')!=200: continue
    key=j['path']; n=t(k[0])
    if key in last and n-last[key][0]<900:
        dup[(j.get('route'),'same pid' if last[key][1]==j['pid'] else 'other pid',k[0][:10])]+=1
    last[key]=(n,j['pid'])
print('same GET answered 200 twice within 900 s:'); 
for a,b in sorted(dup.items(),key=lambda x:x[0][2]): print('  ',a,b)
