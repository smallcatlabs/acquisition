"""Which tracked text do real sessions open? Counts Read paths and Bash path mentions per session.
Reads only tool_use inputs from transcripts; prints no user text."""
import json, glob, os, re, sys, collections, subprocess, time
ROOT = "<repo>"
SINCE = time.mktime(time.strptime(sys.argv[1], "%Y-%m-%d")) if len(sys.argv) > 1 else 0
tracked = subprocess.run(["git", "-C", ROOT, "ls-files"], capture_output=True, text=True).stdout.split("\n")
docs = [p for p in tracked if p.endswith(".md")]
docset = set(docs)
files = [f for d in glob.glob("~/.claude/projects/-<repo-slug>*")
         for f in glob.glob(d + "/**/*.jsonl", recursive=True) if os.path.getmtime(f) >= SINCE]
def rel(p):
    m = re.search(r"smallcatlabs/acquisition(?:/\.claude/worktrees/[^/]+|/runs/lanes/[^/]+)?/(.+)$", p)
    return m.group(1) if m else None
def container(p):
    for pre in ("audits/", "roadmap/briefs/", "roadmap/reviews/", "decisions/", ".claude/skills/", "docs/design/", "search/", "roadmap/"):
        if p.startswith(pre): return pre
    return p if "/" not in p else "(code-tree md)"
path_re = re.compile(r"(?:[\w.\-]+/)*[\w.\-]+\.md")
sess_read = collections.defaultdict(set)   # doc -> sessions (Read tool)
sess_bash = collections.defaultdict(set)   # doc -> sessions (named in a Bash command)
kinds = collections.Counter(); edits_rs = set(); n_sess = 0; pack = set(); show = set()
for f in files:
    sid = f; n_sess += 1
    try: fh = open(f, errors="replace")
    except OSError: continue
    for line in fh:
        if '"tool_use"' not in line: continue
        try: o = json.loads(line)
        except Exception: continue
        c = (o.get("message") or {}).get("content")
        if not isinstance(c, list): continue
        for b in c:
            if not isinstance(b, dict) or b.get("type") != "tool_use": continue
            name, inp = b.get("name"), b.get("input") or {}
            if name == "Read":
                r = rel(inp.get("file_path", "") or "")
                if r and r in docset: sess_read[r].add(sid)
            elif name in ("Edit", "Write"):
                r = rel(inp.get("file_path", "") or "")
                if r and r.endswith(".rs"): edits_rs.add(sid)
            elif name == "Bash":
                cmd = inp.get("command", "") or ""
                if "bothy.py pack" in cmd: pack.add(sid)
                if "bothy.py show" in cmd: show.add(sid)
                if re.search(r"\b(cat|head|tail|sed|less|wc)\b", cmd):
                    for m in path_re.findall(cmd):
                        m = m.lstrip("./")
                        if m in docset: sess_bash[m].add(sid)
print(f"transcript files since {sys.argv[1] if len(sys.argv)>1 else 'ever'}: {n_sess}; that edited a .rs: {len(edits_rs)}; ran bothy pack: {len(pack)}; bothy show: {len(show)}")
opened = {d: sess_read[d] | sess_bash[d] for d in docs}
by = collections.defaultdict(lambda: [0, 0, 0, set()])
for d in docs:
    k = container(d); by[k][0] += 1
    if opened[d]: by[k][1] += 1; by[k][3] |= opened[d]
    by[k][2] += os.path.getsize(os.path.join(ROOT, d)) if os.path.exists(os.path.join(ROOT, d)) else 0
print("\ncontainer | md files | ever opened | bytes | distinct sessions opening any | of builders")
for k, (n, o, b, s) in sorted(by.items(), key=lambda kv: -kv[1][2]):
    print(f"{k:28} {n:5} {o:5} {b:9} {len(s):5} {len(s & edits_rs):5}")
print("\ntop single docs by sessions (all / builder sessions):")
for d, s in sorted(opened.items(), key=lambda kv: -len(kv[1]))[:45]:
    print(f"{len(s):4} {len(s & edits_rs):4}  {d}")
