#!/usr/bin/env python3
"""The build-cost yardstick of #663: what the tests cost to build, by frame.

    yardstick.py <frame> <runs> <tree> <label> [<tree> <label> ...]
    yardstick.py report        prints medians and ranges by label and frame

Each run is one JSON line appended to results.jsonl beside this file. With
more than one tree the runs alternate, a run of each in turn, so warm-up and
drift fall on every side alike. A <tree> is a clone kept for measuring,
never the tree a session edits: the edit frames change a source line and
put it back. A tree that holds a file `.yardstick-default-targets` is built
without `--all-targets`.

Frames:
  cold4   every workspace unit rebuilt with incremental off and four jobs,
          dependencies already built: the 4-core runner's frame. CPU-s is
          what cargo and its compilers used, by the kernel's accounting.
  cold    the same with cargo's default jobs.
  edit:<name>  one statement inserted in a file (EDITS), then every test
          binary rebuilt with incremental on, as the tree's profile has it;
          the insertion and its removal are each a sample.
  run     the whole suite under nextest, on a built tree.

A run is refused (rc != 0, or no unit rebuilt where one must be) rather
than recorded. Run nothing else on the machine meanwhile.
"""

import json
import os
import re
import resource
import statistics
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
RESULTS = HERE / "results.jsonl"

EDITS = {
    "store-src": "crates/acquisition-store/src/age.rs",
    "search-src": "crates/acquisition-search/src/eval.rs",
    "search-test": "crates/acquisition-search/tests/sockets.rs",
    "cli-test": "crates/acquisition-cli/tests/seat_faults.rs",
    "daemon-test": "crates/acquisition-daemon/src/daemon/tests/dispatch.rs",
    "plan-test": "crates/acquisition-plan/unit/tests/ages.rs",
}
PROBE = "    let _yardstick_probe = 1u8;"
BUILD = ["cargo", "test", "--workspace", "--all-targets", "--no-run", "--offline", "--timings"]


def kind(target):
    test = "(test)" in target
    if "build script" in target:
        return "build script"
    if test and '"test"' in target:
        return "integration test"
    if test and '"lib"' in target:
        return "lib unit tests"
    if test and '"bin"' in target:
        return "bin unit tests"
    if test:
        return "other test"
    if '"bin"' in target:
        return "bin"
    if '"example"' in target:
        return "example"
    return "lib"


def build(tree, env, jobs=None):
    """One timed build; returns wall seconds, the CPU seconds cargo and every
    compiler it started used (user and system, from the kernel's accounting),
    and the workspace units' rows. A unit's seconds are its elapsed time on
    cores it shared, so their sum is a guide to where the time goes and not
    a cost."""
    cmd = [a for a in BUILD if a != "--all-targets" or not (tree / ".yardstick-default-targets").exists()]
    cmd += ["-j", str(jobs)] if jobs else []
    target = Path(env.get("CARGO_TARGET_DIR", tree / "target"))
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    start = time.monotonic()
    done = subprocess.run(cmd, cwd=tree, env=env, capture_output=True, text=True)
    wall = time.monotonic() - start
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    cpu = (after.ru_utime + after.ru_stime) - (before.ru_utime + before.ru_stime)
    if done.returncode != 0:
        sys.exit(f"build failed in {tree}:\n{done.stderr[-3000:]}")
    html = (target / "cargo-timings" / "cargo-timing.html").read_text()
    found = re.search(r"const UNIT_DATA = (\[.*?\]);\s*\n", html, re.S)
    units = json.loads(found.group(1)) if found else []
    for old in (target / "cargo-timings").glob("cargo-timing-*.html"):
        old.unlink()
    rows = [
        {"crate": u["name"].split()[0], "target": u.get("target", "").strip(), "s": round(u["duration"], 2)}
        for u in units
        if u["name"].startswith("acquisition-")
    ]
    return wall, cpu, rows


def summary(rows):
    by_kind = {}
    for r in rows:
        k = kind(r["target"])
        by_kind[k] = round(by_kind.get(k, 0) + r["s"], 1)
    return {"units": len(rows), "unit_s": round(sum(r["s"] for r in rows), 1), "by_kind": by_kind}


def record(label, frame, tree, wall, rows=None, extra=None, cpu=None):
    head = subprocess.run(["git", "rev-parse", "--short=9", "HEAD"], cwd=tree, capture_output=True, text=True).stdout.strip()
    line = {"label": label, "frame": frame, "head": head, "wall": round(wall, 1), "load": os.getloadavg()[0]}
    if cpu is not None:
        line["cpu"] = round(cpu, 1)
    if rows is not None:
        line.update(summary(rows))
        line["rows"] = rows
    if extra:
        line.update(extra)
    with RESULTS.open("a") as out:
        out.write(json.dumps(line) + "\n")
    shown = {k: v for k, v in line.items() if k != "rows"}
    print(json.dumps(shown), flush=True)


def packages(tree):
    meta = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1", "--offline"],
        cwd=tree, capture_output=True, text=True, check=True,
    )
    return [p["name"] for p in json.loads(meta.stdout)["packages"]]


def cold(pairs, runs, jobs):
    envs = {}
    for tree, _ in pairs:
        envs[tree] = dict(os.environ, CARGO_INCREMENTAL="0", CARGO_TARGET_DIR=str(tree / "target-cold"))
        build(tree, envs[tree])  # dependencies, and a first workspace build that is not recorded
    for _ in range(runs):
        for tree, label in pairs:
            names = packages(tree)
            clean = ["cargo", "clean", "--offline"]
            for n in names:
                clean += ["-p", n]
            subprocess.run(clean, cwd=tree, env=envs[tree], capture_output=True, check=True)
            wall, cpu, rows = build(tree, envs[tree], jobs)
            if len(rows) < len(names):
                sys.exit(f"cold: {len(rows)} workspace units rebuilt, fewer than the {len(names)} packages")
            record(label, f"cold{jobs}" if jobs else "cold", tree, wall, rows, cpu=cpu)


def toggle(path):
    lines = path.read_text().split("\n")
    if PROBE in lines:
        lines.remove(PROBE)
        way = "remove"
    else:
        # a whole statement at a function's first level, so the probe is one too
        at = next(
            n for n, line in enumerate(lines)
            if line.startswith("    let ") and line.rstrip().endswith(";") and line.count("(") == line.count(")")
        )
        lines.insert(at + 1, PROBE)
        way = "insert"
    path.write_text("\n".join(lines))
    return way


def edit(pairs, name, runs):
    env = dict(os.environ)
    for tree, _ in pairs:
        build(tree, env)  # up to date, and incremental warm, before the first sample
        toggle(tree / EDITS[name])  # one unrecorded edit, so no sample is the first after another file's
        build(tree, env)
    for _ in range(runs):
        for tree, label in pairs:
            way = toggle(tree / EDITS[name])
            wall, cpu, rows = build(tree, env)
            if not rows:
                sys.exit(f"edit:{name}: nothing was rebuilt after the {way}")
            record(label, f"edit:{name}", tree, wall, rows, {"way": way}, cpu=cpu)
    for tree, _ in pairs:
        path = tree / EDITS[name]
        if PROBE in path.read_text().split("\n"):
            toggle(path)
            build(tree, env)


def run(pairs, runs):
    env = dict(os.environ)
    for tree, _ in pairs:
        build(tree, env)
    for _ in range(runs):
        for tree, label in pairs:
            start = time.monotonic()
            done = subprocess.run(
                ["cargo", "nextest", "run", "--workspace", "--all-targets", "--offline", "--no-fail-fast"],
                cwd=tree, env=env, capture_output=True, text=True,
            )
            wall = time.monotonic() - start
            said = re.search(r"Summary \[\s*([\d.]+)s\]\s+(\d+) tests run: (\d+) passed(.*)", done.stderr)
            if not said:
                sys.exit(f"run: no summary:\n{done.stderr[-2000:]}")
            times = {}
            for m in re.finditer(r"PASS \[\s*([\d.]+)s\] \(\s*\d+/\d+\) (\S+) (\S.*)", done.stderr):
                times[m.group(2)] = round(times.get(m.group(2), 0) + float(m.group(1)), 1)
            unpassed = sorted(set(re.findall(r"^\s+(?:FAIL|TIMEOUT|SIGABRT|SIGKILL|LEAK)\s+\[[^\]]*\]\s+(?:\([^)]*\)\s+)?(\S+ \S+)", done.stderr, re.M)))
            record(label, "run", tree, wall, None, {
                "summary_s": float(said.group(1)), "tests": int(said.group(2)),
                "passed": int(said.group(3)), "rest": said.group(4).strip(), "rc": done.returncode,
                "test_s": round(sum(times.values()), 1), "by_binary": times, "unpassed": unpassed,
            })


def report():
    groups = {}
    for line in RESULTS.read_text().splitlines():
        r = json.loads(line)
        groups.setdefault((r["frame"], r["label"]), []).append(r)
    print(f"{'frame':18s} {'label':14s} {'n':>2s} {'wall median':>11s} {'range':>13s} {'cpu median':>10s} {'range':>13s} {'units':>5s}")
    for (frame, label), rs in sorted(groups.items()):
        walls = [r["wall"] for r in rs]
        cpus = [r["cpu"] for r in rs if "cpu" in r]
        cpu = f"{statistics.median(cpus):10.1f} {min(cpus):6.1f}-{max(cpus):<6.1f}" if cpus else " " * 24
        units = rs[-1].get("units", "")
        print(f"{frame:18s} {label:14s} {len(rs):2d} {statistics.median(walls):11.1f} {min(walls):6.1f}-{max(walls):<6.1f} {cpu} {units!s:>5s}")
        if frame == "run":
            print(" " * 34 + "; ".join(f"{r['passed']}/{r['tests']} {r['rest']}" for r in rs))


def main():
    if sys.argv[1:] == ["report"]:
        return report()
    frame, runs = sys.argv[1], int(sys.argv[2])
    rest = sys.argv[3:]
    pairs = [(Path(rest[i]).resolve(), rest[i + 1]) for i in range(0, len(rest), 2)]
    if frame == "cold4":
        cold(pairs, runs, 4)
    elif frame == "cold":
        cold(pairs, runs, None)
    elif frame.startswith("edit:"):
        edit(pairs, frame.split(":", 1)[1], runs)
    elif frame == "run":
        run(pairs, runs)
    else:
        sys.exit(f"no frame {frame}")


if __name__ == "__main__":
    main()
