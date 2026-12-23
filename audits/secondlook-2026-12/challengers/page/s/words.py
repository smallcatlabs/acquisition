"""owner's answers recorded on issues on one day: what became of each. usage: python3 -I words.py [day-prefixes...]"""
import json,sys,re,os
D=os.path.dirname(os.path.abspath(__file__))+'/../d/'
I={i['number']:i for i in json.load(open(D+'issues.json'))}
C=[json.loads(l) for l in open(D+'comments.jsonl')]
seen={}
for c in C:
    if c['at'][:13] in ('2026-12-13T04',) or c['at'][:10]=='2026-12-12' :
        m=re.search(r"owner's word[^:]*:?\s*(.{0,170})",c['body'],re.S)
        if m: seen.setdefault(c['n'],[]).append((c['at'],' '.join(m[1].split())))
for n,v in sorted(seen.items()):
    i=I[n]; print(n,'CLOSED '+i['closedAt'][:10]+' '+(i['stateReason'] or '') if i['closedAt'] else 'OPEN',[l['name'] for l in i['labels'] if 'trigger' in l['name']],i['title'][:70]); [print('     ',a[:16],t) for a,t in v]
print(len(seen),'issues; closed since',sum(bool(I[n]['closedAt']) for n in seen))
