import re
from entries import E
import gen
num={};n=0
for t in gen.order:
    for e in E:
        if e[3]==t: n+=1; num[id(e)]=n
un=[e for e in E if e[5] in ('not kept','nobody named')]
un.sort(key=lambda e:re.search(r'2026-\d\d-\d\d',e[2]).group(0))
row=[f"| {re.search(r'2026-..-..',e[2]).group(0)} | {e[0]} | {num[id(e)]} | {e[5]} |" for e in un]
print('\n'.join(row[:14]))
re_=', '.join(str(num[id(e)]) for e in E if re.search('re-checked|also `|`late`|`experiments`',e[8]))
r=lambda f:open(f).read()
open('REPORT.md','w').write(r('head.md')+r('counts.md')+r('mid.md').replace('@@OLD@@','\n'.join(row[:10]))+r('table.md')+r('tail.md').replace('@@WAITS@@',r('waits.md').strip()).replace('@@RE@@',re_))
