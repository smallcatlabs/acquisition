#!/usr/bin/env python3
"""Every rule this project has had, from the first-parent history of the rule files.

usage: rules.py <outdir> [repo]      (run from the repository root)
writes rules.tsv (one row a rule), events.tsv (one row a rule and commit that
changed it), weeks.tsv (population and bytes at each Sunday's end), commits.tsv
(one row a commit that changed a rule).

Kinds: invariant, ruling (C-id; before 2026-09-02 a titled bullet with no id,
kind `decision`), principle, hardrule, park (Explicitly deferred / Parked, to
2026-10-20), notdoing, checklist (a table row), retired (the one-line form).
Identity: a C-id by its id; an invariant by its number; the rest by the
closest text in the commit before (exact, then same title, then a difflib
ratio of 0.55 or more).
Dates are the committer's (monotonic on this chain); adate is the author's.
"""
import subprocess,sys,re,difflib,csv,collections,datetime,os
out=sys.argv[1]
P="spikes/rust-playground/"
AREAS="daemon network store plans pricing frontends search trade ci process".split()
FILES=["CONTEXT.md","AGENTS.md","REVIEW-CHECKLIST.md"]+[f"decisions/{a}.md" for a in AREAS]
SWAP="e7b813b89"
def git(*a): return subprocess.run(["git",*a],capture_output=True,text=True,check=True).stdout
def paths():
    r=[]
    for f in FILES:
        r+= [P+f, f]
    return r
log=git("log","--first-parent","--reverse","--since=2026-08-16T00:00:00","--format=%H%x09%ct%x09%ad%x09%s","--date=short","--",*paths()).splitlines()
rows=[l.split("\t",3) for l in log]
cat=subprocess.Popen(["git","cat-file","--batch"],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
def blob(c,p):
    cat.stdin.write(f"{c}:{p}\n".encode()); cat.stdin.flush()
    h=cat.stdout.readline().split()
    if h[-1]==b"missing": return None
    n=int(h[2]); d=cat.stdout.read(n); cat.stdout.read(1); return d.decode("utf-8","replace")
def norm(s): return re.sub(r"\s+"," ",s).strip()
def bullets(text):
    """(section, item) for each column-0 bullet or numbered item."""
    sec=sub=""; cur=None; res=[]
    def flush():
        nonlocal cur
        if cur: res.append((sec,sub,norm("\n".join(cur)))); cur=None
    fence=False; blank=False
    for l in text.splitlines():
        if l.startswith("```"): fence=not fence; flush(); continue
        if fence: continue
        if l.startswith("## "): flush(); sec=l[3:].strip(); sub=""; continue
        if l.startswith("#"): flush(); sub=l.strip("# "); continue
        if re.match(r"(- |\d+\. )",l): flush(); cur=[l]; blank=False; continue
        if l.startswith("|"):
            flush(); res.append((sec,sub,norm(l))); continue
        if not l.strip(): blank=True; continue
        if cur is not None:
            if blank and not l.startswith("  "): flush()
            else: cur.append(l); blank=False
    flush(); return res
CID=re.compile(r"^- \*\*(C\d+)\s+—\s+(.*?)\*\*\s*(.*)$")
def parse(files):
    S=[]   # (kind,key,area,title,text)
    for f,t in files.items():
        area=f.split("/")[-1][:-3] if f.startswith("decisions/") else "root"
        for sec,sub,x in bullets(t):
            m=CID.match(x)
            if m:
                kind="retired" if sec.startswith("Retired") or "*Held by:*" in x else "ruling"
                S.append((kind,m[1],area,m[2],x)); continue
            if x.startswith("|"):
                if f=="REVIEW-CHECKLIST.md" and "**" in x:
                    ti=re.search(r"\*\*(.+?)\*\*",x); S.append(("checklist",None,sec.split(":")[0],ti[1],x))
                continue
            ti=re.search(r"^(?:- |\d+\. )\*\*(.+?)\*\*",x); title=ti[1] if ti else x[2:90]
            if "Invariants" in sec:
                n=re.match(r"(\d+)\.",x)
                if n: S.append(("invariant","I"+n[1],"root",title,x))
            elif f in("CONTEXT.md",) and (sec.startswith("Decisions") or sec=="Possible Decisions" or sec.startswith("Frontend boundary")):
                S.append(("decision",None,area,title,x))
            elif sec in("Working style","Principles"): S.append(("principle",None,"root",title,x))
            elif sec=="Hard rules": S.append(("hardrule",None,"root",title,x))
            elif sec.startswith("Parked") or sec.startswith("Explicitly deferred"): S.append(("park",None,area,title,x))
            elif sec=="Not doing": S.append(("notdoing",None,area,title,x))
    return S
class R: pass
rules=[]; live={}; byid={}; events=[]; crow=[]; weeks=[]; prevfiles={}
serial=collections.Counter()
def sim(a,b):
    s=difflib.SequenceMatcher(None,a,b,autojunk=False)
    return s.ratio() if s.quick_ratio()>=0.5 else 0
def born(kind,key,area,title,text,c,how="born"):
    r=R(); r.kind=kind; serial[kind]+=1
    r.key=key or {"decision":"D","principle":"P","hardrule":"H","park":"K","notdoing":"N","checklist":"R"}[kind]+f"{serial[kind]:03d}"
    r.area=area; r.title=title; r.text=text; r.birth=c; r.birthtext=text; r.b0=len(text.encode()); r.bmax=r.b0; r.bmaxat=c
    r.amend=r.pinonly=r.moves=0; r.end=None; r.endhow=""; r.unpinned0=("nothing yet" in text); r.everunpinned=r.unpinned0
    r.from_=""; rules.append(r); ev(r,c,how,0,r.b0); return r
def ev(r,c,what,a,b): events.append((r,r.kind,r.area,c[0][:9],c[2],datetime.date.fromtimestamp(int(c[1])).isoformat(),what,a,b))
def nopin(t): return norm(re.sub(r"\*(Pinned|Details|Evidence):\*.*$","",t))
def touch(r,area,title,text,c):
    a=len(r.text.encode()); b=len(text.encode())
    if area!=r.area: r.moves+=1; ev(r,c,f"moved:{r.area}>{area}",a,b); r.area=area
    if text!=r.text:
        if nopin(text)==nopin(r.text): r.pinonly+=1; w="pin"
        else: r.amend+=1; w="amend"
        was="nothing yet" in r.text; now="nothing yet" in text
        if was and not now: w+="+pinned"
        if now and not was: w+="+unpinned"
        ev(r,c,w,a,b); r.text=text; r.title=title
        if now: r.everunpinned=True
        if b>r.bmax: r.bmax=b; r.bmaxat=c
def kill(r,c,how): r.end=c; r.endhow=how; ev(r,c,how,len(r.text.encode()),0)
def week_end(ts):
    d=datetime.date.fromtimestamp(ts); return d+datetime.timedelta(days=6-d.weekday())
def snap(w,files):
    L=[r for r in rules if r.end is None]; k=collections.Counter(r.kind for r in L)
    by=collections.Counter()
    for r in L: by[r.kind]+=len(r.text.encode())
    un=sum(1 for r in L if r.kind=="ruling" and "nothing yet" in r.text)
    reg=sum(len(t.encode()) for f,t in files.items() if f.startswith("decisions/"))
    weeks.append([w.isoformat()]+[k[x] for x in KINDS]+[by[x] for x in KINDS]+[len(retired),un,reg]+[len(files.get(f,"").encode()) for f in("CONTEXT.md","AGENTS.md","REVIEW-CHECKLIST.md")])
KINDS="invariant decision ruling principle hardrule park notdoing checklist".split()
retired={}
cw=None
for c in rows:
    w=week_end(int(c[1]))
    while cw and w>cw: snap(cw,prevfiles); cw+=datetime.timedelta(days=7)
    cw=w
    files={}
    for f in FILES:
        root=blob(c[0],f); sp=blob(c[0],P+f)
        # before the swap the root AGENTS.md is the C++ app's
        t = sp if sp is not None else (root if not (f=="AGENTS.md" and root and root.startswith("# Repository Guidelines")) else None)
        if t is not None: files[f]=t
    S=parse(files)
    n0=len(events)
    # keyed kinds
    seen=set(); ret={}
    new=collections.defaultdict(list)
    for kind,key,area,title,text in S:
        if kind=="retired": ret[key]=(area,text); continue
        if key: 
            if key in seen: continue
            seen.add(key)
            if key in byid and byid[key].end is None: touch(byid[key],area,title,text,c)
            else:
                # an id entered again after its deletion is a second rule (C187)
                r=born(kind,key,area,title,text,c,"born" if key not in byid else "reborn")
                if key in byid: byid[key].key=key+"a"; r.key=key+"b"
                byid[key]=r
        else: new[kind].append((area,title,text))
    for key,r in list(byid.items()):
        if r.end is None and key not in seen:
            if key in ret: kill(r,c,"retired"); r.heldby=re.sub(r".*\*Held by:\*\s*","",ret[key][1])
            else: kill(r,c,"deleted")
    for k in ret:
        if k not in retired: retired[k]=c[0][:9]
        if k not in byid: 
            print("retired id never live",k,c[0][:9])
    for kind in set(list(new)+["decision","principle","hardrule","park","notdoing","checklist"]):
        old=[r for r in rules if r.kind==kind and r.end is None and not r.key.startswith("C")]
        items=new.get(kind,[])
        left=[]; pool=list(old)
        for a,t,x in items:
            m=next((r for r in pool if r.text==x),None)
            if m: pool.remove(m); touch(m,a,t,x,c)
            else: left.append((a,t,x))
        l2=[]
        for a,t,x in left:
            m=next((r for r in pool if r.title==t),None)
            if m: pool.remove(m); touch(m,a,t,x,c)
            else: l2.append((a,t,x))
        cand=sorted(((max(sim(nopin(r.text)[:1500],nopin(x)[:1500]),sim(r.title,t)*0.85),i,j) for i,(a,t,x) in enumerate(l2) for j,r in enumerate(pool)),reverse=True)
        ui=set();uj=set()
        for s,i,j in cand:
            if s<0.55 or i in ui or j in uj: continue
            ui.add(i);uj.add(j); touch(pool[j],*l2[i],c)
        for i,(a,t,x) in enumerate(l2):
            if i not in ui: born(kind,None,a,t,x,c)
        for j,r in enumerate(pool):
            if j not in uj: kill(r,c,"deleted")
    # the 2026-09-02 registry gives the titled bullets their ids
    if c[0].startswith("56bec9546"):
        ds=[r for r in rules if r.kind=="decision" and r.end is c]; cs=[r for r in rules if r.kind=="ruling" and r.birth is c]
        cand=sorted(((max(sim(re.sub(r"[*]","",d.title)[:300],q.title[:300]),sim(nopin(d.text)[:700],nopin(q.text)[:700])),i,j) for i,d in enumerate(ds) for j,q in enumerate(cs)),reverse=True)
        ui=set();uj=set()
        for s,i,j in cand:
            if s<0.42 or i in ui or j in uj: continue
            ui.add(i);uj.add(j); ds[i].endhow="given id "+cs[j].key; cs[j].from_=ds[i].key+f"({s:.2f})"
    if len(events)>n0:
        e=events[n0:]; crow.append((c[0][:9],c[2],sum(x[6] in("born","reborn") for x in e),sum(x[6]=="retired" for x in e),sum(x[6]=="deleted" for x in e),sum(x[6].startswith("amend") for x in e),sum(x[6].startswith("pin") for x in e),c[3]))
    prevfiles=files
snap(cw,prevfiles)
def d(c): return datetime.date.fromtimestamp(int(c[1]))
last=d(rows[-1])
os.makedirs(out,exist_ok=True)
def tsv(name,head,rs):
    with open(os.path.join(out,name),"w",newline="") as f:
        w=csv.writer(f,delimiter="\t",lineterminator="\n",quoting=csv.QUOTE_NONE,escapechar="\\"); w.writerow(head); w.writerows(rs)
tsv("rules.tsv","kind key area born born_commit amendments pin_only moves bytes_birth bytes_max bytes_last fate ended end_commit days ever_unpinned unpinned_at_birth unpinned_last from headline".split(),
 [(r.kind,r.key,r.area,d(r.birth),r.birth[0][:9],r.amend,r.pinonly,r.moves,r.b0,r.bmax,len(r.text.encode()),r.endhow or "live",d(r.end) if r.end else "",r.end[0][:9] if r.end else "",((d(r.end) if r.end else last)-d(r.birth)).days,int(r.everunpinned),int(r.unpinned0),int("nothing yet" in r.text),r.from_,r.title[:170].replace("\t"," ")) for r in rules])
tsv("events.tsv","key kind area commit adate cdate what bytes_before bytes_after".split(),[(e[0].key,)+e[1:] for e in events])
tsv("weeks.tsv",["week_end"]+KINDS+["b_"+k for k in KINDS]+["retired_lines","unpinned","decisions_bytes","context_bytes","agents_bytes","checklist_bytes"],weeks)
tsv("commits.tsv","commit adate born retired deleted amended pin subject".split(),crow)
import pickle
pickle.dump([{**{k:v for k,v in r.__dict__.items()}} for r in rules],open(os.environ.get("RULES_PICKLE","/dev/null"),"wb"))
print(len(rows),"commits",len(rules),"rules",len(events),"events")
