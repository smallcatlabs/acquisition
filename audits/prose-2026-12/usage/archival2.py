"""Archive use: for each Read of a tracked .md, how old was the file (since first commit) when read?
Window 2026-11-27..2026-12-10 (excludes today's audit). Top-level sessions and subagent files told apart."""
import json, glob, os, re, collections, subprocess, datetime as dt
ROOT = "<repo>"
out = subprocess.run(["git", "-C", ROOT, "log", "--diff-filter=A", "--name-only", "--format=@%cI", "--", "*.md"], capture_output=True, text=True).stdout
born = {}; cur = None
for l in out.split("\n"):
    if l.startswith("@"): cur = dt.datetime.fromisoformat(l[1:]).astimezone(dt.timezone.utc)
    elif l: born[l] = cur  # log is newest-first, so the last write wins = earliest add
tracked = set(subprocess.run(["git", "-C", ROOT, "ls-files", "*.md"], capture_output=True, text=True).stdout.split("\n"))
lo = dt.datetime(2026, 11, 27, tzinfo=dt.timezone.utc); hi = dt.datetime(2026, 12, 11, tzinfo=dt.timezone.utc)
def rel(p):
    m = re.search(r"smallcatlabs/acquisition(?:/\.claude/worktrees/[^/]+|/runs/lanes/[^/]+)?/(.+)$", p or "")
    return m.group(1) if m else None
def cont(p):
    for pre in ("audits/", "roadmap/briefs/", "roadmap/reviews/", "decisions/", ".claude/skills/", "docs/design/", "search/", "roadmap/"):
        if p.startswith(pre): return pre
    return "(root md)" if "/" not in p else "(other)"
ev = collections.defaultdict(lambda: collections.defaultdict(set))  # cont -> bucket -> sessions
files_old = collections.defaultdict(set); touched = collections.defaultdict(set); dirgrep = collections.defaultdict(set); skills = collections.Counter(); tops = set(); subs = set()
for d in glob.glob("~/.claude/projects/-<repo-slug>*"):
    for f in glob.glob(d + "/**/*.jsonl", recursive=True):
        sub = "/subagents/" in f or os.path.basename(f).startswith("agent-")
        for line in open(f, errors="replace"):
            if '"tool_use"' not in line: continue
            try: o = json.loads(line)
            except Exception: continue
            ts = o.get("timestamp")
            if not ts: continue
            t = dt.datetime.fromisoformat(ts.replace("Z", "+00:00"))
            if not (lo <= t < hi): continue
            (subs if sub else tops).add(f)
            for b in (o.get("message") or {}).get("content") or []:
                if not isinstance(b, dict) or b.get("type") != "tool_use": continue
                inp = b.get("input") or {}
                if b.get("name") == "Skill": skills[(inp.get("skill"), f)] += 1
                rs = []
                if b.get("name") == "Read": rs = [rel(inp.get("file_path"))]
                elif b.get("name") == "Bash":
                    cmd = inp.get("command") or ""
                    if re.search(r"\b(cat|head|tail|sed|less|grep|rg|awk)\b", cmd) and not re.search(r"\bgit (add|commit|mv|rm)\b", cmd):
                        rs = [m.lstrip("./") for m in re.findall(r"(?:[\w.\-]+/)*[\w.\-]+\.md", cmd)]
                        for dname in ("audits", "roadmap/reviews", "roadmap/briefs"):
                            if re.search(r"\b(grep|rg)\b[^|;&]*\s" + dname + r"/?(\s|$)", cmd): dirgrep[dname].add(f)
                for r in rs:
                  if not r or r not in tracked or r not in born: continue
                  touched[r].add(f)
                  age = (t - born[r]).days
                  bucket = "same-day" if age < 1 else "1-6d" if age < 7 else "7-20d" if age < 21 else "21d+"
                  ev[cont(r)][bucket].add(f)
                  if age >= 7: files_old[cont(r)].add(r)
print(f"window 2026-11-27..2026-12-10: top-level transcripts {len(tops)}, subagent transcripts {len(subs)}")
print("container                    sessions reading a file aged: same-day  1-6d  7-20d  21d+ | distinct files read at age>=7d")
for k in sorted(ev):
    e = ev[k]; print(f"{k:28} {len(e['same-day']):9} {len(e['1-6d']):5} {len(e['7-20d']):6} {len(e['21d+']):5} | {len(files_old[k])}")
sk = collections.Counter(s for (s, f) in skills)
print("\nSkill tool invocations by skill (sessions):", dict(sk.most_common(25)))
for k in ("audits/", "roadmap/briefs/", "roadmap/reviews/"):
    c = collections.Counter()
    print(f"\n{k}: the files read at age>=7d, sample:", sorted(files_old[k])[:12])

print("\nsessions that grep a whole archive dir:", {k: len(v) for k, v in dirgrep.items()})
print("\nper-doc sessions in window (Read or shell read), top 40 of", len(touched), "docs touched; tracked md:", len(tracked))
for d, v in sorted(touched.items(), key=lambda kv: -len(kv[1]))[:40]: print(f"{len(v):4}  {d}")
for k in ("audits/", "roadmap/briefs/", "roadmap/reviews/"):
    print(k, "files touched at age>=7d:", len(files_old[k]), "of", sum(1 for t in tracked if t.startswith(k)))
