"""Not doing lines that left or changed, commit by commit, to local main. usage from the worktree: python3 -I notdoing_gone.py SINCE"""
import subprocess,re,sys,difflib
g=lambda *a:subprocess.run(['git',*a],capture_output=True,text=True).stdout
def nd(c):
    N=[]
    for p in g('ls-tree','--name-only',c,'decisions/').split():
        if not p.endswith('.md'): continue
        t=g('show',f'{c}:{p}'); m=re.search(r'(?ms)^## Not doing\n(.*?)(?=^## |\Z)',t)
        if m: N+=[(p[10:-3],' '.join(e.split())) for e in re.split(r'\n(?=- )',m[1]) if e.strip().startswith('- ')]
    return N
for h in reversed(g('log','--no-merges',f'--since={sys.argv[1]}','--format=%h','origin/main','--','decisions/').split()):
    a,b=nd(h+'^'),nd(h); gone=[x for x in a if x not in b]; new=[x for x in b if x not in a]
    for x in gone:
        m=max(new,key=lambda y:difflib.SequenceMatcher(None,x[1],y[1],autojunk=False).ratio(),default=None)
        r=difflib.SequenceMatcher(None,x[1],m[1],autojunk=False).ratio() if m else 0
        if r<.55: print(h,g('show','-s','--format=%cs %s',h).strip()[:130],'\n   LEFT',x[0],x[1][:330])
