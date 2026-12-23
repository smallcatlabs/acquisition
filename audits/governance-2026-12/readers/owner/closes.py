#!/usr/bin/env python3
"""Step closes as reports. usage: git log --reverse --grep='^Step: ' --date=short --format='%h%x1f%ad%x1f%s%x1f%b%x1e' HEAD | python3 -I closes.py [sample]
player line: a sentence of the body saying what a player, person, user or agent (can now|meets|sees|...). Keyword proxy.
openings: 'open' counts for the owner (C179: each close says how many are open). size: body bytes.
sample N: print the first two paragraphs of every Nth close, for reading by hand."""
import sys,re,statistics as st
R=[r.strip('\n').split('\x1f') for r in sys.stdin.read().split('\x1e') if r.strip()]
if len(sys.argv)>1:
    n=int(sys.argv[1])
    for r in R[n//2::n]: print('##',r[0],r[1],r[2]);print('   ','\n    '.join('\n\n'.join(r[3].strip().split('\n\n')[:2]).split('\n')[:14]))
    sys.exit()
rx=re.compile(r"(what (a|the) (player|person|user|agent)|(player|person|user|agent)s?( or an agent)?( who [^.]{0,40})? (can( now)?|now|meets?|sees?|gets?|is now|notices?)|(for|to) (you|a player|a person|a user):|nothing (a|that a) (player|person|user))",re.I)
op=re.compile(r"(trigger:ruling|open rulings?|wait(ing|s)? (on|for) (him|the owner))",re.I)
for lo,hi,name in (('2026-11-09','2026-11-25','before C171 asked for a plain line (to 11-25)'),('2026-11-26','2026-12-05','11-26 to 12-05'),('2026-12-06','2026-12-22','12-06 to 12-22')):
    v=[r for r in R if lo<=r[1]<=hi]
    b=[r[3] for r in v]
    first=[' '.join('\n\n'.join(x.strip().split('\n\n')[:2]).split()) for x in b]
    print(name,'closes',len(v),'| player line anywhere',sum(bool(rx.search(' '.join(x.split()))) for x in b),'| in first two paragraphs',sum(bool(rx.search(x)) for x in first),'| names his open decisions',sum(bool(op.search(x)) for x in b),'| median bytes',st.median(len(x.encode()) for x in b),'max',max(len(x.encode()) for x in b))
