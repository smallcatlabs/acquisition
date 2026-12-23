# every brief ever added since the CI line (68cc621bc 2026-10-29): does its text name a CI run?
import subprocess,re
def g(*a): return subprocess.run(['git',*a],capture_output=True,text=True).stdout
out=g('log','--since=2026-10-29T12:00','--diff-filter=A','--format=@%h %cs','--name-only','--','roadmap/briefs/')
c=None;rows=[]
for l in out.splitlines():
    if l.startswith('@'): c=l[1:].split()
    elif l.endswith('.md') and 'PROMPT' not in l: rows.append((c[1],c[0],l))
n=y=br=0
for d,h,f in sorted(rows):
    t=g('show',f'{h}:{f}')
    ci=bool(re.search(r'gh run|\b(3|4|5)\d{10}\b|Gate \((Linux|Windows)\)|last push|CI[: ]',t)); b='Breakers' in t
    n+=1;y+=ci;br+=b
    print(d,h,f.split('/')[-1],'CI' if ci else '--','Breakers' if b else '')
print(n,y,br)
