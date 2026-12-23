#!/usr/bin/env python3
"""Citations of the five invariants, the principles, and the checklist rows and skills, by surface and month.
Principles are counted only as 'principle P<n>', '(P4', 'P1, P6' pairs of P4-P6, or in a sentence with no
review severity, because P1-P3 are the reviewers' severities."""
import re,pickle,json,collections,subprocess,os
S='/tmp/claude-1001/s/144213572588/scratchpad/readers/citations/'
C,o=pickle.load(open(S+'class.pkl','rb'))
U=[('msg',x['ad'][:10],h[:9],x['body']) for h,x in C.items() if x['ad']>='2026-09-02']
for i in json.load(open('/tmp/claude-1001/s/144213572588/scratchpad/issues/issues.json')):
    U.append(('issue',i['createdAt'][:10],'#%d'%i['number'],i['title']+'\n'+(i['body'] or '')+'\n'.join(c['body'] for c in i['comments'])))
for f in subprocess.run("git log --since=2026-09-02 --diff-filter=A --format= --name-only -- roadmap/reviews | sort -u | grep -v prompt",shell=True,capture_output=True,text=True).stdout.split():
    c=subprocess.run(['git','log','--diff-filter=A','--format=%h %ad','--date=short','-1','--',f],capture_output=True,text=True).stdout.split()
    if c: U.append(('review',c[1],f.split('/')[-1],subprocess.run(['git','show',f'{c[0]}:{f}'],capture_output=True,text=True,errors='replace').stdout))
pickle.dump(U,open(S+'units.pkl','wb'))
def cnt(rx,flags=re.I):
    r=collections.Counter(); m=collections.Counter()
    for s,d,k,t in U:
        if re.search(rx,t,flags): r[s]+=1; m[d[:7]]+=(s=='msg')
    return dict(r),dict(m)
for n in range(1,6): print('invariant',n,cnt(r'\binvariants? (?:\d(?:,| and| to) ?)*%d\b(?!\d)'%n))
for n in range(4,7): print('P%d'%n,cnt(r'\bP%d\b(?!\d|[- ]?\w*\.md)'%n,0))
print('principle P1-3',cnt(r'principles? \(?P[123]\b'))
print('checklist: commits/issues/reviews naming the file',cnt(r'REVIEW-CHECKLIST'))
for s in ['cold-review','live-run','mock-session','research-track','seat','session-close','site-sitting']: print('skill',s,cnt(r'(?:skill[^.\n]{0,40}\b%s\b|\b%s(?:\'s)? skill|skills/%s|`%s`)'%(s,s,s,s)))
