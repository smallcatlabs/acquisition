#!/usr/bin/env python3
"""table.py: the report's weekly table. Commit shares: product (a shipping code or table line), tests,
tools (with manifests), user documents, rules (with comment-only commits left in 'other'), records, research."""
import re
from weekly import C,A,weeks
R={l.split()[0]:l.split()[2] for l in open('ratio.txt') if l.startswith('2026')}
H={l.split()[0]:l.split()[1:4] for l in open('hours.txt') if l.startswith('2026')}
U={l.split()[0]:l.split()[4] for l in open('hours.txt') if l.startswith('2026') and len(l.split())>4}
print('| Week | Commits | Prod | Test | Tool | User | Rule | Rec | Res | Lines prod/test/tool/rule/rec | R | Hours |\n|---|---|---|---|---|---|---|---|---|---|---|---|')
for w in weeks:
    c=C[w];n=sum(c.values());p=lambda *k:round(100*sum(c[x] for x in k)/n)
    a=A[w];ln=sum(a[k] for k in('product','test','mock','tools','userdoc','rules','record','manifest')) or 1;q=lambda *k:round(100*sum(a[x] for x in k)/ln)
    print(f"| {w[5:]} | {n} | {p('product','data')} | {p('test')} | {p('tools','manifest')} | {p('userdoc')} | {p('rules')} | {p('record','empty')} | {p('research')} | {q('product')}/{q('test','mock')}/{q('tools')}/{q('rules')}/{q('record')} | {R[w]} | {H[w][0]} |")
