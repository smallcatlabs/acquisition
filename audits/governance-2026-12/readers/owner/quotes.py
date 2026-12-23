"""Every sentence of a commit message that quotes or reports the owner.
usage: python3 -I quotes.py LOGFILE [regex]   (LOGFILE: git log --reverse --date=iso-local --format='%H%x1f%ad%x1f%s%x1f%b%x1e')"""
import sys,re
rx=re.compile(sys.argv[2] if len(sys.argv)>2 else r"\b(owner|Tom)\b[^\n]{0,200}\"|\"[^\"]{3,}\"[^\"]{0,40}\bowner")
n=q=0
for rec in open(sys.argv[1]).read().split('\x1e'):
    f=rec.strip('\n').split('\x1f')
    if len(f)<4: continue
    n+=1
    body=re.sub(r'\n(?!\n|- |\* )',' ',f[3])
    hits=[p.strip() for p in body.split('\n') if rx.search(p)]
    if hits:
        q+=1
        print(f"@@ {f[0][:9]} {f[1][:16]} {f[2]}")
        for h in hits:
            m=rx.search(h); a=max(0,m.start()-160); print('   ',h[a:m.end()+260])
print(n,'commits',q,'with hits',file=sys.stderr)
