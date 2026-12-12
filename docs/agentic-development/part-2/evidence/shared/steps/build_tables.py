#!/usr/bin/env python3
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
# Usage: python3 -I build_tables.py   (reads $E via git only; writes beside this file)
import subprocess, re, csv, os, sys, statistics, datetime, collections
E = os.environ["ACQ_REPO"]
OUT = os.path.dirname(os.path.abspath(__file__))
BASE, FREEZE = "10c40dc2", "2db7dc95"

def git(*a, inp=None):
    return subprocess.run(["git", "-C", E, *a], input=inp, capture_output=True, text=True, check=True, errors="replace").stdout

def tsv(name, header, rows):
    with open(os.path.join(OUT, name), "w", newline="") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow(header)
        for r in rows:
            w.writerow([str(x).replace("\t", " ").replace("\n", " ").replace("\r", " ") for x in r])

def day(iso): return iso[:10]

# ---------- all commits up to freeze
US, RS = "\x1f", "\x1e"
raw = git("log", FREEZE, f"--format=%H{US}%aI{US}%s{US}%B{RS}")
commits = {}
order = []
for rec in raw.split(RS):
    rec = rec.strip("\n")
    if not rec: continue
    h, d, s, b = rec.split(US, 3)
    commits[h] = dict(h=h, d=d, s=s, body=b); order.append(h)
inrange = set(git("rev-list", f"{BASE}..{FREEZE}").split())
print("range commits", len(inrange))

# ---------- reviews
files_freeze = git("ls-tree", "--name-only", FREEZE, "roadmap/reviews/").split("\n")
files_freeze = [p for p in files_freeze if p]
files_base = set(git("ls-tree", "--name-only", BASE, "roadmap/reviews/").split("\n")) - {""}
def addlog(path):
    out = git("log", FREEZE, "--no-renames", "--reverse", f"--format=C{US}%H{US}%aI", "--name-status", "--", path)
    ev = collections.defaultdict(list); cur = None
    for ln in out.split("\n"):
        if ln.startswith("C" + US):
            _, h, d = ln.split(US); cur = (h, d)
        elif ln.strip() and cur:
            st, p = ln.split("\t", 1); ev[p].append((st, cur[0], cur[1]))
    return ev
rev_ev = addlog("roadmap/reviews")
deleted_reviews = [(p, e) for p, e in rev_ev.items() if any(x[0] == "D" for x in e)]

NAME = re.compile(r"^(?P<key>.+?)(?P<mid>-brief|-fixes)?-(?P<h>[0-9a-f]{8})(?P<pr>-prompt)?\.md$")
def classify(path):
    fn = os.path.basename(path)
    m = NAME.match(fn)
    if not m: return dict(kind="answer", what="other", key=fn[:-3], hash="", mid="")
    key, mid, h, pr = m["key"], m["mid"], m["h"], m["pr"]
    kind = "prompt" if pr else "answer"
    if mid == "-brief": what = "brief"
    elif mid == "-fixes": what = "fixes"
    elif key.endswith("-design"): what = "design"
    else: what = "build"
    return dict(kind=kind, what=what, key=key, hash=h, mid=mid or "")

# hashes
allhash = sorted({classify(p)["hash"] for p in files_freeze} - {""})
res = git("cat-file", "--batch-check", inp="\n".join(h + "^{commit}" for h in allhash) + "\n").split("\n")
hres = {}
for h, r in zip(allhash, res):
    hres[h] = r.split()[0] if r.endswith("commit " + r.split()[-1]) or " commit " in r else None
    if " missing" in r or "ambiguous" in r: hres[h] = None
    else: hres[h] = r.split()[0]
def commit_date(h):
    full = hres.get(h)
    if not full: return ""
    return commits[full]["d"] if full in commits else git("log", "-1", "--format=%aI", full).strip()

STEPS_ORDER = []
# ---------- steps (close commits)
step_rows = []
closes = []
for h in order:
    if h not in inrange: continue
    b = commits[h]["body"]
    ids = re.findall(r"^Step: (\S+)\s*$", b, re.M)
    for sid in ids: closes.append((sid, h))
stepids = {sid for sid, _ in closes}

# ---------- read all review files
def blob(path): return git("show", f"{FREEZE}:{path}")
REV = re.compile(r"(Codex|GPT[- ]?[\w.]*|Gemini|Claude\s+(?:Opus|Sonnet|Fable|Haiku)[\w. ]{0,6}|Claude|Opus|Sonnet|Fable)", re.I)
def reviewer(text, msgbody):
    body = "\n".join(l for l in msgbody.split("\n") if not re.match(r"(Assisted-by|Co-Authored-By|Step):", l))
    m = REV.search(body)
    if m: return m.group(1).strip(), "adding-commit message"
    m = re.search(r"\b(Codex|Gemini|GPT-?\d[\w.]*)\b", text[:3000], re.I)
    if m: return m.group(1), "file text"
    return "", ""

TAG = re.compile(r"^\s*(?:(?:[-*]|\d+\.)\s+|#+\s+)?[*_`\[( ]*(P[0-3])\b")
BOLDTAG = re.compile(r"\*\*[^*]{0,30}?\[?(P[0-3])\b")
ITEM = re.compile(r"^(\s*)(?:[-*]|\d+\.)\s+(.*)$")
META = re.compile(r"^[*_`\s]*(Findings|Not verified|Not checked|Nitpicks?|Brief|Plan|Prompt|Verified|Checked|No findings)\b", re.I)
STOP = re.compile(r"^[*_`\s\-]*(Not verified|Not checked|Nitpicks?|Brief|Plan|Prompt)\b", re.I)
CITE = re.compile(r"([A-Za-z0-9_./\-]+\.[A-Za-z0-9]{1,5}):(\d+)")
SHAPE = re.compile(r"\bshapes?\s+((?:\d+[a-z]?)(?:\s*(?:,|and|&|/)\s*\d+[a-z]?)*)", re.I)
PREFIX = re.compile(r"^/(?:Users|home)/.*?/acquisition/(?:\.claude/worktrees/[^/]+/)?")
tree = git("ls-tree", "-r", "--name-only", FREEZE).split("\n")
bybase = collections.defaultdict(list)
for p in tree:
    if p: bybase[os.path.basename(p)].append(p)

def cite_of(text):
    ms = list(CITE.finditer(text[:500]))
    if not ms: return "", ""
    m = ms[0]; path, line = m[1], m[2]
    for m2 in ms[1:]:
        if os.path.basename(m2[1]) == os.path.basename(path) and len(m2[1]) > len(path):
            path = m2[1]; break
    return PREFIX.sub("", path), line

def pclass(path):
    if not path: return ""
    full = path
    if "/" not in path and len(bybase.get(path, [])) == 1: full = bybase[path][0]
    parts = full.split("/"); fn = parts[-1]; ext = fn.rsplit(".", 1)[-1] if "." in fn else ""
    if "tests" in parts[:-1] or "fixtures" in parts[:-1] or fn in ("tests.rs",) or fn.startswith("test_") or fn.endswith("_test.rs") or fn.endswith("_tests.rs"): return "test"
    if parts[0] in ("tools", ".githooks", ".github", ".cargo", ".config") or ext in ("sh", "py", "ps1") or fn in ("deny.toml",): return "tool or script"
    if ext in ("md", "txt") or parts[0] in ("decisions", "docs", "roadmap", "audits", "search"): return "document"
    if ext in ("rs", "html", "js", "css", "toml", "json") and ("src" in parts or ext in ("rs", "html", "js", "css")): return "product source"
    return "other"

def parse_answer(text):
    lines = text.split("\n")
    items = []  # (indent, tagged, tag, text)
    cur = None; stop = False
    for ln in lines:
        mi = ITEM.match(ln)
        mt = TAG.match(ln)
        if not mt and mi:
            mb = BOLDTAG.search(mi[2][:110])
            if mb: mt = mb
        if mt or (mi and len(mi[1]) <= 3 and not stop and not META.match(mi[2])):
            if cur: items.append(cur)
            cur = dict(tag=mt[1] if mt else "", text=ln.strip())
            continue
        if mi and STOP.match(mi[2]): stop = True
        if STOP.match(ln.strip().lstrip("#").strip()) and not mi: stop = True
        if mi and len(mi[1]) <= 3 and META.match(mi[2]):
            if cur: items.append(cur); cur = None
            continue
        if not ln.strip():
            if cur: items.append(cur); cur = None
        elif cur: cur["text"] += " " + ln.strip()
    if cur: items.append(cur)
    return items

rows_r = []; rows_f = []; info = {}
for p in files_freeze:
    c = classify(p); fn = os.path.basename(p)
    ev = rev_ev.get(p, [])
    adds = [e for e in ev if e[0] == "A"]
    a = adds[0] if adds else ("", "", "")
    text = blob(p)
    body = commits[a[1]]["body"] if a[1] in commits else ""
    rv, rvs = reviewer(text if c["kind"] == "answer" else text, body)
    full = hres.get(c["hash"]) if c["hash"] else None
    info[p] = dict(c=c, text=text, a=a, rv=rv, rvs=rvs, full=full, bytes=len(text.encode()), rdate=commit_date(c["hash"]) if c["hash"] else "")

# rounds
groups = collections.defaultdict(list)
for p, i in info.items():
    c = i["c"]
    if c["kind"] != "answer" or not c["hash"]: continue
    series = "brief" if c["what"] == "brief" else ("design" if c["what"] == "design" else "build")
    groups[(c["key"], series)].append(p)
rnd = {}
for g, ps in groups.items():
    ps.sort(key=lambda p: (info[p]["rdate"] or info[p]["a"][2], info[p]["a"][2], p))
    for n, p in enumerate(ps, 1): rnd[p] = n

stats = {}  # path -> counts
for p in sorted(info):
    i = info[p]; c = i["c"]; text = i["text"]
    first = ""
    para = []
    for ln in text.split("\n"):
        if ln.strip(): para.append(ln.strip())
        elif para: break
    first_para = " ".join(para)
    is_item = bool(para) and (TAG.match(para[0]) or ITEM.match(para[0]) or para[0].startswith("#"))
    verdict_present = "no" if (c["kind"] == "prompt" or not para or is_item) else "yes"
    verdict = first_para[:200] if verdict_present == "yes" else ""
    cnt = collections.Counter(); unparsed = ""
    if c["kind"] == "answer":
        items = parse_answer(text)
        has_tag = any(it["tag"] for it in items)
        for it in items:
            tag = it["tag"]; t = it["text"]
            if not tag and (has_tag or re.search(r"not verified|not checked|nitpick|execution|none\b", t[:110], re.I)): continue
            t_clean = re.sub(r"^(?:[-*]|\d+\.|#+)\s+", "", t)
            if not tag and re.match(r"^[*_`\s]*(Findings:?\*?\*?:?\s*none|No findings)", t_clean, re.I): continue
            path, line = cite_of(t_clean)
            sh = SHAPE.search(t_clean)
            shape = ";".join(re.findall(r"\d+[a-z]?", sh[1])) if sh else ""
            cnt[tag or "untagged"] += 1
            rows_f.append([p, c["key"], rnd.get(p, ""), c["what"], tag or "untagged", f"{path}:{line}" if path else "", pclass(path), shape, t_clean[:240]])
        if re.search(r"\bP[0-3]\b", text) and not any(cnt[k] for k in ("P0", "P1", "P2", "P3")):
            unparsed = "P-tag text present, no tagged item parsed"
    stats[p] = (cnt, unparsed)
    a = i["a"]
    rows_r.append([p, i["bytes"], a[1][:8], day(a[2]) if a[2] else "", "yes" if p in files_base else "", c["kind"], c["what"], c["key"], c["hash"],
                   ("yes" if i["full"] else "no") if c["hash"] else "", day(i["rdate"]) if i["rdate"] else "",
                   (("in range" if i["full"] in inrange else "before range") if i["full"] else ""),
                   rnd.get(p, ""), i["rv"], i["rvs"],
                   cnt["P0"], cnt["P1"], cnt["P2"], cnt["P3"], cnt["untagged"], unparsed, (len(re.findall(r"changes what gets built", text, re.I)) if c["kind"] == "answer" else ""),
                   (("yes" if (i["bytes"] > 1500 and not any(ITEM.match(l) or TAG.match(l) for l in text.split("\n"))) else "no") if c["kind"] == "answer" else ""),
                   verdict_present, verdict])
tsv("reviews.tsv", ["path", "bytes", "added_commit", "added_date", "in_part1_base", "kind", "reviews", "key", "named_commit", "named_commit_exists", "named_commit_date", "named_commit_range", "round", "reviewer", "reviewer_matched_on", "P0", "P1", "P2", "P3", "untagged", "unparsed", "phrase_changes_what_gets_built", "prose_only", "verdict_present", "verdict_200"], rows_r)
tsv("findings.tsv", ["review_path", "key", "round", "reviews", "priority", "cited_path_line", "path_class", "shape_tags", "text_240"], rows_f)

# ---------- steps
sid_set = stepids
def mentions(sid):
    pat = re.compile(r"(?<![\w-])" + re.escape(sid) + r"(?![\w-])")
    starts = 0; anyc = 0; dates = []
    for h in order:
        s = commits[h]["s"]
        if s.startswith(sid) and not re.match(re.escape(sid) + r"[\w-]", s):
            starts += 1
        if pat.search(s): anyc += 1; dates.append(commits[h]["d"])
    return starts, anyc, dates

# briefs
brief_ev = addlog("roadmap/briefs")
brief_rows = []
sizes_q = []
for p, ev in brief_ev.items():
    for st, h, d in ev:
        if st != "D": sizes_q.append(f"{h}:{p}")
szres = git("cat-file", "--batch-check", inp="\n".join(sizes_q) + "\n").split("\n")
sz = {q: (int(r.split()[2]) if r.split()[1] == "blob" else None) for q, r in zip(sizes_q, szres)}
freeze_briefs = {p for p in git("ls-tree", "-r", "--name-only", FREEZE, "roadmap/briefs/").split("\n") if p}
base_briefs = {p for p in git("ls-tree", "-r", "--name-only", BASE, "roadmap/briefs/").split("\n") if p}
brief_first = {}; brief_freeze = {}
for p, ev in sorted(brief_ev.items()):
    touches = [e for e in ev]
    inr = [e for e in touches if e[1] in inrange]
    if not (inr or p in base_briefs): continue
    first = touches[0]
    szs = [sz.get(f"{h}:{p}") for st, h, d in touches if st != "D" and sz.get(f"{h}:{p}") is not None]
    last = touches[-1]
    atf = len(git("show", f"{FREEZE}:{p}").encode()) if p in freeze_briefs else ""
    dele = day(last[2]) if last[0] == "D" else ""
    brief_rows.append([p, first[1][:8], day(first[2]), sz.get(f"{first[1]}:{p}", ""), max(szs) if szs else "", atf if atf != "" else f"deleted {dele}", len(touches), len(inr), "yes" if p in base_briefs else ""])
    if p in freeze_briefs:
        brief_first[os.path.basename(p)[:-3]] = (day(first[2]), atf)
tsv("briefs.tsv", ["path", "first_commit", "first_date", "bytes_at_first_commit", "peak_bytes", "bytes_at_freeze_or_deleted", "commits_touching_all_history", "commits_touching_in_range", "present_at_base"], brief_rows)

# attach reviews to steps
byk = collections.defaultdict(lambda: collections.Counter())
fcount = collections.defaultdict(collections.Counter)
for p in info:
    c = info[p]["c"]
    if c["kind"] != "answer": continue
    byk[c["key"]][c["what"]] += 1
    cn = stats[p][0]
    for k in ("P0", "P1", "P2", "P3", "untagged"): fcount[c["key"]][k] += cn[k]
retire_re = re.compile(r"retired\b[^;]{0,400};\s*held\s+by", re.I | re.S)
step_out = []; steprow = {}
for sid, h in closes:
    cm = commits[h]; body = cm["body"]
    nums = re.findall(r"#(\d+)", re.sub(r"^.*?\(closes", "(closes", cm["s"]) ) if "closes" in cm["s"] else []
    closes_subj = ";".join(re.findall(r"closes #(\d+)", cm["s"], re.I))
    closes_body = ";".join(sorted(set(re.findall(r"\b[Cc]loses #(\d+)", body)) - set(closes_subj.split(";"))))
    area = sid.split("-")[0]
    bf = brief_first.get(sid)
    starts, anyc, dates = mentions(sid)
    cand = list(dates)
    if bf: cand.append(bf[0] + "T00:00:00")
    earliest = min(cand, key=lambda x: x[:19]) if cand else cm["d"]
    dd = (datetime.datetime.fromisoformat(cm["d"][:19]) - datetime.datetime.fromisoformat(earliest[:19])).total_seconds() / 86400
    k = byk.get(sid, collections.Counter()); fc = fcount.get(sid, collections.Counter())
    nret = len(retire_re.findall(body))
    step_out.append([sid, h[:8], day(cm["d"]), cm["s"], closes_subj, closes_body, area, "roadmap/briefs/%s.md" % sid if bf else "", bf[1] if bf else "", day(earliest), starts, anyc,
                     k["build"] + k["fixes"], k["build"], k["fixes"], k["brief"], k["design"],
                     fc["P0"], fc["P1"], fc["P2"], fc["P3"], fc["untagged"], round(dd, 1),
                     "yes" if "Removed with it" in body else "", "yes" if re.search(r"^Retired:", body, re.M) else "", nret])
    steprow[sid] = dict(close=cm["d"], rounds=k["build"] + k["fixes"], fc=fc)
tsv("steps.tsv", ["step_id", "close_commit", "close_date", "subject", "closes_issues_subject", "closes_issues_body_only", "area", "brief_file", "brief_bytes_freeze", "earliest_mention_date", "commits_subject_starts_with_id", "commits_subject_names_id", "review_answers_build_and_fixes", "build", "fixes", "brief_reviews", "design_reviews", "P0", "P1", "P2", "P3", "untagged", "days_mention_to_close", "has_removed_with_it", "has_retired_line", "retired_held_by_lines"], step_out)

# unattached
un = collections.Counter(); unfiles = 0; att = 0
for p in info:
    c = info[p]["c"]
    if c["kind"] != "answer": continue
    if c["key"] in sid_set: att += 1
    else: un[c["key"]] += 1; unfiles += 1
print("answers", att + unfiles, "attached", att, "unattached", unfiles)
print("top unattached", un.most_common(10))
with open(os.path.join(OUT, "unattached.tsv"), "w") as f:
    for k, n in un.most_common(): f.write(f"{k}\t{n}\n")

# ---------- weekly
def wk(d):
    y, w, _ = datetime.date.fromisoformat(day(d)).isocalendar(); return f"{y}-W{w:02d}"
d0 = datetime.date.fromisoformat("2026-10-27"); d1 = datetime.date(2026, 12, 7)
weeks = []
x = d0
while x <= d1:
    y, w, _ = x.isocalendar(); k = f"{y}-W{w:02d}"
    if k not in weeks: weeks.append(k)
    x += datetime.timedelta(days=1)
W = {k: dict(steps=0, rounds=[], kinds=collections.Counter(), pr=collections.Counter()) for k in weeks}
for sid, r in steprow.items():
    k = wk(r["close"]); W.setdefault(k, dict(steps=0, rounds=[], kinds=collections.Counter(), pr=collections.Counter())); W[k]["steps"] += 1; W[k]["rounds"].append(r["rounds"])
for p, i in info.items():
    c = i["c"]
    if c["kind"] != "answer" or not i["a"][2]: continue
    k = wk(i["a"][2]); W.setdefault(k, dict(steps=0, rounds=[], kinds=collections.Counter(), pr=collections.Counter()))
    W[k]["kinds"][c["what"]] += 1
    for t in ("P0", "P1", "P2", "P3", "untagged"): W[k]["pr"][t] += stats[p][0][t]
rows = []
for k in sorted(W):
    w = W[k]; rr = w["rounds"]
    rows.append([k, w["steps"], w["kinds"]["build"], w["kinds"]["fixes"], w["kinds"]["brief"], w["kinds"]["design"], w["kinds"]["other"],
                 statistics.median(rr) if rr else "", max(rr) if rr else "", w["pr"]["P0"], w["pr"]["P1"], w["pr"]["P2"], w["pr"]["P3"], w["pr"]["untagged"]])
tsv("rounds-weekly.tsv", ["iso_week", "steps_closed", "answers_build", "answers_fixes", "answers_brief", "answers_design", "answers_other", "median_rounds_per_closed_step", "max_rounds_per_closed_step", "P0", "P1", "P2", "P3", "untagged"], rows)


# ---------- units
ledger = open(os.path.join(E, "roadmap/LEDGER.md"), errors="replace").read().split("\n") if os.path.exists(os.path.join(E, "roadmap/LEDGER.md")) else []
SUFFIX = re.compile(r"-(brief|design|fixes|r\d+|round-?\d+)$")
def tokre(k): return re.compile(r"(?<![\w-])" + re.escape(k) + r"(?![\w-])")
closesubj = {h: commits[h]["s"] for _, h in closes}
prefixed = [(h, commits[h]["s"]) for h in reversed(order) if re.match(r"(close|roadmap):", commits[h]["s"])]  # oldest first
def fuzzy(key):
    if key in sid_set: return "", ""
    k = key
    while SUFFIX.search(k):
        k = SUFFIX.sub("", k)
        if k in sid_set: return f"suffix:{k}", k
    if len(key) < 4 or key.isdigit(): return "", ""
    t = tokre(key)
    for h, sj in closesubj.items():
        if t.search(sj): return f"close-subject:{h[:8]} {sj[:80]}", ""
    hits = [(h, sj) for h, sj in prefixed if t.search(sj)]
    c = [x for x in hits if x[1].startswith("close:")]
    if c: return f"close-prefix:{c[0][0][:8]} {c[0][1][:80]} (+{len(hits)-1} more)", ""
    if hits: return f"roadmap-prefix:{hits[0][0][:8]} {hits[0][1][:80]} (+{len(hits)-1} more)", ""
    for n, ln in enumerate(ledger, 1):
        if t.search(ln): return f"ledger:L{n} {ln.strip()[:80]}", ""
    return "", ""

# changed-line machinery
tree_cache = {}
def tree_of(h):
    if h not in tree_cache:
        tree_cache[h] = set(p for p in git("ls-tree", "-r", "--name-only", h).split("\n") if p)
    return tree_cache[h]
diff_cache = {}
HUNK = re.compile(r"^@@ -\d+(?:,\d+)? \+(\d+)(?:,(\d+))? @@")
def diff_of(a, b):
    if (a, b) not in diff_cache:
        out = git("diff", "-U0", "--no-renames", a, b)
        d = {}; cur = None
        for ln in out.split("\n"):
            if ln.startswith("+++ "):
                cur = ln[6:] if ln.startswith("+++ b/") else None
                if cur: d.setdefault(cur, [])
            elif ln.startswith("@@") and cur:
                m = HUNK.match(ln)
                if m:
                    st = int(m[1]); n = 1 if m[2] is None else int(m[2])
                    d[cur].append((st, st + max(n, 1) - 1))
        for ln in git("diff", "--name-only", "--no-renames", a, b).split("\n"):
            if ln: d.setdefault(ln, [])
        diff_cache[(a, b)] = d
    return diff_cache[(a, b)]
def resolve(path, h):
    t = tree_of(h)
    if path in t: return path
    c = [p for p in t if p.endswith("/" + path) or p == path]
    return c[0] if len(c) == 1 else None
fby = collections.defaultdict(list)
for r in rows_f: fby[r[0]].append(r)

ukeys = sorted({i["c"]["key"] for i in info.values()})
urows = []; unfuzzy = collections.Counter(); unatt_rule = collections.Counter()
tot = collections.Counter()
for key in ukeys:
    ans = [p for p in info if info[p]["c"]["key"] == key and info[p]["c"]["kind"] == "answer"]
    prm = [p for p in info if info[p]["c"]["key"] == key and info[p]["c"]["kind"] == "prompt"]
    exact = key if key in sid_set else ""
    fz, _ = fuzzy(key)
    if not exact and not fz and ans: unfuzzy[key] = len(ans)
    if not exact and fz: unatt_rule[fz.split(":")[0]] += len(ans)
    dates = sorted(info[p]["a"][2][:10] for p in ans if info[p]["a"][2])
    kc = collections.Counter(info[p]["c"]["what"] for p in ans)
    byround = {}
    for p in ans:
        c = info[p]["c"]
        if not c["hash"]: continue
        ser = "B" if c["what"] == "brief" else ("D" if c["what"] == "design" else "r")
        byround[(ser, rnd[p])] = p
    def rk(x): return (x[0], x[1])
    parts = []; commits_s = []
    for (ser, n), p in sorted(byround.items(), key=lambda kv: ({"r": 0, "B": 1, "D": 2}[kv[0][0]], kv[0][1])):
        cn = stats[p][0]
        parts.append(f"{ser}{n}:P0={cn['P0']},P1={cn['P1']},P2={cn['P2']},P3={cn['P3']}")
        commits_s.append(f"{ser}{n}:{info[p]['c']['hash']}" + ("" if info[p]["full"] else "(missing)") + (f"@{day(info[p]['rdate'])}" if info[p]["rdate"] else ""))
    maxb = max([n for (s_, n) in byround if s_ == "r"] or [0]); maxbr = max([n for (s_, n) in byround if s_ == "B"] or [0])
    rv = collections.Counter(info[p]["rv"].split()[0].lower() for p in ans if info[p]["rv"])
    # later-round proximity
    seq = [(n, byround[("r", n)]) for n in sorted(n for (s_, n) in byround if s_ == "r")]
    segs = []; sm = collections.Counter(); unk = 0
    for idx in range(1, len(seq)):
        n, p = seq[idx]; pp = seq[idx - 1][1]
        a, b = info[pp]["full"], info[p]["full"]
        if not a or not b: segs.append(f"r{n}:unknown"); unk += 1; continue
        d = diff_of(a, b); cnt = collections.Counter()
        for f in fby.get(p, []):
            if f[4] == "untagged": continue
            cl = f[5]
            if not cl or cl == ":": cnt["noline"] += 1; continue
            path, ln = cl.rsplit(":", 1); ln = int(ln)
            rp = resolve(path, b)
            if rp is None: cnt["unresolved"] += 1; continue
            if rp not in d: cnt["untouched"] += 1; continue
            dist = min((0 if lo <= ln <= hi else min(abs(ln - lo), abs(ln - hi))) for lo, hi in d[rp]) if d[rp] else 10**9
            cnt["near" if dist <= 15 else "far"] += 1
        segs.append(f"r{n}:near={cnt['near']},far={cnt['far']},untouched={cnt['untouched']},noline={cnt['noline']},unresolved={cnt['unresolved']}")
        for k_ in ("near", "far", "untouched", "noline", "unresolved"): tot[k_] += cnt[k_]; sm[k_] += cnt[k_]
    urows.append([key, exact, fz, dates[0] if dates else "", dates[-1] if dates else "", kc["brief"], kc["design"], kc["build"], kc["fixes"], kc["other"], len(prm), maxb, maxbr,
                  ";".join(parts), ";".join(commits_s), ";".join(f"{k_}:{v}" for k_, v in rv.items()),
                  ";".join(segs), sm["near"], sm["far"], sm["untouched"], sm["noline"], sm["unresolved"], unk])
tsv("units.tsv", ["key", "step_exact", "step_fuzzy", "first_answer_date", "last_answer_date", "n_brief", "n_design", "n_build", "n_fixes", "n_other", "n_prompts", "max_round_build_series", "max_round_brief_series", "findings_by_round", "reviewed_commits_in_round_order", "reviewer_guess", "later_round_findings_near_fix", "later_near", "later_far", "later_untouched", "later_noline", "later_unresolved", "later_rounds_unknown"], urows)
print("units", len(urows), "answers exact", sum(1 for r in urows if r[1] for _ in range(r[5]+r[6]+r[7]+r[8]+r[9])), "fuzzy-only answers by rule", dict(unatt_rule), "still unattached answers", sum(unfuzzy.values()), "keys", len(unfuzzy))
open(os.path.join(OUT, "unattached_after_fuzzy.tsv"), "w").write("".join(f"{k}\t{n}\n" for k, n in unfuzzy.most_common()))
print("later-round totals", dict(tot))
print("prose_only", sum(1 for r in rows_r if r[headerpos] == "yes") if False else "see below")

# ---------- reconcile
print("close commits parsed (Step: lines)", len(closes), "distinct ids", len(sid_set))
print("review files at freeze", len(files_freeze), "deleted-ever", len(deleted_reviews))
tsv("deleted_reviews.tsv", ["path", "added_commit", "added_date", "deleted_commit", "deleted_date", "deleted_in_range"], [[p, e[0][1][:8], day(e[0][2]), e[-1][1][:8], day(e[-1][2]), "yes" if e[-1][1] in inrange else "no"] for p, e in deleted_reviews])
zero = [p for p in info if info[p]["c"]["kind"] == "answer" and sum(stats[p][0].values()) == 0]
zerotag = [p for p in info if info[p]["c"]["kind"] == "answer" and sum(stats[p][0][k] for k in ("P0","P1","P2","P3")) == 0]
na = sum(1 for p in info if info[p]["c"]["kind"] == "answer")
print("answers", na, "zero findings (tagged+untagged)", len(zero), "zero tagged", len(zerotag))
open(os.path.join(OUT, "zero_findings_files.txt"), "w").write("\n".join(sorted(zero)) + "\n")
print("unparsed flagged", sum(1 for p in info if stats[p][1]))
print("brief rows", len(brief_rows), "deleted briefs", [r[0] for r in brief_rows if str(r[5]).startswith("deleted")])
print("kinds", collections.Counter((info[p]["c"]["kind"], info[p]["c"]["what"]) for p in info))
print("reviewer", collections.Counter(info[p]["rv"].split()[0].lower() if info[p]["rv"] else "" for p in info))
print("hash missing", sum(1 for p in info if info[p]["c"]["hash"] and not info[p]["full"]))
