"""Every saved cold review (each path's text as first added), by month: findings by severity, and what a finding is about by keyword.
Run at the repository root. Severity marks (P1/P2/P3) exist only from the prompt that asked for them; earlier reviews are counted as files only.
A finding is filed by the first path it cites; who meets it is by keyword; read shares, not digits."""
import subprocess,re,collections,sys
def git(*a): return subprocess.run(['git',*a],capture_output=True,text=True).stdout
S='--since=2026-10-11'
cur=None;seen={}
for l in git('log',S,'--reverse','--diff-filter=A','--name-only','--format=@%H %ad','--date=short','--','roadmap/reviews').splitlines():
    if l.startswith('@'): cur=l[1:].split()
    elif l.endswith('.md') and l not in seen: seen[l]=cur
def about_of(x):
    """by the first path the finding cites"""
    m=re.search(r'([\w./-]+\.(?:rs|js|css|py|sh|md|toml|yml|yaml|txt|json|html|sql))',x)
    if not m: return 'no path'
    f=m[1]
    if '/tests' in f or 'tests/' in f or 'tests.rs' in f or 'unit/' in f or '/spec' in f: return 'test'
    if f.endswith('.md'): return 'document'
    if f.startswith(('tools/','.github','.githooks','.claude','.cargo')) or f.endswith(('.sh','.yml')) : return 'tool/ci'
    return 'source'
who=[('ordinary use',r'(?i)ordinary|every (user|successful|refresh|account)|common|any user|normal(ly)? use|routine'),
 ('rare/real',r'(?i)rare|uncommon|unusual|narrow|transient|real (user|account|person)'),
 ('maintainer/test only',r'(?i)maintainer|test[- ]only|only a test|hand-made|builder|test gap|evidence|this affects test')]
newstate=re.compile(r'(?i)first[- ]time (user|person)|new (user|player|account)\b|fresh (account|install|computer|store)|first launch|nothing fetched|empty store|no terminal|without a terminal')
R=collections.defaultdict(collections.Counter);A=collections.Counter();W=collections.Counter();N=[];acc=[]
for p,(h,d) in seen.items():
    t=git('show',f'{h}:{p}'); m=d[:7]; k='brief' if 'brief' in p else 'build'
    R[(m,k)]['files']+=1
    split=re.split(r'(?i)cases the (brief|design)[^\n]{0,30}accept',t)
    body=split[0]
    fs=re.findall(r'(?m)^[ \t]*(?:[-*]|\d+\.|#+)?[ \t]*[*`\[(]*(?:Finding \d+[^P]{0,8})?P([1-3])\b(.*(?:\n(?![ \t]*(?:[-*#]|\d+\.)|\n).*)*)',body)
    if not fs: R[(m,k)]['no P marks']+=1
    for s,x in fs:
        R[(m,k)]['P'+s]+=1
        if k=='build':
            A[(about_of(x),'P'+s)]+=1
            W[next((n for n,r in who if re.search(r,x)),'unsaid')]+=1
        if newstate.search(x): N.append((d,p,s,x.strip()[:230]))
    if len(split)>1 and re.search(r'(?i)(requires?|at|needs?|from) (the|a) terminal',split[-1]): acc.append((d,p,re.search(r'(?i)[^\n]*(requires?|at|needs?|from) (the|a) terminal[^\n]*',split[-1]).group(0)))
for k in sorted(R): print(*k,dict(R[k]))
print('build findings by first path cited and severity');[print('  ',k,v) for k,v in sorted(A.items())]; print('who meets it, by keyword',dict(W))
print('findings naming a new user, a first launch or an empty store:',len(N))
for n in N: print(' ',n)
print('accepted cases naming the terminal'); 
for a in acc: print(' ',a)
