# commits since C154 (2026-10-29) that remove more #[test] functions than they add: do they carry a "retired" line?
import subprocess,re
raw=subprocess.run(['git','log','--since=2026-10-29','--no-merges','-G',r'#\[(tokio::)?test','-U0','--format=%x01%h %cs %s','--','crates'],capture_output=True,text=True,errors='replace').stdout
n=k=0;miss=[]
for b in raw.split('\x01')[1:]:
    head=b.split('\n',1)[0]
    a=len(re.findall(r'^\+\s*#\[(?:tokio::)?test',b,re.M)); d=len(re.findall(r'^-\s*#\[(?:tokio::)?test',b,re.M))
    if d>a:
        m=subprocess.run(['git','log','-1','--format=%B',head[:9].strip()],capture_output=True,text=True).stdout
        n+=1; ok=bool(re.search(r'\bretire[ds]?\b',m,re.I)); k+=ok
        if not ok: miss.append((d-a,head[:100]))
print(k,'of',n); 
for m in sorted(miss,reverse=True)[:12]: print(m)
