# every paragraph of a commit message since a date that opens on words saying a gap is known and left/kept/accepted
import subprocess,re,sys
raw=subprocess.run(['git','log','--since=2026-10-22','--format=%h%x01%ad%x01%s%x01%b%x00','--date=short'],capture_output=True,text=True,cwd='.').stdout
pat=re.compile(r'^(Known,? (and|but) (left|kept|accepted)|Known limits?|Known gaps?|Known:|Left (open|as (it|they) (is|are)|alone|standing|undone|for|out)|Left:|Accepted|Costs? (the owner )?accepted|Not (done|fixed|built|taken|covered)( here)?[:,. ]|Kept as|What (it|this) does not|The cost|Known and)',re.I)
n=0
for c in raw.split('\0'):
  p=c.strip('\n').split('\x01')
  if len(p)<4: continue
  h,d,s,b=p
  paras=re.split(r'\n\s*\n',b)
  hits=[]
  for i,x in enumerate(paras):
    if pat.match(x): hits.append(' '.join(x.split())[:int(sys.argv[1]) if len(sys.argv)>1 else 600])
  if hits:
    n+=1; print(f'## {h} {d} {s[:110]}')
    for x in hits: print('  *',x)
print(n,'commits')
