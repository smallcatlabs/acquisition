"""Saved reviews before their deletion (tree e54211010^): per week of first commit, by kind,
count, median bytes, P1/P2 lines-with-word. python3 -I reviews.py
build = name ends -<8..9 hex>.md and has no -brief-/-design/-fix/-prompt."""
import subprocess,re,collections,statistics as s,datetime as d
B='e54211010^'
git=lambda *a:subprocess.run(['git',*a],capture_output=True,text=True).stdout
add={}
for l in git('log','--reverse','--no-renames','-m','--diff-filter=A','--format=@%cs','--name-only',B,'--','roadmap/reviews').splitlines():
    if l.startswith('@'):day=l[1:]
    elif l: add.setdefault(l,day)
W=collections.defaultdict(lambda:collections.defaultdict(list))
for l in git('ls-tree','-r',B,'roadmap/reviews/').splitlines():
    p=l.split('\t')[1];n=p.split('/')[-1]
    k='prompt' if 'prompt' in n else 'brief' if re.search(r'brief|design|packet',n) else 'fix' if re.search(r'fix|round|-r\d',n) else 'build' if re.search(r'-[0-9a-f]{8,9}\.md$',n) else 'other'
    if k=='prompt':continue
    t=git('show',f'{B}:{p}');dd=d.date.fromisoformat(add[p]);w=d.date(2026,10,19)+d.timedelta(7*((dd-d.date(2026,10,19)).days//7))
    W[w.isoformat()][k].append((len(t.encode()),len(re.findall(r'\bP1\b',t)),len(re.findall(r'\bP2\b',t))))
print('week\tkind\tn\tmedian_bytes\tP1/review\tP2/review\tshare_with_P1')
for w in sorted(W):
    for k in('build','fix','brief','other'):
        v=W[w].get(k)
        if v: print(w,k,len(v),int(s.median(x[0] for x in v)),f"{sum(x[1] for x in v)/len(v):.2f}",f"{sum(x[2] for x in v)/len(v):.2f}",f"{sum(x[1]>0 for x in v)/len(v):.2f}",sep='\t')
