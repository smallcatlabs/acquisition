import csv,collections,re
R=list(csv.DictReader(open('audits/governance-2026-12/readers/citations/strong.tsv'),delimiter='\t'))
g=collections.defaultdict(list)
for r in R: g[r['id']].append(r)
pr={('review','A'):0,('msg','A'):1,('issue','A'):1,('comment','A'):1,('review','B'):2,('issue','B'):3,('comment','B'):3,('msg','B'):3}
out=open('/tmp/claude-1001/s/144213572588/scratchpad/readers/citations/top.txt','w')
for n in range(1,238):
    k='C%d'%n
    v=sorted(g[k],key=lambda r:pr.get((r['surface'],r['kind']),4))[:5]
    if not v: continue
    out.write('\n%s [%d]\n'%(k,len(g[k])))
    for r in v:
        s=r['sentence']; i=s.find(k); s=s[max(0,i-110):i+130]
        out.write(' %s%s %s %s| %s\n'%(r['surface'][0],r['kind'],r['date'][2:],r['source'][:7],s))
