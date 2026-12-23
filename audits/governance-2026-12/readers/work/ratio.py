#!/usr/bin/env python3
"""ratio.py: the single measure and its neighbours, a week a row.
R = commits that change shipping code (a non-comment product line) for each commit that changes
only rules, process, records or research. words: bytes written that week, by kind: product code
lines added, prose added (.md anywhere, rust comments aside), commit messages."""
import subprocess,collections,csv,re
from weekly import C,W,weeks
P=collections.defaultdict(collections.Counter)
cur=None
pr=subprocess.Popen(['git','log','--no-merges','--since=2026-08-16T00:00','-p','-U0','-M','-l3000','--no-color','--format=\x01%H'],stdout=subprocess.PIPE)
path=''
for raw in pr.stdout:
    l=raw.decode('utf8','replace').rstrip('\n')
    if l.startswith('\x01'): cur=W.get(l[1:]);continue
    if l.startswith('diff --git '): path=l.split(' b/')[-1];continue
    if l.startswith('+') and not l.startswith('+++') and cur:
        n=len(l.encode())
        if path.endswith('.md') and 'CLI-REFERENCE' not in path and 'MCP-REFERENCE' not in path:
            P[cur]['md']+=n
            if '/reviews/' in path: P[cur]['reviews']+=n
            elif '/briefs/' in path: P[cur]['briefs']+=n
m=subprocess.run(['git','log','--no-merges','--since=2026-08-16T00:00','--format=\x01%H\x02%B'],capture_output=True,text=True).stdout
for r in m.split('\x01')[1:]:
    h,b=r.split('\x02',1)
    if h not in W: continue   # commits made after the churn table was cut at 22e44c8d4
    P[W[h]]['msg']+=len(b.encode());P[W[h]]['nmsg']+=1
S={}
for r in csv.DictReader(open('sizes.tsv'),delimiter='\t'): S[r['week_end']]=r
rows=list(S.values())
print('week      n    R   | md KB (reviews, briefs) msg KB  msg bytes/commit | code lines net  per commit  tests/1k code  comment%')
for i,w in enumerate(weeks):
    c=C[w];n=sum(c.values());den=c['rules']+c['record']+c['research']+c['empty']+c['userdoc']+c['comment-only']
    p=P[w];s='';j=i-1
    if 0<=j<len(rows):
        a=rows[j];b=rows[j-1] if j else None
        net=int(a['product_code'])-(int(b['product_code']) if b else 0)
        s=f"{net:8} {net/n:8.1f} {1000*int(a['tests'])/int(a['product_code']):8.1f} {100*int(a['product_comment'])/(int(a['product_comment'])+int(a['product_code'])):6.0f}  test/product {int(a['test_code'])/int(a['product_code']):.2f}"
    print(w,f"{n:4} {c['product']/den if den else 0:5.2f} | {p['md']/1024:6.0f} ({p['reviews']/1024:4.0f},{p['briefs']/1024:4.0f}) {p['msg']/1024:6.0f} {p['msg']/p['nmsg']:6.0f} |",s)
t=collections.Counter()
for p in P.values(): t.update(p)
print({k:v//1024 for k,v in t.items()})
