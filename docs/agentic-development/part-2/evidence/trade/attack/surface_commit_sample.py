import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Draw a seeded sample of the case's 'commits changing what a user reads' (its surface_weekly.py rule), 6 per ISO
week W44..W49, and print subject + the surface paths touched, for a hand class: does a player or an agent meet a
difference (new/changed behaviour or words they would notice) or not (refactor, test move, a golden re-rendered
for an internal change, governance)? Run: python3 -I surface_commit_sample.py [E] > surface_commit_sample.txt"""
import subprocess, sys, re, random, datetime as dt
E = sys.argv[1] if len(sys.argv) > 1 else os.environ["ACQ_REPO"]
log = subprocess.run(["git", "-C", E, "log", "--format=@@%h%x01%cI%x01%s", "--name-only", "10c40dc2..2db7dc95"], capture_output=True, text=True).stdout
RX = re.compile(r"^(CLI-REFERENCE\.md|MCP-REFERENCE\.md|README\.md)$|/tests/goldens/|^crates/.*\.(html|js|css)$")
by = {}; cur = None
for line in log.splitlines():
    if line.startswith("@@"):
        h, d, s = line[2:].split("\x01", 2)
        t = dt.datetime.fromisoformat(d).astimezone(dt.timezone.utc); y, w, _ = t.isocalendar()
        cur = [h, f"{y}-W{w:02d}", s, []]; by.setdefault(cur[1], [])
        by[cur[1]].append(cur)
    elif line.strip() and cur: cur[3].append(line.strip())
rng = random.Random(6)
for w in ["2026-W44", "2026-W45", "2026-W46", "2026-W47", "2026-W48", "2026-W49"]:
    pool = [c for c in by.get(w, []) if any(RX.search(f) for f in c[3])]
    for c in rng.sample(pool, min(6, len(pool))):
        print(f"{w}\t{c[0]}\t{c[2][:110]}\t{' '.join(f for f in c[3] if RX.search(f))[:160]}")
