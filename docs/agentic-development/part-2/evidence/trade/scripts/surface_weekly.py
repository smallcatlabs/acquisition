# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Per ISO week (committer date, UTC): owner clock hours by repository (transcripts weekly.tsv owner_hours), and
two proxies for 'something a player or an agent would meet':
 Rust: commits in 10c40dc2..2db7dc95 that change a user-facing surface: CLI-REFERENCE.md, MCP-REFERENCE.md, README.md,
       a golden under crates/*/tests/goldens/ (rendered output text), or a page asset (.html/.js/.css under crates/).
       Also steps closed (steps.tsv, by close date's ISO week) and releases (none in the range).
 C++:  merged pull requests by the owner's login whose title starts 'feat' or 'fix' (conventional prefix), against all
       merged PRs by that login; releases published (qt-weekly.tsv).
Flaws: a golden or a help line can change for a rewording nobody would notice, or a refactor that moves a test; a
C++ 'fix' can be CI-only; neither proxy weighs size. python3 -I surface_weekly.py -> surface_weekly.tsv"""
import subprocess, csv, datetime as dt, re
S = WORK; E = os.environ["ACQ_REPO"]
def wk(t):
    y, w, _ = t.isocalendar(); return f"{y}-W{w:02d}"
log = subprocess.run(["git", "-C", E, "log", "--format=@@%cI", "--name-only", "10c40dc2..2db7dc95"], capture_output=True, text=True).stdout
rust = {}; cur = None; files = []
def flush():
    if cur is None: return
    d = rust.setdefault(cur, [0, 0]); d[0] += 1
    if any(re.search(r"^(CLI-REFERENCE\.md|MCP-REFERENCE\.md|README\.md)$|/tests/goldens/|^crates/.*\.(html|js|css)$", f) for f in files): d[1] += 1
for line in log.splitlines():
    if line.startswith("@@"):
        flush(); cur = wk(dt.datetime.fromisoformat(line[2:]).astimezone(dt.timezone.utc)); files = []
    elif line.strip(): files.append(line.strip())
flush()
steps = {}
for r in csv.DictReader(open(SHARED + "/steps/steps.tsv"), delimiter="\t"):
    k = wk(dt.date.fromisoformat(r["close_date"])); steps[k] = steps.get(k, 0) + 1
qt = {}
for r in csv.DictReader(open(SHARED + "/github/qt-prs.tsv"), delimiter="\t"):
    if r["state"] != "merged" or r["author"] != "gerwaric": continue
    k = wk(dt.datetime.fromisoformat(r["merged_at"].replace("Z", "+00:00")))
    d = qt.setdefault(k, [0, 0]); d[0] += 1
    if re.match(r"(?i)(feat|fix)\b", r["title"]): d[1] += 1
rel = {r["week_iso_utc"]: r["releases_published"] for r in csv.DictReader(open(SHARED + "/github/qt-weekly.tsv"), delimiter="\t")}
oh = {}
for r in csv.DictReader(open(os.environ["ACQ_TRANSCRIPTS"] + "/weekly.tsv"), delimiter="\t"):
    oh[(r["week"], r["repository"])] = r["owner_hours"]
out = open(EVIDENCE + "/trade/surface_weekly.tsv", "w")
out.write("week\trust_owner_h\trust_commits\trust_surface_commits\trust_steps_closed\trust_surface_per_owner_h\tcpp_owner_h\tcpp_prs_merged\tcpp_feat_fix_prs\tcpp_releases\tcpp_feat_fix_per_owner_h\n")
for w in ["2026-W44", "2026-W45", "2026-W46", "2026-W47", "2026-W48", "2026-W49"]:
    rh = float(oh.get((w, "rust"), 0) or 0); ch = float(oh.get((w, "cpp"), 0) or 0)
    rc = rust.get(w, [0, 0]); q = qt.get(w, [0, 0])
    out.write("\t".join(map(str, [w, rh, rc[0], rc[1], steps.get(w, 0), round(rc[1] / rh, 2) if rh else "", ch, q[0], q[1], rel.get(w, 0), round(q[1] / ch, 2) if ch else ""])) + "\n")
out.close(); print(open(EVIDENCE + "/trade/surface_weekly.tsv").read())
