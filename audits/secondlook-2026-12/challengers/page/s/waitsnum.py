"""every 'Waits on' of an open issue and the issue numbers in it, with their state; and comments of the sweeps that say a wait had ended"""
import json,re,os
D=os.path.dirname(os.path.abspath(__file__))+'/../d/'
I={i['number']:i for i in json.load(open(D+'issues.json'))};C=[json.loads(l) for l in open(D+'comments.jsonl')]
print('== open issues: numbers inside the wait paragraph, closed ones')
for n,i in sorted(I.items()):
    if i['closedAt']: continue
    for m in re.finditer(r'\*\*(Waits on|Waits|Trigger)[^*]*\*\*(.*?)(?=\n\n|\Z)',i['body'],re.S):
        cl=[(int(x),I[int(x)]['closedAt'][:10]) for x in re.findall(r'#(\d+)',m[2]) if int(x) in I and I[int(x)]['closedAt']]
        if cl: print(n,[l['name'] for l in i['labels'] if 'trigger' in l['name']],cl,'|',' '.join(m[2].split())[:330])
print('\n== sweep comments saying a named wait had already ended')
for c in C:
    if c['at'][:10] in('2026-12-12','2026-12-13','2026-12-15','2026-12-16'):
        for s in re.split(r'\n|(?<=\.)\s',c['body']):
            if re.search(r'(wait|trigger|blocked).{0,160}(closed|is met|was met|has fired|fired|happened|is done|landed|is built|no longer)|(closed|landed|happened|fired).{0,120}(wait|trigger)',s,re.I): print(c['n'],c['at'][:16],s.strip()[:300])
