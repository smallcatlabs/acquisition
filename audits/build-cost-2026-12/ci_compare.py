import re, sys, collections
def load(path):
    d = {}
    pat = re.compile(r'(PASS|FAIL|SLOW|LEAK|FLAKY)\s+\[\s*([\d.]+)s\]\s+(?:\(\s*\d+/\d+\)\s+)?(\S+)\s+(\S.*)$')
    for line in open(path, errors='replace'):
        line = re.sub(r'\x1b\[[0-9;]*m', '', line.rstrip())
        m = pat.search(line)
        if m and m.group(1) == 'PASS':
            d[(m.group(3), m.group(4).strip())] = float(m.group(2))
    return d
lin = load(sys.argv[1]); win = load(sys.argv[2])
print(f"linux: {len(lin)} tests, {sum(lin.values()):.0f} test-s; windows: {len(win)} tests, {sum(win.values()):.0f} test-s")
both = set(lin) & set(win)
print(f"in both: {len(both)}; linux-only {len(set(lin)-both)}; windows-only {len(set(win)-both)}")
by = collections.defaultdict(lambda: [0, 0.0, 0.0])
for k in both:
    b = by[k[0]]; b[0] += 1; b[1] += lin[k]; b[2] += win[k]
print(f"{'binary':42s} {'n':>5s} {'linux s':>8s} {'win s':>8s} {'x':>5s} {'extra':>7s}")
for name, (n, l, w) in sorted(by.items(), key=lambda x: -(x[1][2] - x[1][1])):
    print(f"{name:42s} {n:5d} {l:8.1f} {w:8.1f} {w/max(l,0.01):5.1f} {w-l:7.1f}")
print("\ntop 25 tests by extra seconds on windows:")
for k in sorted(both, key=lambda k: -(win[k] - lin[k]))[:25]:
    print(f"  {lin[k]:6.1f} -> {win[k]:6.1f}  {k[0]} {k[1][:90]}")
# distribution of small tests
small = [k for k in both if lin[k] < 0.5]
print(f"\ntests under 0.5 s on linux: {len(small)}; their sum linux {sum(lin[k] for k in small):.0f} s, windows {sum(win[k] for k in small):.0f} s")
