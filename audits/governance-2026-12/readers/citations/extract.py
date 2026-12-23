#!/usr/bin/env python3
"""Pass 1. Reads msgs.txt and patches.txt (see run.sh) and the issues, writes cites.pkl:
one record per (source text unit, ruling id).
unit = commit-message paragraph/bullet, added line block in a patch, issue body/comment paragraph."""
import re,json,pickle,collections,sys
S='/tmp/claude-1001/s/144213572588/scratchpad/readers/citations/'
ISS='/tmp/claude-1001/s/144213572588/scratchpad/issues/issues.json'
ID=re.compile(r'\bC(\d{1,3})\b|\bc(\d{1,3})_')
RNG=re.compile(r'\bC(\d{1,3})\s*(?:–|-|to|through)\s*C?(\d{1,3})\b')
def ids(t):
    s=set()
    for m in ID.finditer(t):
        n=int(m.group(1) or m.group(2))
        if 1<=n<=237: s.add('C%d'%n)
    return s
def units(t):
    """split prose into bullets / numbered items / paragraphs"""
    out=[];cur=[]
    for l in t.split('\n'):
        if not l.strip():
            if cur: out.append('\n'.join(cur)); cur=[]
        elif re.match(r'\s*([-*]|\d+[.)]|#+|\(\d+\)|\*\*\d+)\s',l) and cur:
            out.append('\n'.join(cur)); cur=[l]
        else: cur.append(l)
    if cur: out.append('\n'.join(cur))
    return out
def surface(p):
    q=re.sub(r'^spikes/rust-playground/','',p)
    b=q.split('/')[-1]
    if q.startswith('roadmap/reviews/') or re.match(r'(reviews?|roadmap/reviews?)/',q):
        return 'prompt' if 'prompt' in b.lower() else 'review'
    if 'roadmap/briefs' in q or q.startswith('briefs/'): return 'brief'
    if q.startswith('decisions/') or b in('AGENTS.md','CONTEXT.md'): return 'registry'
    if q.startswith('roadmap/') or b in('HISTORY.md','ROADMAP.md'): return 'road'
    if q.startswith('audits/'): return 'audit'
    if q.endswith('.rs'):
        return 'test' if ('/tests/' in q or b.startswith('test')) else 'src'
    if q.startswith('.claude/skills'): return 'skill'
    if q.startswith('tools/') or q.startswith('.githooks') or q.startswith('.github') or q.startswith('.cargo') or q.endswith('.toml'): return 'tool'
    if b=='REVIEW-CHECKLIST.md': return 'checklist'
    return 'doc'
def main():
    commits={}
    t=open(S+'msgs.txt',errors='replace').read()
    for x in re.findall(r'\x01(.*?)\x03',t,re.S):
        h,ad,cd,an,p,b=x.split('\x02'); commits[h]=dict(ad=ad,cd=cd,parents=p.split(),body=b)
    rec=[]  # (surface, date, commit/issue, path, id, text)
    for h,c in commits.items():
        us=units(c['body']); 
        for i,u in enumerate(us):
            for r in ids(u): rec.append(('msg-subject' if i==0 else 'msg',c['ad'][:10],h[:9],'',r,u))
    h=None;path=None;blk=[]
    touched=collections.defaultdict(set)
    def flush():
        nonlocal blk
        if blk and path:
            sf=surface(path); txt='\n'.join(blk)
            if ID.search(txt):
                if sf in('review','brief','prompt','audit','doc','registry','road','skill','checklist'): us=units(txt)
                else: us=blk
                for u in us:
                    for r in ids(u): rec.append((sf,commits[h]['ad'][:10],h[:9],path,r,u))
        blk=[]
    n=0
    for l in open(S+'patches.txt',errors='replace'):
        if l[0]=='\x01': flush(); h=l[1:].strip(); path=None
        elif l.startswith('diff --git'): flush(); path=None
        elif l.startswith('+++ '): 
            flush(); path=l[6:].strip() if l.startswith('+++ b/') else None
        elif l.startswith('--- ') : pass
        elif l.startswith('@@'): flush()
        elif l[0]=='+': blk.append(l[1:].rstrip('\n'))
    flush()
    for i in json.load(open(ISS)):
        lab=','.join(x['name'] for x in i['labels'])
        for src,dt,tx in [('issue',i['createdAt'],i['title']+'\n\n'+(i['body'] or ''))]+[('comment',c['createdAt'],c['body']) for c in i['comments']]:
            for u in units(tx):
                for r in ids(u): rec.append((src,dt[:10],'#%d'%i['number'],lab,r,u))
    pickle.dump((commits,rec),open(S+'cites.pkl','wb'))
    print(len(commits),len(rec),collections.Counter(r[0] for r in rec))
main()
