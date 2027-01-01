import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Lines added+removed in crates/<c>/src (production source, inline test modules included) per crate, before and
after 2026-11-05 within 10c40dc2..2db7dc95 (author date). Pages served by acq web live in acquisition-cli/src/web*;
counted under 'cli-web' when the path has '/web'. python3 -I crate_churn.py -> crate_churn.txt"""
import subprocess, re, collections
E = os.environ["ACQ_REPO"]
raw = subprocess.run(["git", "-C", E, "log", "--no-renames", "--numstat", "--format=@@%aI", "10c40dc2..2db7dc95", "--", "crates"], capture_output=True, text=True).stdout
C = collections.Counter(); side = None
for l in raw.splitlines():
    if l.startswith("@@"): side = "before 11-05" if l[2:12] < "2026-11-05" else "from 11-05"; continue
    m = re.match(r"(\d+)\t(\d+)\t(crates/([^/]+)/src/(\S+))", l)
    if not m: continue
    c = m.group(4).replace("acquisition-", "")
    if c == "cli" and "/web" in "/" + m.group(5): c = "cli-web"
    C[(side, c)] += int(m.group(1)) + int(m.group(2))
out = []
for s in ("before 11-05", "from 11-05"):
    tot = sum(v for (a, _), v in C.items() if a == s)
    out.append(f"== {s}: {tot} lines")
    for (a, c), v in sorted(C.items(), key=lambda x: -x[1]):
        if a == s: out.append(f"   {c:12} {v:7} {100*v/tot:5.1f}%")
open(os.path.join(EVIDENCE, "trade/crate_churn.txt"), "w").write("\n".join(out) + "\n"); print("\n".join(out))
