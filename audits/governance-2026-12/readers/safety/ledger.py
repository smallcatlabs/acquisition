"""RUN-LEDGER.md's rows: sends summed from the Sends cell (POST/HEAD/GET triples), rows by month
and by who started them as far as the row says it. Run from the root."""
import re,collections
P=H=G=0; rows=[];odd=[]
for l in open('RUN-LEDGER.md'):
    if not re.match(r'\| 20',l): continue
    c=[x.strip() for x in l.strip().strip('|').split(' | ')]
    t=re.findall(r'(\d+)/(\d+)/(\d+)',c[4]); 
    for a in t: P+=int(a[0]);H+=int(a[1]);G+=int(a[2])
    if not t: odd.append((c[0],c[1][:40],c[4]))
    r=c[3].lower()
    k='stopped/halted/aborted/failed' if re.search(r'halted|abort|stopp|refused|rejected|fail|answered 400|no send',r) else 'pass'
    rows.append((c[0],k,c[1][:60],c[4][:40],c[3][:90]))
print('rows',len(rows),'POST',P,'HEAD',H,'GET',G,'sum',P+H+G,'| cells with no triple',odd)
print(collections.Counter((r[0][:7],r[1]) for r in rows))
for r in rows:
    if r[1]!='pass': print(r)
