"""Bytes, files, commits of each study's folder: at HEAD, plus what its history ever added
(blobs at their last version, deleted ones included). Studies on branches are read there."""
import subprocess,re
g=lambda *a:subprocess.run(['git',*a],capture_output=True,text=True).stdout
S=[('rehome-2026-10','HEAD'),('release-2026-10','HEAD'),('readiness-2026-10','HEAD'),('governance-2026-11','HEAD'),('semantic-model-2026-11','HEAD'),('assessment-6-5','HEAD'),('whole-review-2026-11','HEAD'),('meta-2026-11','HEAD'),('reading-2026-11','HEAD'),('retire-2026-11','HEAD'),('hindsight-2026-12','HEAD'),('simpler-daemon-2026-12','HEAD'),('store-door-2026-12','HEAD'),('governance-2026-12','60737547e'),('prose-2026-12','ablation-track'),('test-cost-2026-12','test-cost'),('lanes-2026-12','HEAD')]
print('study\tmd_bytes\tall_bytes\tfiles\tdeleted_files\tdeleted_bytes\tcommits')
for s,r in S:
    p='audits/'+s;L=[l.split() for l in g('ls-tree','-r','-l',r,p).splitlines()]
    md=sum(int(l[3]) for l in L if l[4].endswith('.md'));al=sum(int(l[3]) for l in L)
    dele=0;n=0
    for l in g('log','--no-renames','--diff-filter=D','--raw','--no-abbrev','--format=',r,'--',p).splitlines():
        f=l.split()
        if len(f)>4: n+=1;dele+=int(g('cat-file','-s',f[2]) or 0)
    print(s,md,al,len(L),n,dele,len(g('log','--oneline',r,'--',p).splitlines()),sep='\t')
