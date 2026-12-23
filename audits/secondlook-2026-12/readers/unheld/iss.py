"""grep issue text (open copy + closed-full). usage: iss.py regex"""
import json,re,sys
D=sys.path[0]
R=json.load(open(D+'/../data/open-issues.json'))+json.load(open(D+'/closed-full.json'))
def texts(i):
    yield 'body',i.get('createdAt','')[:10],i['body'] or ''
    for c in i.get('comments',[]): yield 'comment',c.get('createdAt','')[:10],c['body'] or ''
if __name__=='__main__':
    n=0
    for i in R:
        for k,d,t in texts(i):
            for s in re.split(r'(?<=[.;:!?])\s+|\n',t):
                if re.search(sys.argv[1],s,re.I) and (len(sys.argv)<3 or re.search(sys.argv[2],s,re.I)):
                    n+=1;print(f"#{i['number']} {k} {d} | {s[:380]}")
    print(n)
