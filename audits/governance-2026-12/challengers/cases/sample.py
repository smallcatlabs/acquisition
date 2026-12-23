import re,random,glob
ents={}
for f in ['AGENTS.md']+sorted(glob.glob('decisions/*.md')):
    t=open(f).read()
    live=t.split('\n## Retired')[0]
    for m in re.finditer(r'^- \*\*(C\d+) — .*$',live,re.M):
        ents[m.group(1)]=(f,m.group(0))
held={k:v for k,v in ents.items() if '*Pinned:* nothing yet' not in v[1]}
print(len(ents),len(held))
ks=sorted(held,key=lambda k:int(k[1:]))
random.seed(20261223)
s=random.sample(ks,10)
for k in sorted(s,key=lambda k:int(k[1:])):
    print('\n##',held[k][0],len(held[k][1])); print(held[k][1])
