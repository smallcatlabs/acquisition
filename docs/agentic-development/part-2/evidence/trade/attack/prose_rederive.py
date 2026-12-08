import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Breaker's re-derivation of 'tree prose per product line' and 'all prose per product line', by a route
independent of weekly_bytes.tsv / commits.tsv.

Per commit in 10c40dc2..2db7dc95, from `git log -p --no-renames -U0` (author date as written, ISO week):
 - gross bytes of '+' and '-' lines per path class (classifier: evidence/git/pathclass.py, reused, not re-written);
 - product+test lines added and removed, and a MOVE-ROBUST count: lines whose stripped text appears among both
   the commit's added and removed product/test lines (multiset intersection) are treated as moved and dropped
   from both sides (blank lines and lines of <= 3 chars never count as moved);
 - commit message bytes (%B).
Issues: body bytes of issues created in the week (issues.tsv) and comment bytes (raw/r_comments.json), as the case.
Outputs prose_rederive.tsv. Run: python3 -I prose_rederive.py [E]
Flaws: the move rule misses moved-and-edited lines and can count coincidentally equal lines (e.g. '}' is excluded
by the length rule, but 'Ok(())' is not); gross '+' bytes count a rewrite of a paragraph in full."""
import sys, subprocess, collections, csv, json, datetime as dt
sys.path.insert(0, os.path.join(SHARED, "git"))
import pathclass
S = WORK
E = sys.argv[1] if len(sys.argv) > 1 else os.environ["ACQ_REPO"]
OUT = EVIDENCE + "/trade/attack/prose_rederive.tsv"
TREE = ("briefs", "reviews", "rulings", "entry", "road", "records")
p = subprocess.Popen(["git", "-C", E, "log", "--reverse", "-p", "--no-renames", "-U0", "--no-color",
                      "--format=@@COMMIT@@%H%x01%aI%x01%B%x02", "10c40dc2..2db7dc95"], stdout=subprocess.PIPE)
W = collections.defaultdict(lambda: collections.Counter())
def wk(d):
    y, w, _ = dt.date.fromisoformat(d[:10]).isocalendar(); return f"{y}-W{w:02d}"
cur = None
def flush(c):
    if not c: return
    w = c["w"]; d = W[w]
    inter = c["padd"] & c["prem"]; moved = sum(inter.values())
    d["prod_add"] += c["pa"]; d["prod_rem"] += c["pr"]; d["prod_moved_pairs"] += moved
    d["msg_bytes"] += c["msg"]; d["commits"] += 1
    for k, v in c["b"].items(): d[k] += v
buf = b""; state = None; cls = None
for raw in p.stdout:
    if raw.startswith(b"@@COMMIT@@"):
        flush(cur)
        rest = raw[10:]
        h, d, msgstart = rest.split(b"\x01", 2)
        msg = msgstart
        while b"\x02" not in msg:
            msg += p.stdout.readline()
        body = msg.split(b"\x02")[0]
        cur = dict(w=wk(d.decode()), msg=len(body), padd=collections.Counter(), prem=collections.Counter(), pa=0, pr=0, b=collections.Counter())
        continue
    if cur is None: continue
    if raw.startswith(b"diff --git "):
        path = raw.decode(errors="replace").split(" b/", 1)[-1].strip(); cls = pathclass.classify(path); continue
    if raw.startswith(b"+++") or raw.startswith(b"---"): continue
    if raw.startswith(b"+") or raw.startswith(b"-"):
        sign = raw[:1]; line = raw[1:]
        cur["b"][("add_" if sign == b"+" else "rem_") + cls] += len(line)
        if cls in ("product", "tests"):
            t = line.strip()
            if sign == b"+": cur["pa"] += 1
            else: cur["pr"] += 1
            if len(t) > 3:
                (cur["padd"] if sign == b"+" else cur["prem"])[t] += 1
flush(cur)
def wk2(s):
    t = dt.datetime.fromisoformat(s.replace("Z", "+00:00")); y, w, _ = t.isocalendar(); return f"{y}-W{w:02d}"
iss = collections.Counter(); com = collections.Counter()
for r in csv.DictReader(open(SHARED + "/github/issues.tsv"), delimiter="\t"):
    if r["created_at"] >= "2026-10-27": iss[wk2(r["created_at"])] += int(r["body_bytes"] or 0)
for c in [x for page in json.load(open(SHARED + "/github/raw/r_comments.json")) for x in (page if isinstance(page, list) else [page])]:
    if c.get("created_at", "") >= "2026-10-27": com[wk2(c["created_at"])] += len((c.get("body") or "").encode())
cols = ["week", "commits", "prod_lines_chg", "prod_lines_moved", "prod_lines_chg_nomove", "tree_gross_add_kB", "tree_net_kB",
        "briefs_add_kB", "reviews_add_kB", "rulings_entry_add_kB", "msg_kB", "issue_body_kB", "issue_comment_kB",
        "tree_gross_B_per_line", "tree_gross_B_per_line_nomove", "all_gross_B_per_line", "all_gross_B_per_line_nomove",
        "msg_B_per_line_nomove", "reread_B_per_line_nomove"]
o = open(OUT, "w"); o.write("\t".join(cols) + "\n")
for w in sorted(W):
    d = W[w]; chg = d["prod_add"] + d["prod_rem"]; mv = 2 * d["prod_moved_pairs"]; nm = chg - mv
    tg = sum(d["add_" + c] for c in TREE); tn = sum(d["add_" + c] - d["rem_" + c] for c in TREE)
    allg = tg + d["msg_bytes"] + iss[w] + com[w]
    reread = sum(d["add_" + c] for c in ("rulings", "entry"))
    o.write("\t".join(map(str, [w, d["commits"], chg, mv, nm, round(tg / 1e3), round(tn / 1e3), round(d["add_briefs"] / 1e3),
        round(d["add_reviews"] / 1e3), round(reread / 1e3), round(d["msg_bytes"] / 1e3), round(iss[w] / 1e3), round(com[w] / 1e3),
        round(tg / chg, 1), round(tg / nm, 1), round(allg / chg, 1), round(allg / nm, 1), round(d["msg_bytes"] / nm, 1), round(reread / nm, 2)])) + "\n")
o.close(); print(open(OUT).read())
