#!/usr/bin/env python3
"""Pass 3. The narrow class: a sentence whose grammar ties a conflict, a command or a refusal to the id.
Writes strong.tsv (every sentence, deduplicated) for reading by eye."""
import pickle,re,collections,csv,os
S='/tmp/claude-1001/s/144213572588/scratchpad/readers/citations/'; D=os.path.dirname(os.path.abspath(__file__))
c,o=pickle.load(open(S+'class.pkl','rb'))
def strong(s,r):
    n=r[1:]; I=r'C%s\b(?: \([^)]*\))?'%n
    A=r"(?:contradict\w*|contrary to|violat\w*|breaks?|broke|against|breach\w*|conflicts? with|bends|bent|departs from|short of|at odds with|forbidden by|refused by|required by|disagrees? with|reconcile\w* with|bypass\w*|weakens|exceeds?|over|past|under|forbidden|refuses?|obeys?|not what)"
    B=r"(?:forbids?|requires?|refuses?|prohibits?|rules? out|does not allow|bars|stops? |is broken|was broken|is violated|asks for|asks|demands|allows|permits|says|governs|decides|settles|holds? .{0,20}back|leaves no|narrows)"
    if re.search(A+r"[^.;]{0,45}?"+I,s,re.I): return 'A'
    if re.search(I+r"(?:'s|’s)?[^.;]{0,30}?\b"+B,s): return 'B'
    if re.search(r"(?:no (?:second|third|fourth|new|further|cold)|takes? no|not reviewed|unreviewed|stops here|stopped|spent|the third)[^.;]{0,70}"+I,s,re.I): return 'P'
    return ''
if __name__=='__main__':
    seen=set(); rows=[]
    for sf,d,src,path,r,k,s,u in o:
        if sf not in('msg','msg-subject','review','issue','comment'): continue
        for q in re.split(r'(?<=[.;:!?])\s+(?=[A-Z(`"“*-])',re.sub(r'\s+',' ',u)):
            if not re.search(r'\b'+r+r'\b',q): continue
            t=strong(q,r)
            if not t or len(set(re.findall(r'\bC\d{1,3}\b',q)))>=6: continue
            if re.search(r'\bPinned\b|headline|glosses',q): continue
            key=(r,re.sub(r'\W','',q)[:80])
            if key in seen: continue
            seen.add(key); i=q.find(r); rows.append((r,t,sf.split('-')[0],d,src,path.split('/')[-1],q[max(0,i-170):i+190]))
    rows.sort(key=lambda x:(int(x[0][1:]),x[3]))
    with open(D+'/strong.tsv','w') as f:
        w=csv.writer(f,delimiter='\t'); w.writerow('id kind surface date source file sentence'.split()); w.writerows(rows)
    print(len(rows),collections.Counter((x[2],x[1]) for x in rows)); 
    p=collections.Counter(x[0] for x in rows); print(len(p),p.most_common(40)); print(sorted(set('C%d'%i for i in range(1,238))-set(p),key=lambda x:int(x[1:])))
