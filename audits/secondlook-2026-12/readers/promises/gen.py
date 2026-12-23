import collections
from entries import *
V=[K,S,N,D,C,O,X]
order=["step close","phase close","brief or review round","next edit of the thing","surface change","release","live run, login or GGG answer","game or league event","owner's sitting","date or count","scheduled CI","CI sighting","nothing"]
assert all(e[3] in order for e in E),[e[3] for e in E if e[3] not in order]
assert all(e[5] in V for e in E)
out=[];n=0
for t in order:
    es=[e for e in E if e[3]==t]
    out.append(f"\n### Tied to: {t} ({len(es)})\n\n| # | The promise, and where | Made | Looks against moments, with evidence | Verdict (confidence) | Changed anything? | Source |\n| --- | --- | --- | --- | --- | --- | --- |")
    for e in es:
        n+=1; f=lambda s:s.replace('|','\\|')
        out.append(f"| {n} | {f(e[0])}. *{f(e[1])}* | {f(e[2])} | {f(e[4])} | **{e[5]}** ({f(e[6])}) | {f(e[7])} | {f(e[8])} |")
open('table.md','w').write('\n'.join(out)+'\n')
c=collections.Counter(e[5] for e in E); s=["| Verdict | Entries |","| --- | ---: |"]+[f"| {v} | {c[v]} |" for v in V]+[f"| **all** | {len(E)} |"]
s+=["","| Tied to | "+" | ".join(V)+" | all |","| --- |"+" ---: |"*(len(V)+1)]
for t in order:
    r=[sum(e[3]==t and e[5]==v for e in E) for v in V]; s.append(f"| {t} | "+" | ".join(str(x) if x else '·' for x in r)+f" | {sum(r)} |")
open('counts.md','w').write('\n'.join(s)+'\n'); print('\n'.join(s))
for i,l in enumerate([l for l in out if l.startswith('| ') and l[2].isdigit()]): 
    if '**not kept' in l or '**nobody' in l: print(l[:150].split('. *')[0],'|',l.split(' | ')[2])
