#!/usr/bin/env python3
"""The readings of audits/apply-memory-2026-12 (roadmap/briefs/apply-memory.md), from its memory/ files alone.

    readings.py

For each run, from `memory/<run>.json` (the report `memory-run.py` wrote),
`memory/<run>.tsv` (its samples, one a second, joined to the children
landed) and `memory/<run>.end.tsv` (every sample, four a second, from a
minute before the last child landed to the run's end, timed from the
submit, with the children landed at each):

- the table's columns: idle, the sampled peak, `vm_hwm_kb`, a minute after
  the parent's end, and growth a child (the sampled peak less idle, over
  the children), as the issue's table reads them;
- growth per landed child: a least-squares line of resident memory on the
  children landed, over the one-a-second samples with at least one child
  landed and not all;
- the high-water mark through the apply: `VmHWM` at the last sample before
  the last child landed (the parent ends after its last child, within the
  same second by its row);
- every sample from a second before the last child landed on at which the
  resident memory or the high-water mark changed, timed from the last
  child's landing, and, for a run whose first status call was held back,
  when that call was made.
"""

import json
import os

HERE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "memory")
RUNS = ["300", "1000", "3000", "1000-as-100-applies", "1000-status-held-30s"]


def rows(path):
    lines = open(path).read().splitlines()[1:]
    return [[float(c) for c in line.split("\t")] for line in lines]


def main():
    for run in RUNS:
        report = json.load(open(os.path.join(HERE, f"{run}.json")))
        children = report["children"]
        joined = rows(os.path.join(HERE, f"{run}.tsv"))
        fine = rows(os.path.join(HERE, f"{run}.end.tsv"))
        xs = [r[3] for r in joined if 0 < r[3] < children]
        ys = [r[1] for r in joined if 0 < r[3] < children]
        mx, my = sum(xs) / len(xs), sum(ys) / len(ys)
        slope = sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sum((x - mx) ** 2 for x in xs)
        before = [r for r in fine if r[5] < children]
        after = [r for r in fine if r[5] >= children]
        last_landed = (before[-1][0] + after[0][0]) / 2
        print(f"## {run}")
        print(
            f"idle {report['idle_rss_kb']}  peak {report['peak_rss_kb']}  vm_hwm {report['vm_hwm_kb']}  "
            f"a minute after {report['a_minute_after_rss_kb']}  growth a child "
            f"{(report['peak_rss_kb'] - report['idle_rss_kb']) / children:.2f}"
        )
        print(f"growth per landed child, fitted: {slope:.2f} kB over {len(xs)} samples")
        print(f"high-water mark through the apply: {int(before[-1][4])} (sample at {before[-1][0]:.2f} s)")
        print(f"the last child landed between {before[-1][0]:.2f} and {after[0][0]:.2f} s")
        prev = before[-1]
        print(f"  {before[-1][0] - last_landed:+7.2f} s  rss {int(prev[1])}  hwm {int(prev[4])}")
        for r in after:
            if r[1] != prev[1] or r[4] != prev[4]:
                print(f"  {r[0] - last_landed:+7.2f} s  rss {int(r[1])}  hwm {int(r[4])}")
            prev = r
        if "first_status_at_seconds" in report:
            print(f"first status call: {report['first_status_at_seconds'] - last_landed:+.2f} s")
        print()


if __name__ == "__main__":
    main()
