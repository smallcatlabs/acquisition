# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""1d: what building sessions read. Seeded sample of building sessions; every read call classed by the paths it names.

Run: python3 -I reads.py [N] [SEED]      (defaults 15, 1207)
Writes: reads_sample.tsv (the frame and the draw), reads_calls.tsv (every read call: session, tool, categories,
result chars, archive paths), reads_summary.tsv (per session shares), reads_archive_paths.tsv (each brief/review/
audit path read, with own/other by the rule below, for a hand check).

Frame: top-level sessions in sessions.tsv with repository rust, first_ts >= 2026-10-27, not `self`, not a pure
duplicate, that made (themselves or through a subagent) at least one commit in 10c40dc2..2db7dc95 that touches
product code (session-commits.tsv joined to evidence/git/commits.tsv touches_product). Drawn with random.Random(SEED).

A read call: a Read (file_path), Grep (path), Glob (path/pattern), or a Bash call whose command holds a read verb
(cat, sed, head, tail, grep, rg, less, awk, wc, ls, find, git show/log/diff/grep, bothy, nl) and names a repository
path. Calls in the session file whose record's sessionId is another session (copied history) are skipped; subagent
files are included. Each call is classed by every repository path it names (one call can count in several classes).
Classes: brief, review, audit, rulings (decisions/), entry (AGENTS.md CLAUDE.md GLOSSARY.md REVIEW-CHECKLIST.md
TESTING-NOTES.md .claude/skills), road (roadmap/ other files), records (HISTORY.md *LEDGER.md docs/ search/),
product (crates/*/src), tests (crates/*/tests|unit), tools (tools/ .github/ .githooks/), userdocs (README.md
CLI-REFERENCE.md MCP-REFERENCE.md), other.
Own vs other (briefs and reviews only): a path is "own" if the session or a subagent wrote or edited it, or named
it in a git add, or it appears in the launch background / first prompt / a subagent brief of this session, or
its basename starts with one of the session's step ids or brief stems. Everything else is "other". Crude: a
brief the session reads because its own brief told it to (a predecessor's) counts as other, which is right for
the question; a review of the session's own step that it neither wrote nor was told of counts as other, which
is wrong; reads_archive_paths.tsv lists each for a hand check.
"""
import csv, json, os, re, sys, random, glob, collections
T = os.environ["ACQ_TRANSCRIPTS"]
G = os.path.join(SHARED, "git")
OUT = os.path.dirname(os.path.abspath(__file__))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 15
SEED = int(sys.argv[2]) if len(sys.argv) > 2 else 1207
HOME = os.path.expanduser("~")
MAC = os.path.join(os.environ["ACQ_SESSION_LOGS"], "mac")
WS = os.path.join(os.environ["ACQ_SESSION_LOGS"], "workstation")

prod = {}
for r in csv.DictReader(open(os.path.join(G, "commits.tsv")), delimiter="\t"):
    prod[r["hash"][:7]] = (r["touches_product"] == "1", r["step"])
sess = {r["session_id"]: r for r in csv.DictReader(open(os.path.join(T, "sessions.tsv")), delimiter="\t")}
built = collections.defaultdict(set); steps = collections.defaultdict(set)
for r in csv.DictReader(open(os.path.join(T, "session-commits.tsv")), delimiter="\t"):
    if r["in_part_two_range"] not in ("1", "yes", "True", "true") or not r["short_hash"]: continue
    p = prod.get(r["short_hash"][:7])
    if p and p[0]: built[r["session"]].add(r["short_hash"][:7])
    if p and p[1]: steps[r["session"]].add(p[1])
frame = sorted(s for s in built if s in sess and sess[s]["repository"] == "rust" and sess[s]["first_ts"] >= "2026-10-27"
               and not sess[s]["self"] and not sess[s]["duplicate_of"])
draw = random.Random(SEED).sample(frame, min(N, len(frame)))
with open(os.path.join(OUT, "reads_sample.tsv"), "w") as f:
    f.write(f"# frame {len(frame)} sessions; seed {SEED}; n {len(draw)}\nsession\tdrawn\ttitle\tfirst_ts\tproduct_commits\n")
    for s in frame: f.write(f"{s}\t{int(s in draw)}\t{sess[s]['title']}\t{sess[s]['first_ts']}\t{len(built[s])}\n")

def path_of(s):
    r = sess[s]; base = MAC if r["machine"] == "mac" else WS
    return os.path.join(base, r["project_folder"], s + ".jsonl")

PATH_RE = re.compile(r"(?:(?<=[\s'\"=:(])|^)(?:\./)?((?:roadmap|audits|decisions|crates|tools|docs|search|\.claude/skills|\.github|\.githooks)/[\w./\-*{}]+|(?:AGENTS|CLAUDE|GLOSSARY|REVIEW-CHECKLIST|TESTING-NOTES|README|CLI-REFERENCE|MCP-REFERENCE|HISTORY|RUN-LEDGER|SEAT-LEDGER)\.md)")
VERB = re.compile(r"\b(cat|sed|head|tail|grep|rg|less|awk|wc|ls|find|nl|bothy|git\s+(?:show|log|diff|grep))\b")
def rel(p):
    m = re.search(r"/(?:acquisition|case-study-evidence)(?:/\.claude/worktrees/[^/]+)?/(.*)$", p)
    return m.group(1) if m else p
def cls(p):
    if p.startswith("roadmap/briefs/"): return "brief"
    if p.startswith("roadmap/reviews/"): return "review"
    if p.startswith("audits/"): return "audit"
    if p.startswith("decisions/"): return "rulings"
    if p.startswith(".claude/skills") or p in ("AGENTS.md", "CLAUDE.md", "GLOSSARY.md", "REVIEW-CHECKLIST.md", "TESTING-NOTES.md"): return "entry"
    if p.startswith("roadmap/"): return "road"
    if p.startswith(("docs/", "search/")) or p in ("HISTORY.md", "RUN-LEDGER.md", "SEAT-LEDGER.md"): return "records"
    if re.match(r"crates/[^/]+/src/", p): return "product"
    if re.match(r"crates/[^/]+/(tests|unit)/", p): return "tests"
    if p.startswith(("tools/", ".github/", ".githooks/")): return "tools"
    if p in ("README.md", "CLI-REFERENCE.md", "MCP-REFERENCE.md"): return "userdocs"
    return "other"

def calls_of(s):
    """yield (file_kind, tool, input, result_chars, text_context) for one session and its subagents"""
    top = path_of(s); files = [(top, True)] + [(f, False) for f in sorted(glob.glob(top[:-6] + "/subagents/agent-*.jsonl"))]
    seen = set(); context = []
    for fp, is_top in files:
        pend = {}; sizes = {}
        try: fh = open(fp, errors="replace")
        except FileNotFoundError: continue
        for line in fh:
            try: r = json.loads(line)
            except Exception: continue
            if is_top and r.get("sessionId") and r.get("sessionId") != s: continue
            msg = r.get("message") or {}
            cont = msg.get("content")
            if r.get("type") == "user":
                if isinstance(cont, str): context.append(cont[:20000])
                elif isinstance(cont, list):
                    for b in cont:
                        if b.get("type") == "tool_result":
                            c = b.get("content"); n = len(c) if isinstance(c, str) else sum(len(x.get("text", "")) for x in (c or []) if isinstance(x, dict))
                            sizes[b.get("tool_use_id")] = n
                        elif b.get("type") == "text": context.append(b.get("text", "")[:20000])
            if r.get("type") == "assistant" and isinstance(cont, list):
                for b in cont:
                    if b.get("type") == "tool_use" and b.get("id") not in seen:
                        seen.add(b.get("id")); pend[b["id"]] = (b.get("name"), b.get("input") or {})
                        if b.get("name") in ("Agent", "Task"): context.append(json.dumps(b.get("input"))[:20000])
        for i, (name, inp) in pend.items(): yield ("top" if is_top else "sub", name, inp, sizes.get(i, 0))
    calls_of.context = "\n".join(context)

rows = []; summ = []; arch = []
for s in draw:
    own_written = set(); reads = []
    for fk, name, inp, n in calls_of(s):
        if name in ("Write", "Edit", "MultiEdit", "NotebookEdit"):
            own_written.add(rel(inp.get("file_path", "")))
            continue
        paths = []
        if name == "Read": paths = [rel(inp.get("file_path", ""))]
        elif name == "Grep": paths = [rel(inp.get("path", "") or "")] if inp.get("path") else ["(repo)"]
        elif name == "Glob": paths = [rel((inp.get("path") or "") + "/" + inp.get("pattern", ""))]
        elif name == "Bash":
            c = inp.get("command", "")
            for m in re.finditer(r"git\s+add\s+([^;&|]+)", c):
                for tok in m.group(1).split(): own_written.add(tok.strip("'\""))
            if not VERB.search(c) or re.match(r"\s*git\s+(commit|add|push)", c): continue
            paths = [rel(m.group(1)) for m in PATH_RE.finditer(c)]
            if not paths: continue
        else: continue
        reads.append((fk, name, paths, n))
    ctx = calls_of.context
    keys = {k.lower() for k in steps[s]}
    stems = set(re.findall(r"roadmap/briefs/([\w.\-]+)\.md", ctx[:200000]))
    cnt = collections.Counter(); chars = collections.Counter(); total = 0; total_chars = 0
    for fk, name, paths, n in reads:
        cs = set(); total += 1; total_chars += n
        for p in paths:
            c = cls(p)
            if c in ("brief", "review"):
                b = os.path.basename(p).lower()
                own = (p in own_written or p in ctx or any(b.startswith(k) for k in keys) or any(b.startswith(st.lower()) for st in stems))
                c2 = c + ("_own" if own else "_other")
                arch.append((s[:8], c2, p)); cs.add(c2)
            elif c == "audit": arch.append((s[:8], "audit", p)); cs.add("audit")
            else: cs.add(c)
        for c in cs: cnt[c] += 1; chars[c] += n
        rows.append((s[:8], fk, name, ",".join(sorted(cs)), n, " ".join(p for p in paths if cls(p) in ("brief", "review", "audit"))[:300]))
    archive = sum(1 for fk, name, paths, n in reads if any(cls(p) == "audit" for p in paths) or any(
        cls(p) in ("brief", "review") and ("_other" in "".join(r[1] for r in arch if r[0] == s[:8] and r[2] == p)) for p in paths))
    archive_chars = sum(n for fk, name, paths, n in reads if any(cls(p) == "audit" for p in paths) or any(
        cls(p) in ("brief", "review") and ("_other" in "".join(r[1] for r in arch if r[0] == s[:8] and r[2] == p)) for p in paths))
    summ.append((s[:8], sess[s]["title"][:60], total, archive, f"{archive/total:.3f}" if total else "", total_chars, archive_chars,
                 f"{archive_chars/total_chars:.3f}" if total_chars else "", cnt["brief_own"], cnt["brief_other"], cnt["review_own"], cnt["review_other"], cnt["audit"],
                 cnt["rulings"], cnt["entry"], cnt["road"], cnt["records"], cnt["product"], cnt["tests"], cnt["tools"]))
with open(os.path.join(OUT, "reads_calls.tsv"), "w") as f:
    f.write("session\tfile\ttool\tclasses\tresult_chars\tarchive_paths\n")
    for r in rows: f.write("\t".join(map(str, r)) + "\n")
with open(os.path.join(OUT, "reads_archive_paths.tsv"), "w") as f:
    f.write("session\tclass\tpath\n")
    for r in sorted(set(arch)): f.write("\t".join(r) + "\n")
with open(os.path.join(OUT, "reads_summary.tsv"), "w") as f:
    f.write("session\ttitle\tread_calls\tarchive_calls\tarchive_share\tread_chars\tarchive_chars\tarchive_char_share\tbrief_own\tbrief_other\treview_own\treview_other\taudit\trulings\tentry\troad\trecords\tproduct\ttests\ttools\n")
    for r in summ: f.write("\t".join(map(str, r)) + "\n")
    T_ = sum(r[2] for r in summ); A = sum(r[3] for r in summ); TC = sum(r[5] for r in summ); AC = sum(r[6] for r in summ)
    f.write(f"ALL\t{len(summ)} sessions of a frame of {len(frame)}\t{T_}\t{A}\t{A/T_:.3f}\t{TC}\t{AC}\t{AC/TC:.3f}\n")
print(open(os.path.join(OUT, "reads_summary.tsv")).read())
