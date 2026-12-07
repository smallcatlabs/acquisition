#!/usr/bin/env python3
"""Per-week commit-message and touched-path stats, Rust project only."""
import subprocess, datetime, statistics, collections, re, os, sys
REPO = "."  # run from the tree's root
OUT = "out"  # a scratch directory outside the tree
SPIKE = "spikes/rust-playground/"
raw = subprocess.run(["git", "-C", REPO, "log", "--no-merges", "--since=2026-08-10", "main",
                      "--format=%x1e%H%x1f%ad%x1f%s%x1f%b%x1f", "--date=short", "--name-only"],
                     capture_output=True, text=True, check=True).stdout
TRAILER = re.compile(r"^(Co-Authored-By|Co-authored-by|Assisted-by|Signed-off-by):", re.I)
PROSE_PREFIX = {"docs", "briefs", "brief", "reviews", "review", "road", "roadmap", "decisions", "registry",
                "audits", "audit", "process", "governance", "history", "ledger", "agents", "skills",
                "skill", "close", "glossary", "readme", "notes", "research", "run-ledger", "seat-ledger"}
weeks = collections.defaultdict(list)
prefixes = collections.Counter()
allrows = []
for rec in raw.split("\x1e")[1:]:
    h, d, subj, body, files = rec.split("\x1f")
    files = [f for f in files.strip().split("\n") if f]
    rust = [f for f in files if f.startswith(SPIKE) or f.startswith("docs/design/network-ground-truth") or f.startswith("docs/design/trade-ground-truth")]
    if d < "2026-10-12" and not rust:
        continue  # C++ app commit before the root swap
    rel = [f[len(SPIKE):] if f.startswith(SPIKE) else f for f in (rust if d < "2026-10-12" else files)]
    bl = [l for l in body.strip().split("\n") if not TRAILER.match(l.strip())]
    blen = len("\n".join(bl).strip().encode())
    touches_crates = any(f.startswith("crates/") for f in rel)
    touches_rs = any(f.endswith(".rs") for f in rel)
    touches_tools = any(f.startswith(("tools/", ".githooks/", ".github/")) for f in rel)
    prose_only = bool(rel) and all(f.endswith(".md") or f.startswith(("roadmap/", "audits/", "decisions/", "docs/")) for f in rel) and not touches_crates and not touches_tools
    pre = subj.split(":")[0].strip().lower() if ":" in subj else ""
    pre1 = pre.split("(")[0].split()[0] if pre else ""
    prefixes[pre1] += 1
    dt = datetime.date.fromisoformat(d)
    wk = dt - datetime.timedelta(days=dt.weekday())
    row = dict(hash=h[:8], date=d, week=str(wk), blen=blen, crates=touches_crates, rs=touches_rs, tools=touches_tools,
               prose_only=prose_only, prose_prefix=pre1 in PROSE_PREFIX or pre1.startswith("roadmap"), prefix=pre1, nfiles=len(rel), subj=subj)
    weeks[str(wk)].append(row); allrows.append(row)

def pct(xs, q):
    xs = sorted(xs); return xs[min(len(xs) - 1, int(q * len(xs)))] if xs else 0
with open(os.path.join(OUT, "commits_weekly.tsv"), "w") as f:
    f.write("week\tcommits\tbody_median\tbody_p90\tbody_total_kb\tshare_prose_only\tshare_prose_prefix\tshare_crates\tshare_rs\tshare_tools\n")
    for wk in sorted(weeks):
        r = weeks[wk]; n = len(r); bl = [x["blen"] for x in r]
        f.write(f"{wk}\t{n}\t{int(statistics.median(bl))}\t{pct(bl,0.9)}\t{sum(bl)//1024}\t"
                f"{sum(x['prose_only'] for x in r)/n:.2f}\t{sum(x['prose_prefix'] for x in r)/n:.2f}\t"
                f"{sum(x['crates'] for x in r)/n:.2f}\t{sum(x['rs'] for x in r)/n:.2f}\t{sum(x['tools'] for x in r)/n:.2f}\n")
with open(os.path.join(OUT, "commits_all.tsv"), "w") as f:
    keys = list(allrows[0].keys()); f.write("\t".join(keys) + "\n")
    for r in allrows: f.write("\t".join(str(r[k]).replace("\t", " ") for k in keys) + "\n")
print(prefixes.most_common(40))
