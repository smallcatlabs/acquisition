"""Sends and bad answers as RUN-LEDGER.md says them, and the journal sends no row holds.
usage, from the worktree: python3 -I ledger.py"""
import re,collections,subprocess,sys,datetime,os
rows=[]
for l in open('RUN-LEDGER.md'):
    if not re.match(r'\| 20',l): continue
    c=[x.strip() for x in l.strip().strip('|').split(' | ')]
    T=re.findall(r'(\d+)/(\d+)/(\d+)',c[4]); n=[sum(int(t[i]) for t in T) for i in range(3)]
    loose=sum(int(x) for x in re.findall(r'\+ ?(\d+) (?:GET|transport)',re.sub(r'\([^)]*GET[^)]*\)','',c[4])))
    v=c[5]; rows.append((c[0][:10],n,loose,v,c[3],c[4]))
P,H,G=(sum(r[1][i] for r in rows) for i in range(3)); X=sum(r[2] for r in rows)
print('rows',len(rows),'| rows with a send',sum(sum(r[1])>0 for r in rows),'| first',rows[0][0],'last',rows[-1][0])
print('POST',P,'HEAD',H,'GET',G,'| triples',P+H+G,'| written beside a triple',X,'| total',P+H+G+X)
print('Violations cells other than 0:',[(r[0],r[3]) for r in rows if r[3]!='0'])
print('bad answers told in Result or Sends:',[(r[0],m) for r in rows for m in re.findall(r'\d+ of \d+ fetches answered 400|\(the 400\)|1 GET 503|lost in transport|transport failure',r[4]+' '+r[5])])
print('rows to read, a 4xx or 5xx code in the text that is not "no" or "zero":')
for n,l in enumerate(open('RUN-LEDGER.md'),1):
    k=[m[2] for m in re.finditer(r'(no |zero |0 × )?(?<![\d,:.#-])(4(?:00|01|03|04|22|29)|50[0-4])(?![\d,:.])',l) if not m[1]] if re.match(r'\| 20',l) else []
    if k: print('   line',n,l[2:12],' '.join(k))
if any('2026-12-22' in r[0] or '2026-12-23' in r[0] for r in rows): print('a row is dated 12-22 or 12-23')
else: print('no row is dated 12-22 or 12-23 here; on main:',len(re.findall(r'(?m)^\| 2026-12-2[23]',subprocess.run(['git','show','main:RUN-LEDGER.md'],capture_output=True,text=True).stdout)))
here=os.path.dirname(os.path.abspath(__file__))
o=subprocess.run([sys.executable,'-I',here+'/journals.py'],capture_output=True,text=True).stdout
J={a:int(b) for a,b in re.findall(r'(\d{4}-\d\d-\d\d):(\d+)',o)}; L=collections.Counter()
for r in rows: L[r[0]]+=sum(r[1])+r[2]
D=sorted(datetime.date.fromisoformat(x) for x in set(J)|{d for d in L if L[d]}); cl=[]
for d in D:
    if cl and (d-cl[-1][-1]).days<=2: cl[-1].append(d)
    else: cl.append([d])
ex=0
for c in cl:
    j=sum(J.get(str(d),0) for d in c);l=sum(L[str(d)] for d in c); ex+=max(0,j-l)
    print(f'  {c[0]}..{c[-1]} ledger {l} journals {j}'+(f'  journal-only {j-l}' if j>l else ''))
print('journal sends beyond the ledger, summed by cluster of days:',ex,'| ledger + those:',P+H+G+X+ex)
