"""Bytes the thin entry file must hold by the synthesis's own list. Run from the worktree root: python3 -I <this file>"""
import re
t=open('AGENTS.md').read(); p=open('decisions/process.md').read()
sec=lambda n: re.search(r'## '+n+r'.*?(?=\n## |\Z)',t,re.S).group(0)
b=lambda s: len(s.encode())
inv=re.sub(r'\s*\*Pinned:\*.*?(?=\n\d\. |\Z)','',sec('Invariants'),flags=re.S)
rows=[('title and head',b(t[:t.index('## What')])),('what Acquisition is',b(sec('What Acquisition is'))),('invariants, words only',b(inv))]
for c in ['C170','C171','C179','C203','C221']:
    rows.append((c+', rule without its reason',b(re.search(r'^- \*\*'+c+r' — (.*?)\*Why:\*',p,re.M|re.S).group(1))))
for r in rows: print(r[1],r[0])
print(sum(r[1] for r in rows),'before any stop or pointer; hard rules today are',b(sec('Hard rules')))
