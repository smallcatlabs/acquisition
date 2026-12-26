import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""A crude proxy for 'how hard is this crate to change': review findings that cite a file in the crate,
per 1,000 lines changed in that crate's src/ (tests and src alike), over 10c40dc2..2db7dc95.

Run: python3 -I ease_proxy.py   (reads $E read-only through git -C, and $S/evidence/steps/findings.tsv)

Rules:
- lines changed: added + removed from `git log --numstat --no-renames 10c40dc2..2db7dc95 -- crates/<c>/src`,
  every commit, merges excluded by git's default numstat (merges show no numstat without -m).
- findings: rows of findings.tsv whose priority is P0..P3 and whose cited_path_line starts with
  crates/<c>/ (after the table's own prefix stripping). Findings with no path are not attributed (most).
What it gets wrong: a finding cites one path though it may concern several; most findings cite none;
review intensity differs by crate (the daemon is reviewed under more rulings), so a higher rate may
mean more scrutiny rather than harder code. It is a lead, not a measure of ease.
"""
import collections, csv, subprocess

E = os.environ["ACQ_REPO"]
S = WORK
out = subprocess.run(["git", "-C", E, "log", "--numstat", "--no-renames", "--format=", "10c40dc2..2db7dc95", "--", "crates"],
                     capture_output=True, text=True, check=True).stdout
churn = collections.Counter()
for line in out.splitlines():
    p = line.split("\t")
    if len(p) != 3 or p[0] == "-":
        continue
    parts = p[2].split("/")
    if len(parts) > 2 and parts[0] == "crates" and parts[2] == "src":
        churn[parts[1]] += int(p[0]) + int(p[1])
f = collections.Counter()
for r in csv.DictReader(open(SHARED + "/steps/findings.tsv"), delimiter="\t"):
    if r["priority"] not in ("P0", "P1", "P2", "P3"):
        continue
    c = r["cited_path_line"]
    if c.startswith("crates/"):
        f[c.split("/")[1]] += 1
print("crate\tlines_changed_src\tfindings_citing\tper_1000")
for c, n in churn.most_common():
    print(f"{c}\t{n}\t{f[c]}\t{1000 * f[c] / n:.2f}")
tot_c = sum(churn.values()); tot_f = sum(f[c] for c in churn)
print(f"all\t{tot_c}\t{tot_f}\t{1000 * tot_f / tot_c:.2f}")
