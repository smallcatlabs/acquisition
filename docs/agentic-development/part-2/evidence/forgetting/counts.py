import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
r"""Things in force, counted at every commit of 10c40dc2..2db7dc95 (and at 0e7ed91d, W43's last).

Run: python3 -I counts.py [E]
Writes: counts_weekly.tsv (one row per week's last commit), counts_lowered.tsv (every commit
that lowers any count, with the delta per count), counts_per_commit.tsv (all commits, all counts).

Counting rules (each crude; see case.md):
  tests      lines matching ^\s*#\[(tokio::)?test\b in any crates/**/*.rs. Kept per commit by the
             diff (-U0, no renames: a moved test nets 0), and checked against git grep at every
             weekly commit. One function may hold a table of many cases; macro-made tests uncounted.
  arch       numbered checks in tools/arch-check.sh's header: lines ^#\s+\d+\.\s whose text does
             not begin "Retired".
  arch_retired  the same lines whose text begins "Retired".
  gate       the names in the `names=(...)` line of tools/gate.sh (0 if no gate.sh).
  hooks      files in .githooks/ whose name is a git hook name.
  workflows  files .github/workflows/*.yml|*.yaml
  breakers   in tools/*-breakers.sh, lines whose first word is a case call
             (run_case, push_case, check_case, expect, expect_paths). Definitions excluded.
  breaker_files  files tools/*-breakers.sh
  skills     directories .claude/skills/<x>/ holding SKILL.md
  rulings    live ruling bullets (^- \*\*C<n>) outside a heading containing "retired" or
             "not doing", in decisions/*.md, AGENTS.md and CONTEXT.md (registry.py's parse).
  tool_files files directly under tools/ (extra; not asked for)
"""
import subprocess, sys, os, re, datetime

E = sys.argv[1] if len(sys.argv) > 1 else os.environ["ACQ_REPO"]
OUT = os.path.dirname(os.path.abspath(__file__))
BASE, FREEZE, W43 = "10c40dc2", "2db7dc95", "0e7ed91d"
TEST = re.compile(r"^\s*#\[(tokio::)?test\b")
HOOKS = {"applypatch-msg", "pre-applypatch", "post-applypatch", "pre-commit", "pre-merge-commit",
         "prepare-commit-msg", "commit-msg", "post-commit", "pre-rebase", "post-checkout", "post-merge",
         "pre-push", "pre-receive", "update", "post-receive", "post-update", "push-to-checkout",
         "pre-auto-gc", "post-rewrite", "reference-transaction"}
CASECALL = re.compile(r"^\s*(run_case|push_case|check_case|expect|expect_paths)\s")
BUL = re.compile(r"^- \*\*C(\d+)\b")

def git(*a): return subprocess.run(["git", "-C", E, *a], capture_output=True, text=True, check=True).stdout
cat = subprocess.Popen(["git", "-C", E, "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
def show(rev, path):
    cat.stdin.write(f"{rev}:{path}\n".encode()); cat.stdin.flush()
    hdr = cat.stdout.readline().split()
    if hdr[-1] == b"missing": return None
    n = int(hdr[2]); d = cat.stdout.read(n); cat.stdout.read(1)
    return d.decode("utf-8", "replace")
def ls(rev, path):
    return [p for p in git("ls-tree", "-r", "--name-only", rev, "--", path).split("\n") if p]

def rulings_live(text, fname):
    n = 0; sect = ""
    for line in text.split("\n"):
        if line.startswith("#"): sect = line.lower(); continue
        if BUL.match(line) and "retired" not in sect and "not doing" not in sect: n += 1
    return n

def full(rev):
    c = {}
    t = show(rev, "tools/arch-check.sh") or ""
    hdr = [l for l in t.split("\n") if re.match(r"^#\s+\d+\.\s", l)]
    c["arch"] = sum(1 for l in hdr if not re.match(r"^#\s+\d+\.\s+Retired", l))
    c["arch_retired"] = len(hdr) - c["arch"]
    g = show(rev, "tools/gate.sh") or ""
    m = re.search(r"^names=\(([^)]*)\)", g, re.M)
    c["gate"] = len(m.group(1).split()) if m else 0
    c["hooks"] = sum(1 for p in ls(rev, ".githooks/") if os.path.basename(p) in HOOKS)
    c["workflows"] = sum(1 for p in ls(rev, ".github/workflows/") if p.endswith((".yml", ".yaml")))
    bf = [p for p in ls(rev, "tools/") if p.endswith("-breakers.sh")]
    c["breaker_files"] = len(bf)
    c["breakers"] = sum(sum(1 for l in (show(rev, p) or "").split("\n") if CASECALL.match(l) and "()" not in l) for p in bf)
    c["skills"] = sum(1 for p in ls(rev, ".claude/skills/") if p.endswith("/SKILL.md") and p.count("/") == 3)
    r = 0
    for p in ls(rev, "decisions/") + ["AGENTS.md", "CONTEXT.md"]:
        if p == "AGENTS.md" or p == "CONTEXT.md" or re.fullmatch(r"decisions/[^/]+\.md", p):
            t = show(rev, p)
            if t: r += rulings_live(t, p)
    c["rulings"] = r
    c["tool_files"] = sum(1 for p in ls(rev, "tools/") if p.count("/") == 1)
    return c

def tests_grep(rev):
    out = subprocess.run(["git", "-C", E, "grep", "-hE", r"^\s*#\[(tokio::)?test\b", rev, "--", "crates/"], capture_output=True, text=True).stdout
    return sum(1 for l in out.split("\n") if l)

KEYS = ["tests", "arch", "arch_retired", "gate", "hooks", "workflows", "breakers", "breaker_files", "skills", "rulings", "tool_files"]
NONTEST_PATHS = ("tools/", ".githooks/", ".github/workflows/", ".claude/skills/", "decisions/", "AGENTS.md", "CONTEXT.md")

# per-commit test deltas from one diff pass
delta = {}; cur = None
p = subprocess.Popen(["git", "-C", E, "log", "--reverse", "--no-renames", "-p", "-U0", "--format=%x1eC %H", f"{BASE}..{FREEZE}", "--", "crates/"],
                     stdout=subprocess.PIPE, text=True, errors="replace")
for line in p.stdout:
    if line.startswith("\x1eC "): cur = line[3:].strip(); delta[cur] = 0; continue
    if line.startswith("+++") or line.startswith("---"): continue
    if line.startswith("diff --git"): fn = line.split(" b/")[-1].strip(); continue
    if line.startswith("+") and fn.endswith(".rs") and TEST.match(line[1:]): delta[cur] += 1
    elif line.startswith("-") and fn.endswith(".rs") and TEST.match(line[1:]): delta[cur] -= 1
p.wait()

commits = []
for blk in git("log", "--reverse", "--no-renames", "--name-only", "--format=%x1e%H\t%aI\t%s", f"{BASE}..{FREEZE}").split("\x1e")[1:]:
    ls_ = blk.strip("\n").split("\n"); h, ad, s = ls_[0].split("\t", 2)
    commits.append((h, ad, s, [x for x in ls_[1:] if x]))

state = full(BASE); state["tests"] = tests_grep(BASE)
rows = [("BASE", BASE, "", "(part one's commit)", dict(state))]
weekly = {}
for h, ad, s, ps in commits:
    y, w, _ = datetime.date.fromisoformat(ad[:10]).isocalendar(); weekly[f"{y}-W{w:02d}"] = h
for h, ad, s, ps in commits:
    new = dict(state)
    new["tests"] = state["tests"] + delta.get(h, 0)
    if any(x.startswith(NONTEST_PATHS) for x in ps):
        f = full(h); new.update(f)
    rows.append(("", h, ad, s, new)); state = new
wk_of = {h: w for w, h in weekly.items()}

with open(os.path.join(OUT, "counts_per_commit.tsv"), "w") as f:
    f.write("hash\tauthor_date\tsubject\t" + "\t".join(KEYS) + "\n")
    for _, h, ad, s, c in rows: f.write(f"{h[:10]}\t{ad}\t{s}\t" + "\t".join(str(c[k]) for k in KEYS) + "\n")

checks = []
with open(os.path.join(OUT, "counts_weekly.tsv"), "w") as f:
    f.write("iso_week\tcommit\t" + "\t".join(KEYS) + "\ttests_by_grep\n")
    w43 = full(W43); w43["tests"] = tests_grep(W43)
    f.write(f"2026-W43\t{W43}\t" + "\t".join(str(w43[k]) for k in KEYS) + f"\t{w43['tests']}\n")
    f.write(f"part-one\t{BASE}\t" + "\t".join(str(rows[0][4][k]) for k in KEYS) + f"\t{rows[0][4]['tests']}\n")
    byh = {h: c for _, h, ad, s, c in rows}
    for w in sorted(weekly):
        h = weekly[w]; c = byh[h]; g = tests_grep(h); checks.append((w, c["tests"], g))
        f.write(f"{w}\t{h[:10]}\t" + "\t".join(str(c[k]) for k in KEYS) + f"\t{g}\n")

with open(os.path.join(OUT, "counts_lowered.tsv"), "w") as f:
    f.write("hash\tauthor_date\tsubject\t" + "\t".join("d_" + k for k in KEYS if k not in ("arch_retired", "tool_files")) + "\td_tool_files\n")
    prev = rows[0][4]
    for _, h, ad, s, c in rows[1:]:
        d = {k: c[k] - prev[k] for k in KEYS}
        main = [k for k in KEYS if k not in ("arch_retired", "tool_files")]
        if any(d[k] < 0 for k in main) or d["tool_files"] < 0:
            f.write(f"{h[:10]}\t{ad}\t{s}\t" + "\t".join(str(d[k]) for k in main) + f"\t{d['tool_files']}\n")
        prev = c
print("diff-kept tests vs git grep at each week:", checks)
