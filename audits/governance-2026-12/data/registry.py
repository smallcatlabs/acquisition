import subprocess, sys, re, statistics
REPO = "."  # run from the tree's root
def git(*a): return subprocess.run(["git","-C",REPO,*a],capture_output=True,text=True).stdout
dates = sys.argv[1:]
print("date\tlive_n\tlive_bytes\tlive_mean\tlive_p90\tnotdoing_n\tnotdoing_bytes\tretired_n\tretired_bytes\tother_bytes\tagents_xcut_n\tagents_xcut_bytes\tagents_bytes")
for d in dates:
    rev = git("rev-list","-1","--first-parent","--before="+d+" 23:59:59","main").strip()
    names = git("ls-tree","-r","--name-only",rev).split("\n")
    pre = "spikes/rust-playground/" if "spikes/rust-playground/Cargo.toml" in names and "crates/acquisition-daemon/Cargo.toml" not in names else ""
    files = [n for n in names if n.startswith(pre+"decisions/") and n.endswith(".md")]
    live=[]; nd=[]; ret=[]; other=0
    for f in files:
        sect=""; cur=None
        txt = git("show", rev+":"+f)
        items=[]  # (kind, bytes)
        for line in txt.split("\n"):
            b=len(line.encode())+1
            if line.startswith("#"):
                sect=line.lower(); cur=None; other+=b; continue
            kind = "ret" if "retired" in sect else ("nd" if any(w in sect for w in ("not doing","parked","deferred")) else "live")
            if line.startswith("- "):
                if kind=="live" and not line.startswith("- **"): other+=b; cur=None; continue
                cur=[kind,b]; items.append(cur)
            elif cur is not None and line.startswith("  ") :
                cur[1]+=b
            else:
                other+=b; cur=None
        for k,b in items:
            (live if k=="live" else nd if k=="nd" else ret).append(b)
    ag = git("show", rev+":"+pre+"AGENTS.md")
    sect=""; xn=0; xb=0
    for line in ag.split("\n"):
        if line.startswith("#"): sect=line.lower(); continue
        if "cross-cutting" in sect:
            xb+=len(line.encode())+1
            if line.startswith("- **"): xn+=1
    if not xn:  # pre-reset: CONTEXT.md cross-cutting
        cx = git("show", rev+":"+pre+"CONTEXT.md")
        for line in cx.split("\n"):
            if line.startswith("#"): sect=line.lower(); continue
            if "cross-cutting" in sect or (sect.startswith("## decisions")):
                xb+=len(line.encode())+1
                if line.startswith("- **"): xn+=1
    p90 = sorted(live)[int(0.9*len(live))] if live else 0
    print(f"{d}\t{len(live)}\t{sum(live)}\t{int(statistics.mean(live)) if live else 0}\t{p90}\t{len(nd)}\t{sum(nd)}\t{len(ret)}\t{sum(ret)}\t{other}\t{xn}\t{xb}\t{len(ag.encode())}")
