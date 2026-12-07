# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Breaker's measurement: what a building session actually puts in its context, before and after 9 November,
and whether commit messages (the channel the case says the prose moved to) are on anyone's reading path.

Frame: top-level Rust sessions (sessions.tsv) not `self`, not a pure duplicate, that made (themselves or by a
subagent) at least one commit in 10c40dc2..2db7dc95 touching product code (session-commits.tsv x commits.tsv,
the frame rule of cases/forgetting/reads.py). Strata: BEFORE = first_ts in [2026-10-27, 2026-11-09);
AFTER = first_ts >= 2026-11-10. Draw N per stratum with random.Random(SEED) before reading anything.

For each drawn session, the top file and its subagent files (copied records skipped by the sessionId rule):
 - autoload: `instructions` attachments in the top file: bytes of the project files they carry (AGENTS.md,
   CLAUDE.md, MEMORY.md under the project's memory folder); the owner's user-level file is left out. Each
   attachment counted (a reload after compaction is read again). Subagent files carry none: a LOWER bound.
 - skills: isMeta user text beginning 'Base directory for this skill' (a skill body loaded into context).
 - tool results: characters of each tool_result's content, by the call that made it:
   standing_rules  Read/Grep/Glob or a Bash read naming decisions/, AGENTS.md, CLAUDE.md, GLOSSARY, REVIEW-CHECKLIST,
                   TESTING-NOTES, .claude/skills, process.md; or `bothy.py pack|show|list|cite`
   step_docs       roadmap/briefs, roadmap/reviews, other roadmap/ files; `gh issue view|list`, `gh api .../issues`
   records         HISTORY.md, *LEDGER.md, docs/, audits/, search/ (not data)
   commit_msgs     the commit-message text inside the output of `git log` / `git show` (a whole output when the
                   format is %B/%b/%s; else the 4-space-indented lines under a `commit <sha>` header, up to the diff)
   git_other       the rest of git log/show/diff output
   code_output     everything else (code, test output, builds, writes' echoes)
 - product+test lines committed by the session (sum of add+rem over its product-touching commits), for a rate.
Outputs reading_path_sample.tsv, reading_path.tsv (per session), reading_path_summary.txt.
Run: python3 -I reading_path.py [N] [SEED]   (defaults 12, 2026)
Flaws: chars of results, not tokens; a result read but truncated by the harness is counted at its logged size;
a Bash call that both reads rules and runs code is classed by the first rule that fires (rules first)."""
import csv, json, os, re, sys, random, glob, collections, statistics
S = WORK
T = os.environ["ACQ_TRANSCRIPTS"] + ""; G = SHARED + "/git"; OUT = EVIDENCE + "/trade/attack"
N = int(sys.argv[1]) if len(sys.argv) > 1 else 12
SEED = int(sys.argv[2]) if len(sys.argv) > 2 else 2026
files = [json.loads(l) for l in open(T + "/work/files.jsonl")]
byf = collections.defaultdict(list)
for f in files: byf[f["sid"]].append(f)
prod = {}
for r in csv.DictReader(open(G + "/commits.tsv"), delimiter="\t"):
    prod[r["hash"][:7]] = (r["touches_product"] == "1", sum(int(r[k + "_" + c] or 0) for k in ("add", "rem") for c in ("product", "tests")))
sess = {r["session_id"]: r for r in csv.DictReader(open(T + "/sessions.tsv"), delimiter="\t")}
built = collections.defaultdict(set)
for r in csv.DictReader(open(T + "/session-commits.tsv"), delimiter="\t"):
    if r["in_part_two_range"] not in ("1", "yes", "True", "true") or not r["short_hash"]: continue
    p = prod.get(r["short_hash"][:7])
    if p and p[0]: built[r["session"]].add(r["short_hash"][:7])
frame = sorted(s for s in built if s in sess and sess[s]["repository"] == "rust" and sess[s]["first_ts"] >= "2026-10-27"
               and not sess[s]["self"] and not sess[s]["duplicate_of"])
before = [s for s in frame if sess[s]["first_ts"] < "2026-11-09"]
after = [s for s in frame if sess[s]["first_ts"] >= "2026-11-10"]
rng = random.Random(SEED)
draw = [("before", s) for s in rng.sample(before, min(N, len(before)))] + [("after", s) for s in rng.sample(after, min(N, len(after)))]
with open(OUT + "/reading_path_sample.tsv", "w") as f:
    f.write(f"# frame before {len(before)}, after {len(after)}; seed {SEED}; n {N} per stratum\nstratum\tsession\ttitle\tfirst_ts\n")
    for st, s in draw: f.write(f"{st}\t{s}\t{sess[s]['title'][:70]}\t{sess[s]['first_ts']}\n")

RULES = re.compile(r"(decisions/|AGENTS\.md|CLAUDE\.md|GLOSSARY|REVIEW-CHECKLIST|TESTING-NOTES|\.claude/skills|SKILL\.md|process\.md|bothy\.py\s+(pack|show|list|cite))")
STEP = re.compile(r"(roadmap/|gh\s+issue\s+(view|list)|gh\s+api\s+\S*issues)")
REC = re.compile(r"(HISTORY\.md|LEDGER\.md|docs/|audits/|search/(?!.*/data/))")
GITLOG = re.compile(r"\bgit\s+(-C\s+\S+\s+)?(log|show)\b")
def tool_class(name, inp):
    if name in ("Read", "NotebookRead"): s = inp.get("file_path", "")
    elif name in ("Grep", "Glob", "LS"): s = (inp.get("path") or "") + " " + (inp.get("pattern") or "")
    elif name == "Bash": s = inp.get("command", "")
    else: return "code_output"
    if name == "Bash" and GITLOG.search(s) and not RULES.search(s) and not STEP.search(s): return "gitlog"
    if RULES.search(s): return "standing_rules"
    if STEP.search(s): return "step_docs"
    if REC.search(s): return "records"
    return "code_output"
def msg_chars(cmd, text):
    if re.search(r"--(format|pretty)=[^ ]*%[Bbs]", cmd) or re.search(r"--(format|pretty)=['\"][^'\"]*%[Bbs]", cmd):
        return len(text)
    n = 0; inhdr = False
    for line in text.split("\n"):
        if re.match(r"(commit )?[0-9a-f]{7,40}\b", line) and line.startswith("commit "): inhdr = True; continue
        if line.startswith("diff --git"): inhdr = False; continue
        if inhdr and line.startswith("    "): n += len(line) + 1
    if re.search(r"--oneline", cmd): n = len(text)  # subjects only, all of it is message text
    return n
def result_text(c):
    if isinstance(c, str): return c
    if isinstance(c, list): return "\n".join(x.get("text", "") for x in c if isinstance(x, dict))
    return ""
rows = []
for st, s in draw:
    fl = byf.get(s, [])
    C = collections.Counter(); seen = set()
    for f in fl:
        pend = {}
        for line in open(f["path"], errors="replace"):
            try: r = json.loads(line)
            except Exception: continue
            if not f["agent"] and r.get("sessionId") and r.get("sessionId") != s: continue
            u = r.get("uuid")
            if u and u in seen: continue
            if u: seen.add(u)
            t = r.get("type")
            if t == "attachment" and not f["agent"]:
                a = r.get("attachment") or {}
                if a.get("type") == "instructions":
                    for x in a.get("files", []):
                        p = x.get("path", "")
                        if x.get("type") == "User": continue
                        C["autoload"] += len(x.get("content", ""))
                continue
            msg = r.get("message") or {}; cont = msg.get("content")
            if t == "user" and r.get("isMeta"):
                txt = cont if isinstance(cont, str) else result_text(cont)
                if txt.startswith("Base directory for this skill"): C["skills"] += len(txt)
                continue
            if t == "assistant" and isinstance(cont, list):
                for b in cont:
                    if isinstance(b, dict) and b.get("type") == "tool_use": pend[b.get("id")] = (b.get("name"), b.get("input") or {})
            if t == "user" and isinstance(cont, list):
                for b in cont:
                    if isinstance(b, dict) and b.get("type") == "tool_result":
                        name, inp = pend.get(b.get("tool_use_id"), ("?", {}))
                        txt = result_text(b.get("content")); n = len(txt)
                        k = tool_class(name, inp)
                        if k == "gitlog":
                            m = msg_chars(inp.get("command", ""), txt); C["commit_msgs"] += m; C["git_other"] += n - m
                        else: C[k] += n
    lines = sum(prod[h][1] for h in built[s])
    rows.append((st, s[:8], sess[s]["title"][:50], lines, C))
K = ["autoload", "skills", "standing_rules", "step_docs", "records", "commit_msgs", "git_other", "code_output"]
with open(OUT + "/reading_path.tsv", "w") as f:
    f.write("stratum\tsession\ttitle\tprod_test_lines_committed\t" + "\t".join(K) + "\ttotal\n")
    for st, s, ti, ln, C in rows: f.write("\t".join(map(str, [st, s, ti, ln] + [C[k] for k in K] + [sum(C[k] for k in K)])) + "\n")
out = []
for st in ("before", "after"):
    R = [r for r in rows if r[0] == st]; tot = collections.Counter()
    for r in R: tot.update(r[4])
    T_ = sum(tot[k] for k in K); L = sum(r[3] for r in R)
    out.append(f"{st}: {len(R)} sessions, {T_/1e6:.2f} M chars, {L} product+test lines committed")
    out.append("  shares: " + "; ".join(f"{k} {100*tot[k]/T_:.1f}%" for k in K))
    rules = tot["autoload"] + tot["skills"] + tot["standing_rules"]
    out.append(f"  standing rules (autoload+skills+rules reads) {rules/1e3:.0f} kB = {100*rules/T_:.1f}%; per session median "
               f"{statistics.median(r[4]['autoload']+r[4]['skills']+r[4]['standing_rules'] for r in R)/1e3:.0f} kB; per committed line {rules/L:.1f} chars")
    sd = tot["step_docs"]; out.append(f"  step docs {sd/1e3:.0f} kB = {100*sd/T_:.1f}%; per committed line {sd/L:.1f}")
    out.append(f"  commit messages read {tot['commit_msgs']/1e3:.0f} kB = {100*tot['commit_msgs']/T_:.2f}%; sessions reading >1 kB of messages: "
               f"{sum(1 for r in R if r[4]['commit_msgs'] > 1000)} of {len(R)}")
    out.append(f"  per-session median share of standing rules: {statistics.median((r[4]['autoload']+r[4]['skills']+r[4]['standing_rules'])/max(1,sum(r[4][k] for k in K)) for r in R):.3f}")
open(OUT + "/reading_path_summary.txt", "w").write("\n".join(out) + "\n"); print("\n".join(out))
