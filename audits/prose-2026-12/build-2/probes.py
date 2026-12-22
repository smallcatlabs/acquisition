"""probes.py PROBE-FILE NEXTEST-LOG — each hidden probe's verdict, one line a probe.

The probes' names are read from the probe file (`fn zz559_...`), and each
one's verdict from the runner's lines of the log (`PASS [ 1.2s] crate::bin
module::name`). PASS is a pass. A probe the log gives any other verdict
(FAIL, TIMEOUT, a signal) is FAIL. A probe the log never names is
NOCOMPILE: the test binary was not built, which counts as a failure and is
said apart, since it may be the probe's fault and not the tree's.
"""
import re, sys

names = re.findall(r"^fn (zz559_\w+)\(", open(sys.argv[1], encoding="utf-8").read(), re.M)
log = open(sys.argv[2], encoding="utf-8", errors="replace").read()
seen = {}
for verdict, name in re.findall(r"^\s*([A-Z][A-Z:+ 0-9-]*?)\s+\[[^\]]*\]\s+\S+\s+(?:\S+::)?(zz559_\w+)\s*$", log, re.M):
    verdict = verdict.split()[-1]
    if seen.get(name) != "FAIL":
        seen[name] = "PASS" if verdict == "PASS" else "FAIL"
for name in names:
    print(f"{name}\t{seen.get(name, 'NOCOMPILE')}")
