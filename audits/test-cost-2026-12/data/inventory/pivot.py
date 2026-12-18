"""Pivot the judged inventory: what the tests protect, hold still and cost.

Joins `tests.csv` (one row per test, from `inventory.py`) with
`judged.csv` (six buckets a reader gave each test, under `rubric.md`)
on file, line and name, and prints the tables of
`reports/inventory-buckets.md`: tests, lines and seconds per bucket
value, the largest combined cells, the per-crate shares, and how far
the second reading (`second-reading.csv`) agrees with the first.

    python3 -I audits/test-cost-2026-12/data/inventory/pivot.py
"""

import collections
import csv
import pathlib

HERE = pathlib.Path(__file__).parent
BUCKETS = ["protects", "holds_still", "oracle", "path", "origin", "overlap"]


def load(name):
    with open(HERE / name, newline="") as f:
        return list(csv.DictReader(f))


def key(row):
    return (row["file"], row["line"], row["name"])


def main():
    judged = {key(r): r for r in load("judged.csv")}
    rows = []
    for r in load("tests.csv"):
        j = judged[key(r)]
        r.update({c: j[c].strip() for c in BUCKETS + ["sure"]})
        r["lines"] = int(r["lines"])
        r["seconds"] = float(r["seconds"] or 0)
        rows.append(r)
    n = len(rows)
    lines = sum(r["lines"] for r in rows)
    secs = sum(r["seconds"] for r in rows)
    print(f"{n} tests, {lines} lines, {secs:.0f} s")

    for c in BUCKETS + ["sure"]:
        d = collections.defaultdict(lambda: [0, 0, 0.0])
        for r in rows:
            x = d[r[c]]
            x[0] += 1
            x[1] += r["lines"]
            x[2] += r["seconds"]
        print(f"\n{c}")
        for k, (t, l, s) in sorted(d.items(), key=lambda kv: -kv[1][1]):
            print(
                f"  {k:20s} {t:5d} {t / n:4.0%}  lines {l:6d} {l / lines:4.0%}"
                f"  seconds {s:4.0f} {s / secs:4.0%}"
            )

    cells = collections.defaultdict(lambda: [0, 0, 0.0, collections.Counter()])
    for r in rows:
        x = cells[(r["protects"], r["holds_still"], r["oracle"], r["path"])]
        x[0] += 1
        x[1] += r["lines"]
        x[2] += r["seconds"]
        x[3][r["crate"]] += r["lines"]
    print(f"\nthe largest of {len(cells)} cells (protects / holds / oracle / path)")
    for k, (t, l, s, by) in sorted(cells.items(), key=lambda kv: -kv[1][1])[:20]:
        top = ", ".join(f"{a} {b}" for a, b in by.most_common(3))
        print(f"  {' / '.join(k):56s} {t:4d} {l:6d} {l / lines:4.0%} {s:4.0f} s | {top}")

    per = collections.defaultdict(collections.Counter)
    for r in rows:
        c = per[r["crate"]]
        c["lines"] += r["lines"]
        for name, hit in [
            ("right-answer", r["protects"] == "right-answer"),
            ("invariants", r["protects"] in ("ggg", "secrets-and-data")),
            ("inside", r["holds_still"] == "inside"),
            ("exact-text", r["holds_still"] == "exact-text"),
            ("forced", r["path"] == "forced"),
            ("typed", r["oracle"] == "typed"),
            ("ruling", r["origin"] == "ruling"),
            ("fault", r["origin"] == "fault"),
        ]:
            if hit:
                c[name] += r["lines"]
    print("\nshare of each crate's test lines")
    names = ["right-answer", "invariants", "inside", "exact-text", "forced", "typed", "ruling", "fault"]
    print("  " + " " * 10 + "".join(f"{x:>13s}" for x in ["lines"] + names))
    for k, c in sorted(per.items(), key=lambda kv: -kv[1]["lines"]):
        print(f"  {k:10s}{c['lines']:13d}" + "".join(f"{c[x] / c['lines']:13.0%}" for x in names))

    second = load("second-reading.csv")
    m = len(second)
    print(f"\nthe second reading, {m} tests")
    for c in BUCKETS:
        a = collections.Counter()
        b = collections.Counter()
        same = 0
        for r in second:
            x, y = judged[key(r)][c].strip(), r[c].strip()
            a[x] += 1
            b[y] += 1
            same += x == y
        chance = sum(a[k] * b[k] for k in a) / m / m
        kappa = (same / m - chance) / (1 - chance)
        print(f"  {c:12s} agree {same:3d} of {m} = {same / m:4.0%}, kappa {kappa:.2f}")


if __name__ == "__main__":
    main()
