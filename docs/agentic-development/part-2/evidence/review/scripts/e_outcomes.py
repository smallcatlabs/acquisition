import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""4e: reviewed against unreviewed closed steps, by what followed.
Step's files: product and test files (crates/**, not .md) touched by commits in 10c40dc2..close whose
subject names the step id as a token (as in steps.tsv). Outcomes within 7 days after the close:
 (a) rework: later commits touching any of those files whose subject matches a fault word;
 (b) any later commit touching those files;
 (c) issues opened within 7 days whose title or body names the step id or one of the files' basenames
     is NOT used (too noisy) -- only (c') issues whose body names the step id.
Hindsight steps dropped (reviews not committed). Steps closed after 2026-11-30 dropped (no 7-day window).
Also attributes commits in the 21 days before the close whose subject names an issue the step closes (#n), or the number at the end of its id.
Reviewed = at least one saved build/fix answer keyed to the step id (steps.tsv column)."""
import csv, subprocess, re, json, datetime, collections
E = os.environ["ACQ_REPO"]
S = WORK
steps = [r for r in csv.DictReader(open(f"{SHARED}/steps/steps.tsv"), delimiter="\t") if not r["step_id"].startswith("hindsight")]
log = subprocess.run(["git", "-C", E, "log", "--reverse", "--format=@@%H\t%at\t%s", "--name-only", "--no-renames", "10c40dc2..2db7dc95"], capture_output=True, text=True).stdout
commits = []
for block in log.split("@@")[1:]:
    lines = block.strip().split("\n")
    h, t, s = lines[0].split("\t", 2)
    files = [f for f in lines[1:] if f.strip()]
    commits.append((h, int(t), s, files))
idx = {c[0][:8]: i for i, c in enumerate(commits)}
FAULT = re.compile(r"\b(fix|fixes|fixed|fault|regress\w*|broke|broken|wrong|bug|race|flak\w*|hang|panic|crash|revert\w*)\b", re.I)
issues = [i for page in json.load(open(f"{SHARED}/github/raw/r_issues.json")) for i in page if "pull_request" not in i]
def code(f): return f.startswith("crates/") and not f.endswith(".md")
rows = []
for st in steps:
    if st["close_date"] > "2026-11-30": continue
    sid = st["step_id"]; tok = re.compile(r"(?<![\w-])" + re.escape(sid) + r"(?![\w-])")
    nums = [n for n in (st["closes_issues_subject"] + ";" + st["closes_issues_body_only"]).split(";") if n.strip()]
    m = re.search(r"-(\d+)$", sid)
    if m: nums.append(m.group(1))
    numtok = re.compile(r"#(" + "|".join(sorted(set(nums))) + r")\b") if nums else None
    ci = None
    for i, c in enumerate(commits):
        if c[0].startswith(st["close_commit"]): ci = i
    if ci is None: continue
    files = set()
    for c in commits[: ci + 1]:
        if c[1] >= commits[ci][1] - 21 * 86400 and (tok.search(c[2]) or (numtok and numtok.search(c[2]))): files |= {f for f in c[3] if code(f)}
    t0 = commits[ci][1]; t1 = t0 + 7 * 86400
    later = [c for c in commits[ci + 1:] if c[1] <= t1 and set(c[3]) & files]
    rework = [c for c in later if FAULT.search(c[2])]
    iss = [i for i in issues if i.get("createdAt", i.get("created_at", "")) and
           t0 <= datetime.datetime.fromisoformat((i.get("createdAt") or i.get("created_at")).replace("Z", "+00:00")).timestamp() <= t1
           and tok.search((i.get("body") or "") + " " + (i.get("title") or ""))]
    rows.append(dict(step=sid, close=st["close_date"], reviewed=int(st["review_answers_build_and_fixes"]) > 0,
                     rounds=int(st["review_answers_build_and_fixes"]), nfiles=len(files), later=len(later), rework=len(rework), issues=len(iss)))
with open(f"{EVIDENCE}/review/out_e_outcomes.tsv", "w") as f:
    f.write("step\tclose\treviewed\trounds\tcode_files\tlater_commits_7d\trework_commits_7d\tissues_naming_step_7d\n")
    for r in rows: f.write("\t".join(str(r[k]) for k in ("step","close","reviewed","rounds","nfiles","later","rework","issues")) + "\n")
for grp in (True, False):
    g = [r for r in rows if r["reviewed"]]; g = g if grp else [r for r in rows if not r["reviewed"]]
    gc = [r for r in g if r["nfiles"] > 0]
    print(f"reviewed={grp}: steps {len(g)}, with code files {len(gc)}; of those: any later commit {sum(r['later']>0 for r in gc)}, any rework commit {sum(r['rework']>0 for r in gc)} ({sum(r['rework']>0 for r in gc)/max(1,len(gc)):.0%}), rework commits per step {sum(r['rework'] for r in gc)/max(1,len(gc)):.2f}; issues naming step {sum(r['issues']>0 for r in g)}")
# size-matched: reviewed steps with 1..6 code files, against the unreviewed (all have 1..6)
g = [r for r in rows if r["reviewed"] and 1 <= r["nfiles"] <= 6]
print(f"size-matched reviewed (1-6 code files): {len(g)} steps, any rework {sum(r['rework']>0 for r in g)} ({sum(r['rework']>0 for r in g)/max(1,len(g)):.0%}), any later commit {sum(r['later']>0 for r in g)}")
