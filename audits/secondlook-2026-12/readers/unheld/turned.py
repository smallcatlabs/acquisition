"""Sentences naming a ruling near a deciding word, by source. usage: turned.py C79 [max]"""
import json,re,sys,iss
u=sys.argv[1];mx=int(sys.argv[2]) if len(sys.argv)>2 else 14
D=r'contradict|against|violat|break|breaks|broke|refus|because|since|so |not built|dropped|declin|reject|forbid|forbad|stop|ruled out|wait|asked|as C|per C|under C|says|requires|allows|exceed|past|over|instead|must|never'
rx=re.compile(rf'\b{u}\b');out=[]
def add(src,t):
    for s in re.split(r'(?<=[.;!?])\s+|\n\n|\n- ',t):
        s=re.sub(r'\s+',' ',s)
        if rx.search(s) and re.search(D,s) and len(re.findall(r'\bC\d+\b',s))<5: out.append((src,s[:360]))
for c in open('log.txt').read().split('\x01'):
    c=c.strip()
    if c: add('commit '+c[:20],c[20:])
for i in iss.R:
    for k,d,t in iss.texts(i): add(f"#{i['number']} {k} {d}",t)
for p in json.load(open('papers.json')): add(('review ' if '/reviews/' in p['path'] else 'brief ')+p['path'].split('/')[-1]+' '+p['first'],p['text'])
print('=====',u,len(out))
seen=set()
for a,b in out:
    if b in seen: continue
    seen.add(b)
    if len(seen)>mx: break
    print(a,'|',b)
