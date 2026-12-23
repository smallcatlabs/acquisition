#!/usr/bin/env python3
"""Pass 2. Classifies each prose citation (commit message, saved review, issue, comment, brief) by the
SENTENCE that holds the id. Classes, first match wins:
 name     the id stands only as a test-name prefix (c53_...)
 list     six or more ids in the sentence (a census, a reading list)
 decide   the sentence puts the ruling in a verb of conflict, command or permission within 90 characters
          of the id (contradicts/violates/breaks/against/forbids/requires/refuses/C16 says/under C176 no fourth ...)
 keep     registry upkeep: Pinned, entry, headline, amended, retired, gloss
 label    everything else: "(C46)", "(C46, shared semantics)"
Reviews: prompts and design documents saved in the folder are excluded (is_review)."""
import pickle,re,collections,os
S='/tmp/claude-1001/s/144213572588/scratchpad/readers/citations/'
CONF=r"contradict|contrary|violat|breaks?\b|broke\b|broken|against\b|forbid|prohibit|requir|refus|conflict|inconsisten|disagree|exceed|over the cap|at odds|bends|weaken|overclaim|does not hold|not hold|untrue|false|reconcil|departs|bypass|breach|short of|misses|fails?\b"
CMD=r"says|said|asks|allows?|permits?|rules? out|leaves no|demands|calls for|governs|decides|settles|stops?|stopped|no (?:second|third|fourth|new|further) |takes? no|gets? no|not reviewed|owes?|reached|last (?:one|review)|cap of|the count|must|may not|cannot|never|as C\d+ |under C\d+|by C\d+|per C\d+|owner's word|in his classes"
KEEP=r"pinned|headline|\bentry\b|entries|registry|amend|retired?\b|gloss|clause|bytes|restat|harvest|unbuilt|\bpins?\b|baseline|reworded"
def sents(u):
    u=re.sub(r'\s+',' ',u)
    return re.split(r'(?<=[.;:!?])\s+(?=[A-Z(`"“*-])',u)
def is_review(path):
    b=path.split('/')[-1]
    return bool(re.search(r'-[0-9a-f]{7,9}\.md$',b)) and 'prompt' not in b and not re.search(r'trial|map|design-4-|retrospective|night-run',b)
rank={'decide':4,'keep':3,'label':2,'list':1,'name':0}
def cls(u,r):
    n=r[1:]; best=('name','')
    for s in sents(u):
        if not re.search(r'\bC%s\b'%n,s): continue
        ids=set(re.findall(r'\bC\d{1,3}\b',s))
        if len(ids)>=6: k='list'
        else:
            k='label'
            conf=cmd=keep=False
            for m in re.finditer(r'\bC%s\b'%n,s):
                w=s[max(0,m.start()-90):m.end()+90]
                conf|=bool(re.search(CONF,w,re.I)); cmd|=bool(re.search(r"C%s(?: \([^)]*\))?(?:'s)?[^.]{0,40}?(?:%s)|(?:%s)[^.]{0,50}?C%s\b"%(n,CMD,CMD,n),w,re.I)); keep|=bool(re.search(KEEP,s,re.I))
            if keep and not re.search(r'contradict|violat|contrary',s,re.I): k='keep'
            elif conf or cmd: k='decide'
        if rank[k]>rank[best[0]] or best[0]=='name' and k!='name': best=(k,s)
    return best
def load():
    commits,rec=pickle.load(open(S+'cites.pkl','rb'))
    out=[]
    for sf,d,src,path,r,u in rec:
        if d<'2026-09-02' or 'rate-limit-core' in path: continue
        if sf=='review' and not is_review(path): sf='design-in-reviews'
        k,s=cls(u,r) if sf in('msg','msg-subject','review','issue','comment','brief') else ('','')
        out.append((sf,d,src,path,r,k,s,u))
    return commits,out
if __name__=='__main__':
    c,o=load(); pickle.dump((c,o),open(S+'class.pkl','wb'))
    t=collections.Counter((x[0],x[5]) for x in o if x[5])
    for k,v in sorted(t.items()): print(k,v)
    print(len({x[3] for x in o if x[0]=='review'}))
