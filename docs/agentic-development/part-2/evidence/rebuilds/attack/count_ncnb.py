#!/usr/bin/env python3
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Count the existing sender code by the outside answer's stated convention.

Run: python3 -I count_ncnb.py [E]

The outside answer (outside-design/answer.md, section 2) counts "hand-written
physical Rust lines ... excluding blank and comment-only lines", splitting each
file at its test module; its own command (transcript.txt line 4689) was:
  awk 'FNR==1{t=0} /^#\\[cfg\\(test\\)\\]/{t=1} NF && $0 !~ /^[[:space:]]*\\// {n[t]++}'
i.e. a line is counted when it is non-blank and its first non-space character
is not '/'; everything from the first column-zero `#[cfg(test)]` on is test.

Rule here, per .rs file at the freeze commit (read through `git show`):
  - class: as audits/simpler-daemon-2026-12/lines.py (the project's counter):
    a file in a folder named `tests` -> test; a file under src/ -> production
    up to the first column-zero `#[cfg(test)]` (the outside answer's split,
    which is a little earlier than lines.py's when an inline cfg(test) item
    precedes the tail module), then test; any other .rs (build.rs, digest.rs)
    -> other.
  - ncnb: non-blank and the first non-space character is not '/'. Lines inside
    /* */ blocks are counted (Rust code here has almost none; see `block`).
  - phys: every physical line (the project's own unit).
Reports per group and per file. Groups are chosen to compare like with like
with the outside answer's pieces; see attack.md.
"""
import subprocess, sys, collections, re
TAIL = re.compile(r"mod [A-Za-z_][A-Za-z0-9_]* \{")

E = sys.argv[1] if len(sys.argv) > 1 else \
    os.environ["ACQ_REPO"]
REV = "2db7dc95"


def git(*a):
    return subprocess.run(("git", "-C", E) + a, capture_output=True, text=True, check=True).stdout


def files(under):
    return [p for p in git("ls-tree", "-r", "--name-only", REV, "--", under).splitlines() if p.endswith(".rs")]


def count_file(path):
    lines = git("show", f"{REV}:{path}").splitlines()
    crate = "/".join(path.split("/")[:2]) + "/"
    inside = path[len(crate):].split("/")
    out = collections.Counter()
    if "tests" in inside[:-1]:
        base = "test"
    elif inside[0] != "src":
        base = "other"
    else:
        base = "production"
    cut = len(lines)
    for i in range(len(lines) - 1):
        if lines[i] == "#[cfg(test)]" and TAIL.fullmatch(lines[i + 1]):
            cut = i
            break
    block = 0
    for i, ln in enumerate(lines):
        cls = "test" if (base == "production" and i >= cut) else base
        out[cls + "_phys"] += 1
        s = ln.strip()
        if s and not s.startswith("/"):
            out[cls + "_ncnb"] += 1
        if "/*" in s and not s.startswith("//"):
            block += 1
    out["block"] = block
    return out


def group(name, paths):
    tot = collections.Counter()
    rows = []
    for p in paths:
        c = count_file(p)
        tot.update(c)
        rows.append((p, c))
    return name, tot, rows


C = "crates/"
daemon = files(C + "acquisition-daemon/")
client = files(C + "acquisition-client/")
proto = files(C + "acquisition-protocol/")
transport = files(C + "acquisition-transport/")
store_sender = [C + "acquisition-store/src/jobs.rs", C + "acquisition-store/src/world.rs",
                C + "acquisition-store/src/world_windows.rs"]

groups = [
    group("daemon", daemon),
    group("client", client),
    group("protocol", proto),
    group("transport", transport),
    group("store: jobs.rs + world.rs + world_windows.rs", store_sender),
]
grand = collections.Counter()
print(f"at {REV}; ncnb = non-blank, not starting with '/'; phys = every line")
print(f"{'group':48} {'prod_ncnb':>9} {'prod_phys':>9} {'test_ncnb':>9} {'test_phys':>9}")
for name, tot, rows in groups:
    grand.update(tot)
    print(f"{name:48} {tot['production_ncnb']:9} {tot['production_phys']:9} {tot['test_ncnb']:9} {tot['test_phys']:9}")
three = collections.Counter()
for name, tot, rows in groups[:3]:
    three.update(tot)
print(f"{'three crates (daemon+client+protocol)':48} {three['production_ncnb']:9} {three['production_phys']:9} {three['test_ncnb']:9} {three['test_phys']:9}")
print(f"{'all five groups':48} {grand['production_ncnb']:9} {grand['production_phys']:9} {grand['test_ncnb']:9} {grand['test_phys']:9}")
print("block-comment openers seen:", grand["block"])
print()
print("per file, production ncnb (phys), sorted:")
allrows = [r for g in groups for r in g[2]]
for p, c in sorted(allrows, key=lambda r: -r[1]["production_ncnb"]):
    if c["production_phys"]:
        print(f"  {c['production_ncnb']:6} ({c['production_phys']:6})  {p}")
