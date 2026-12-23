"""Bytes of each numbered check in arch-check.sh and docs-check.sh, by its section header, and the class
this reader gives it. Run from the root."""
import re,collections
CL={'arch-check.sh':{'5':'A','15':'A','17':'A','19':'A','11':'B','12':'B','16':'B','10':'B','7':'C','18':'C','8':'D','9':'B','14':'D'},
'docs-check.sh':{'1':'D','2':'D','2b':'D','3':'D','4':'C','5':'B','6':'D','7':'D','8':'D','9':'D'}}
for f,c in CL.items():
    t=open('tools/'+f).read(); parts=re.split(r'^# -{2,} *(\d+b?)\.',t,flags=re.M); tot=collections.Counter(); print(f,'header',len(parts[0].encode()))
    for k,b in zip(parts[1::2],parts[2::2]): tot[c.get(k,'?')]+=len(b.encode()); print('  check',k,c.get(k,'?'),len(b.encode()))
    print('  by class',dict(tot))
