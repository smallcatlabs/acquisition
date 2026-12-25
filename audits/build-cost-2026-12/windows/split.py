import re,sys,glob,os,collections
pat=re.compile(r'PASS\s+\[\s*([\d.]+)s\]\s+(?:\(\s*\d+/\d+\)\s+)?(\S+)\s+(\S.*)$')
runs={}
for f in sorted(glob.glob(sys.argv[1]+'/*.log')):
    cur=None;n=0
    for line in open(f,errors='replace'):
        line=line[29:].rstrip()
        m=re.match(r'@@RUN (\S+)$',line)
        if m: n+=1;cur=f"{os.path.basename(f)[-9:-4]}#{n}:{m[1]}";runs[cur]={};continue
        if line.startswith('@@END'): cur=None
        m=pat.match(line.strip()) if cur else None
        if m: runs[cur][(m[2],m[3])]=float(m[1])
