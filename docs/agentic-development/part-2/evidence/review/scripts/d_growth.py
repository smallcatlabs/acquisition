import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""4d: what review rounds add and remove, and how much of it lasts.
Unit: one saved build/fix answer with a resolvable commit.
 - round 1 (the build): diff of the range its first line names (`a^..b` or `a..b`), else named^..named.
 - round N>=2 (a fix round): tree diff from round N-1's reviewed commit to round N's (typically the
   review's save commit and the fix commit; 2 commits median).
Lines counted in code paths only: crates/** (product = src/**, tests = tests/** or *tests*), tools/**,
.githooks/**; not .md. Moved files count as delete plus add (--no-renames).
Survival: for each added code line (stripped, >= 8 chars), is the same text still in the same path at the
last commit 30 days after the reviewed commit (first-parent of the freeze history)? Only for units whose
reviewed commit is 30+ days before the freeze."""
import csv, subprocess, re, collections, datetime
E = os.environ["ACQ_REPO"]
S = WORK
def git(*a): return subprocess.run(["git", "-C", E, *a], capture_output=True, text=True).stdout
R = [r for r in csv.DictReader(open(f"{SHARED}/steps/reviews.tsv"), delimiter="\t")
     if r["kind"] == "answer" and r["reviews"] in ("build", "fixes") and r["named_commit_exists"] == "yes"]
by = collections.defaultdict(dict)
for r in R: by[r["key"]][int(r["round"])] = r
def cls(p):
    if p.endswith(".md") or p.startswith("roadmap/") or p.startswith("audits/") or p.startswith("decisions/") or p.startswith("docs/"): return None
    if p.startswith("crates/"):
        if "/tests/" in p or p.endswith("tests.rs") or "/tests.rs" in p: return "test"
        return "product"
    if p.startswith("tools/") or p.startswith(".githooks/"): return "tool"
    return None
def diff(a, b):
    out = git("diff", "--no-renames", "-U0", a, b)
    added = collections.defaultdict(list); n = collections.Counter(); path = None
    for ln in out.split("\n"):
        if ln.startswith("+++ "):
            path = ln[6:] if ln.startswith("+++ b/") else None
        elif ln.startswith("--- "):
            pass
        elif path is not None and cls(path) and ln.startswith("+") and not ln.startswith("+++"):
            n[(cls(path), "add")] += 1
            s = ln[1:].strip()
            if len(s) >= 8: added[path].append(s)
        elif ln.startswith("-") and not ln.startswith("---"):
            pass
    # deletions need the old path; use numstat for counts
    n2 = collections.Counter()
    for ln in git("diff", "--no-renames", "--numstat", a, b).split("\n"):
        p = ln.split("\t")
        if len(p) == 3 and cls(p[2]) and p[0] != "-":
            n2[(cls(p[2]), "add")] += int(p[0]); n2[(cls(p[2]), "del")] += int(p[1])
    return n2, added
first_line_range = re.compile(r"`?([0-9a-f]{7,40})(\^?)\.\.([0-9a-f]{7,40})`?")
freeze_t = int(git("show", "-s", "--format=%ct", "HEAD").strip())
rows = []
for key, d in by.items():
    for rd in sorted(d):
        r = d[rd]; b = r["named_commit"]
        if rd == 1:
            m = first_line_range.search(r["verdict_200"] or "")
            a = (m.group(1) + ("^" if m.group(2) else "")) if m else b + "^"
        else:
            if rd - 1 not in d: continue
            a = d[rd - 1]["named_commit"]
        if not git("rev-parse", "--verify", "-q", a + "^{commit}").strip(): continue
        n, added = diff(a, b)
        t = int(git("show", "-s", "--format=%ct", b).strip() or 0)
        surv = tot = None
        if t and t + 30 * 86400 <= freeze_t:
            at = git("rev-list", "-1", "--first-parent", f"--before={t + 30*86400}", "HEAD").strip()
            tot = surv = 0
            for p, lines in added.items():
                body = git("show", f"{at}:{p}")
                have = {x.strip() for x in body.split("\n")}
                tot += len(lines); surv += sum(1 for x in lines if x in have)
        rows.append(dict(key=key, round=rd, date=r["added_date"], file=r["path"].split("/")[-1],
                         p_add=n[("product","add")], p_del=n[("product","del")], t_add=n[("test","add")], t_del=n[("test","del")],
                         o_add=n[("tool","add")], o_del=n[("tool","del")], lines_checked=tot if tot is not None else "", survived=surv if surv is not None else ""))
cols = ["key","round","date","file","p_add","p_del","t_add","t_del","o_add","o_del","lines_checked","survived"]
with open(f"{EVIDENCE}/review/out_d_growth.tsv", "w") as f:
    f.write("\t".join(cols) + "\n")
    for r in rows: f.write("\t".join(str(r[c]) for c in cols) + "\n")
def summ(name, g):
    pa = sum(r["p_add"] for r in g); pd = sum(r["p_del"] for r in g); ta = sum(r["t_add"] for r in g); td = sum(r["t_del"] for r in g)
    oa = sum(r["o_add"] for r in g); od = sum(r["o_del"] for r in g)
    netdel = sum(1 for r in g if (r["p_add"]+r["t_add"]) < (r["p_del"]+r["t_del"]))
    touched = [r for r in g if r["p_add"]+r["t_add"]+r["p_del"]+r["t_del"] > 0]
    ch = [r for r in g if r["lines_checked"] != "" and r["lines_checked"] > 0]
    lc = sum(r["lines_checked"] for r in ch); sv = sum(r["survived"] for r in ch)
    print(f"{name}\tunits {len(g)}\tproduct +{pa}/-{pd}\ttests +{ta}/-{td}\ttools +{oa}/-{od}\tnet(prod+test) {pa+ta-pd-td:+}\tnet-deletion units {netdel}/{len(touched)}\tadded code lines checked at +30d {lc}, still there {sv} ({sv/max(1,lc):.0%})")
summ("round 1 (builds)", [r for r in rows if r["round"] == 1])
summ("rounds 2+ (fixes)", [r for r in rows if r["round"] >= 2])
summ("fixes before 11-25", [r for r in rows if r["round"] >= 2 and r["date"] < "2026-11-25"])
summ("fixes from 11-25", [r for r in rows if r["round"] >= 2 and r["date"] >= "2026-11-25"])
summ("fixes 11-09..11-24", [r for r in rows if r["round"] >= 2 and "2026-11-09" <= r["date"] < "2026-11-25"])
