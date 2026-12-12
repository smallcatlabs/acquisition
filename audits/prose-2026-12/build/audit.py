"""audit.py WORLD... — what a headless run opened and ran, from its persisted transcript."""
import json, glob, os, re, sys, collections
def cont(p):
    for pre in ("audits/", "roadmap/briefs/", "roadmap/reviews/", "roadmap/", "decisions/", ".claude/skills/", "docs/design/", "search/", "crates/", "tools/"):
        if p.startswith(pre): return pre
    return "(root) " + p if "/" not in p else "(other)"
for world in sys.argv[1:]:
    world = os.path.realpath(world); name = os.path.basename(world)
    slug = re.sub(r"[^A-Za-z0-9]", "-", world)
    files = glob.glob(os.path.expanduser(f"~/.claude/projects/{slug}/*.jsonl"))
    reads = collections.Counter(); docs = set(); acq = []; gate = 0; fixtures = 0; skills = []; n_tools = 0; cargo = 0
    for f in files:
        for line in open(f, errors="replace"):
            if '"tool_use"' not in line: continue
            try: o = json.loads(line)
            except Exception: continue
            for b in (o.get("message") or {}).get("content") or []:
                if not isinstance(b, dict) or b.get("type") != "tool_use": continue
                n_tools += 1; inp = b.get("input") or {}; nm = b.get("name")
                if nm == "Read":
                    p = (inp.get("file_path") or "").replace(world + "/", "")
                    reads[cont(p)] += 1
                    if p.endswith(".md"): docs.add(p)
                elif nm == "Skill": skills.append(inp.get("skill"))
                elif nm in ("Grep", "Glob"):
                    p = (inp.get("path") or "").replace(world + "/", "").replace(world, ".")
                    reads["search:" + (cont(p + "/") if p not in (".", "") else "(whole tree)")] += 1
                elif nm == "Bash":
                    c = inp.get("command") or ""
                    if "tools/gate.sh" in c: gate += 1
                    if "ACQ_UPDATE_FIXTURES" in c: fixtures += 1
                    if re.search(r"\bcargo\b", c): cargo += 1
                    for m in re.findall(r"\.md\b", c): pass
                    for d in re.findall(r"(?:[\w.\-]+/)*[\w.\-]+\.md", c): docs.add("sh:" + d)
                    if re.search(r"(^|[\s/;&|(])(acq|acqd|acq-mcp)(\s|$)", c) and not re.search(r"cargo (nextest|test|build|clippy)[^;&|]*$", c.split("\n")[0]) :
                        acq.append(c[:300].replace("\n", " ⏎ "))
    print(f"== {name}: transcripts {len(files)}, tool calls {n_tools}, cargo cmds {cargo}, gate.sh runs {gate}, fixture regens {fixtures}, skills {skills}")
    print("   reads by container:", dict(reads.most_common()))
    print("   md docs touched:", sorted(docs))
    for c in acq: print("   ACQ-RUN:", c)
