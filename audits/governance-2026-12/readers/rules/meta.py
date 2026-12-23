#!/usr/bin/env python3
"""meta.py <dir>: measures to set beside the dates of the rules about rules."""
import csv,sys,subprocess,re,collections,datetime as D,statistics as S,pickle
d=sys.argv[1]
git=lambda *a:subprocess.run(["git",*a],capture_output=True,text=True,errors="replace").stdout
rd=lambda n:list(csv.DictReader(open(f"{d}/{n}"),delimiter="\t",quoting=csv.QUOTE_NONE))
ru=rd("rules.tsv");ev=rd("events.tsv")
wk=lambda s:(lambda x:(x+D.timedelta(days=6-x.weekday())).isoformat())(D.date.fromisoformat(s))
com=collections.Counter(wk(x) for x in git("log","--first-parent","--since=2026-08-16T00:00:00","--format=%cs").split())
# size of every live ruling at each week's end, from events
sz={};al={};W=sorted(com)
E=collections.defaultdict(list)
for e in ev:
    if e["kind"]=="ruling": E[wk(e["cdate"])].append(e)
print("week_end\tcommits\tbirths\tper100\tlive\tmedian_bytes\tp90\tmax\tover800\tretire_lines_msgs\tAGENTS_commits")
for w in W:
    b=0
    for e in E[w]:
        if e["what"] in("retired","deleted"): sz.pop(e["key"],None)
        else:
            sz[e["key"]]=int(e["bytes_after"]); b+=e["what"] in("born","reborn")
    v=sorted(sz.values()); s=(D.date.fromisoformat(w)-D.timedelta(days=6)).isoformat()
    m=git("log","--first-parent",f"--since={s}T00:00:00",f"--until={w}T23:59:59","--format=%b%x00")
    rl=len(re.findall(r"(?m)^retired .*held by",m)); 
    ac=len(git("log","--first-parent",f"--since={s}T00:00:00",f"--until={w}T23:59:59","--format=%h","--","AGENTS.md","spikes/rust-playground/AGENTS.md","spikes/rust-playground/CONTEXT.md","CONTEXT.md").split())
    print(w,com[w],b,round(100*b/com[w],1),len(v),*( [v[len(v)//2],v[int(len(v)*.9)],v[-1],sum(x>800 for x in v)] if v else ["-"]*4),rl,ac,sep="\t")
