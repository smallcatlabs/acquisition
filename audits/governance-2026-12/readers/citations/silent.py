#!/usr/bin/env python3
"""The dead-or-silent test: for a ruling whose occasions leave a trace, count the occasions before and
after its birth and how many comply. Prints one block a ruling."""
import pickle,re,subprocess,collections,csv,os,statistics as st
S='/tmp/claude-1001/s/144213572588/scratchpad/readers/citations/'; D=os.path.dirname(os.path.abspath(__file__))
C,o=pickle.load(open(S+'class.pkl','rb'))
born={r['id']:r['born'] for r in csv.DictReader(open(D+'/rulings.tsv'),delimiter='\t')}
git=lambda *a:subprocess.run(['git',*a],capture_output=True,text=True,errors='replace').stdout
def per(name,rows,b):
    """rows: (date, complies)"""
    for w,f in(('before',lambda d:d<b),('after',lambda d:d>=b)):
        v=[x for x in rows if f(x[0])]; print(f'  {name} {w} {b}: occasions {len(v)}, comply {sum(x[1] for x in v)}' + (f' ({100*sum(x[1] for x in v)//len(v)}%)' if v else ''))
msgs=[(x['ad'][:10],h,x['body'],x['parents']) for h,x in C.items()]
# added/removed test fns per commit, and brief sizes, from the patches
rem=collections.defaultdict(set); add=collections.defaultdict(set); newfile=collections.defaultdict(list); h=None;path='';prev=''
for l in open(S+'patches.txt',errors='replace'):
    if l[0]=='\x01': h=l[1:].strip()
    elif l.startswith('--- '): prev=l[4:].strip()
    elif l.startswith('+++ '):
        path=l[6:].strip()
        if prev=='/dev/null': newfile[h].append(path)
    elif l[0] in '+-' and '.rs' in path+prev:
        m=re.match(r'[+-]\s*(?:pub )?(?:async )?fn (\w+)\(\s*\)',l)
        if m and ('tests' in path+prev): (add if l[0]=='+' else rem)[h].add(m.group(1))
print('C154 a commit that nets away test functions carries a "retired" line (three or more names gone, none re-added in it)')
alltests_now=set(re.findall(r'fn (\w+)\(',git('grep','-hoE',r'fn \w+\(','--','*.rs')))
r=[(C[h]['ad'][:10],bool(re.search(r'\bretired\b.*;?\s*held by',re.sub(r'\s+',' ',C[h]['body'])))) for h in rem if h in C and len(rem[h]-add[h])>=3 and not C[h]['parents'][1:]]
per('commits',r,born['C154'])
print('C153 new test files under tests/ per 100 commits, and closes that name what they retired')
for a,b in(('2026-09-02',born['C153']),(born['C153'],'2026-12-23')):
    n=sum(a<=x['ad'][:10]<b for x in C.values()); f=sum(len([p for p in v if re.search(r'/tests/[^/]+\.rs$|/tests/.*/[^/]+\.rs$',p)]) for h,v in newfile.items() if a<=C[h]['ad'][:10]<b); print(f'  {a}..{b}: {f} files in {n} commits = {100*f/n:.1f}/100')
print('C174 a brief stands under 8,000 bytes when first committed')
names=git('log','--since=2026-09-02','--diff-filter=A','--format=%x01%h %ad','--date=short','--name-only','--','roadmap/briefs').split('\x01')[1:]
r=[];sz=collections.defaultdict(list)
for b in names:
    L=b.strip().split('\n'); hh,d=L[0].split()
    for p in L[1:]:
        if p.endswith('.md') and not re.search('PROMPT|TEMPLATE',p):
            n=len(git('show',f'{hh}:{p}').encode()); r.append((d,n<=8000)); sz[d>=born['C174']].append(n)
per('briefs',r,born['C174']); print('  median bytes before/after',st.median(sz[False]),st.median(sz[True]))
print('C176 reviews per reviewed thing (saved reviews grouped by name without the hash)')
rv=git('log','--since=2026-09-02','--diff-filter=A','--format=%x01%h %ad','--date=short','--name-only','--','roadmap/reviews').split('\x01')[1:]
g={};first={}
for b in rv:
    L=b.strip().split('\n'); d=L[0].split()[1]
    for p in L[1:]:
        m=re.match(r'.*/(.+?)-[0-9a-f]{7,9}\.md$',p)
        if m and 'prompt' not in p: k=re.sub(r'-(fixes?|r\d|round-?\d|b\d+)$','',m.group(1)); g.setdefault(k,set()).add(p); first[k]=min(first.get(k,d),d)
per('groups with three or fewer',[(first[k],len(v)<=3) for k,v in g.items()],born['C176'])
print('  over three after:',[(k,len(v)) for k,v in g.items() if len(v)>3 and first[k]>=born['C176']])
print('C177 a saved review names an outside model (Codex/GPT) or says why not')
q=[]
for d,hh,b,p in msgs:
    f=[x for x in newfile.get(hh,[]) if 'roadmap/reviews/' in x and 'prompt' not in x]
    if f: q.append((d,bool(re.search(r'codex|gpt',b,re.I))))
per('commits saving a review',q,born['C177'])
print('C178/C175 a "Step:" close carries Review: or No review:')
per('closes',[(d,bool(re.search(r'^(Review|No review):',b,re.M))) for d,hh,b,p in msgs if re.search(r'^Step: ',b,re.M)],'2026-12-22')
print('C179 a close says how many ruling issues are open')
per('closes',[(d,bool(re.search(r'trigger:ruling|open (?:for|before|to) (?:him|the owner)|(?:owner.s|his) queue|waiting on the owner|waits? on (?:him|the owner)',b))) for d,hh,b,p in msgs if re.search(r'^Step: ',b,re.M)],born['C179'])
print('C171 no branch: merge commits, and commits whose first parent line is not main cannot be seen; merges only')
for a,b in(('2026-09-02',born['C171']),(born['C171'],'2026-12-23')):
    n=[x for x in msgs if a<=x[0]<b]; print(f'  {a}..{b}: {sum(len(x[3])>1 for x in n)} merges in {len(n)} commits')
print('C172 which model a design brief and a build name in the trailer (after birth)')
t=collections.Counter()
for d,hh,b,p in msgs:
    if d<born['C172']: continue
    m=re.search(r'(?:Assisted-by|Co-Authored-By): Claude (\w+)',b); m=m.group(1) if m else 'none'
    nf=[x for x in newfile.get(hh,[]) if 'roadmap/briefs/' in x]
    k='design brief' if any('design' in x for x in nf) else 'brief' if nf else 'review saved' if any('roadmap/reviews' in x for x in newfile.get(hh,[])) else 'other'
    t[k,m]+=1
print('  ',sorted(t.items()))
print('C185, C183, C181, C110: no trace of an occasion in the record')
