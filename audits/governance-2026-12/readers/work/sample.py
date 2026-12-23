#!/usr/bin/env python3
"""sample.py: 17 commits a week (W33 joined to W34), seed 20261222, non-merge commits
that touch the Rust tree or its rules (cpp-only commits are left out of the frame)."""
import random,csv,collections
from weekly import R,W,prim
random.seed(20261222)
S=collections.defaultdict(list)
for h,k in R.items():
    if prim(k)=='cpp': continue
    w=W[h]; S['2026-W34' if w=='2026-W33' else w].append(h)
with open('sample.tsv','w') as f:
    f.write('n\tweek\tcommit\tframe\n');n=0
    for w in sorted(S):
        L=sorted(S[w])
        for h in random.sample(L,17): n+=1;f.write(f'{n}\t{w}\t{h[:10]}\t{len(L)}\n')
print(n)
