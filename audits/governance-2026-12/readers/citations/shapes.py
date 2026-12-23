#!/usr/bin/env python3
"""Which review shapes (REVIEW-PROMPT 1-11) and which checklist rows a saved review names. shapes.tsv."""
import re,pickle,collections,os
S='/tmp/claude-1001/s/144213572588/scratchpad/readers/citations/'; D=os.path.dirname(os.path.abspath(__file__))
U=pickle.load(open(S+'units.pkl','rb'))
R=[u for u in U if u[0]=='review']; print('reviews (all saved, prompts out)',len(R))
sh=collections.Counter(); m=collections.Counter()
for s,d,k,t in R:
    f=set()
    for x in re.finditer(r'\bshapes? ((?:\d+(?:, | and |/|–|-)?)+)',t): f|={int(n) for n in re.findall(r'\d+',x.group(1)) if int(n)<=11}
    for n in f: sh[n]+=1
    if f: m[d[:7]]+=1
print('reviews naming a shape by number',sum(m.values()),dict(m)); print(sorted(sh.items()))
rows=[]
for l in open('REVIEW-CHECKLIST.md'):
    x=re.match(r'\| \*\*(.+?)\.?\*\*',l)
    if x: rows.append(x.group(1))
out=open(D+'/shapes.tsv','w'); out.write('row\treviews\tcommits\tissues\n'); z=0
for r in rows:
    key=r.lower().rstrip('.'); w=' '.join(key.split()[:6])
    c=collections.Counter(s for s,d,k,t in U if w in re.sub(r'\s+',' ',t.lower()))
    out.write(f"{r}\t{c['review']}\t{c['msg']}\t{c['issue']}\n"); z+=c['review']==0
    if c['review'] or c['msg']>1: print(c['review'],c['msg'],c['issue'],r)
print(len(rows),'rows; never named in a review',z)
