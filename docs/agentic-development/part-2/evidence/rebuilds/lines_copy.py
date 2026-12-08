import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
# Copy of audits/simpler-daemon-2026-12/lines.py at 2db7dc95, changed only to run git -C on the read-only checkout.
#!/usr/bin/env python3
"""The one counter of audits/simpler-daemon-2026-12 (roadmap/briefs/simpler-daemon-0.md).

A production line, by the definition of roadmap/briefs/hindsight-4-design.md
("lines outside a test folder and before a file's own test module"), read
here as: a line of a `.rs` file under `<crate>/src/`, in no folder named
`tests`, before the file's tail test module. The tail module opens where a
`#[cfg(test)]` at column zero is followed by `mod <name> {`, the shape
`tools/arch-check.sh` recognises. A test line is any other line of a `.rs`
file under `<crate>/src/`, and every line of a `.rs` file under a folder
named `tests`. A `.rs` file elsewhere (a build script, an example) is
`other`, and a file that is no `.rs` is `data`.

    lines.py count <commit> <crate dir>...
        production, test and other lines of each crate at the commit.

    lines.py ranges <commit> <tsv>...
        the rows of the sweep's tables (giveup, path, start, end, class,
        item, reason; tab-separated), each range checked against the file
        at the commit; a line two give-ups name is counted under the lower
        number; `may-stay` rows are counted apart and added to no total.

Reads the tree through git alone, so it counts a commit, never a checkout.
"""

import re
import subprocess
import sys

THREE = ("crates/acquisition-daemon/", "crates/acquisition-client/", "crates/acquisition-protocol/")
TAIL = re.compile(r"mod [A-Za-z_][A-Za-z0-9_]* \{")


def git(*args):
    return subprocess.run(("git","-C",os.environ["ACQ_REPO"]) + args, capture_output=True, text=True, check=True).stdout


def files(commit, under):
    return git("ls-tree", "-r", "--name-only", commit, "--", under).splitlines()


def lines_of(commit, path, cache={}):
    key = (commit, path)
    if key not in cache:
        cache[key] = git("show", f"{commit}:{path}").splitlines()
    return cache[key]


def crate_of(path):
    parts = path.split("/")
    return "/".join(parts[:2]) + "/"


def tail_start(lines):
    """The 1-based line of the tail module's `#[cfg(test)]`, or past the end."""
    for at in range(len(lines) - 1):
        if lines[at] == "#[cfg(test)]" and TAIL.fullmatch(lines[at + 1]):
            return at + 1
    return len(lines) + 1


def classes(commit, path):
    """The class of each line of the file, as a list indexed from line 1."""
    lines = lines_of(commit, path)
    if not path.endswith(".rs"):
        return ["data"] * len(lines)
    inside = path[len(crate_of(path)):].split("/")
    if "tests" in inside[:-1]:
        return ["test"] * len(lines)
    if inside[0] != "src":
        return ["other"] * len(lines)
    cut = tail_start(lines)
    return ["production"] * (cut - 1) + ["test"] * (len(lines) - cut + 1)


def count(commit, crates):
    total = {"production": 0, "test": 0, "other": 0}
    print(f"at {git('rev-parse', '--short=8', commit).strip()}")
    for crate in crates:
        crate = crate.rstrip("/") + "/"
        got = {"production": 0, "test": 0, "other": 0}
        for path in files(commit, crate):
            if path.endswith(".rs"):
                for c in classes(commit, path):
                    got[c] += 1
        print(f"{crate:34} production {got['production']:6}  test {got['test']:6}  other {got['other']:5}")
        for k in total:
            total[k] += got[k]
    print(f"{'all':34} production {total['production']:6}  test {total['test']:6}  other {total['other']:5}")


def ranges(commit, tables):
    goes = {}  # (path, line) -> lowest give-up
    stays = {}  # give-up -> set of (path, line)
    rows = {}  # give-up -> [goes rows, may-stay rows]
    bad = []
    for table in tables:
        seen = {}
        for n, raw in enumerate(open(table, encoding="utf-8").read().splitlines(), 1):
            if not raw.strip():
                continue
            cells = raw.split("\t")
            if len(cells) != 7:
                bad.append(f"{table}:{n}: {len(cells)} cells, not 7")
                continue
            give, path, start, end, cls, item, _ = cells
            try:
                give, start, end = int(give), int(start), int(end)
                length = len(lines_of(commit, path))
            except (ValueError, subprocess.CalledProcessError):
                bad.append(f"{table}:{n}: no such file at the commit, or a number that is none: {path}")
                continue
            if not (1 <= start <= end <= length) or cls not in ("goes", "may-stay"):
                bad.append(f"{table}:{n}: {path} {start}-{end} of {length}, class {cls}")
                continue
            rows.setdefault(give, [0, 0])[cls == "may-stay"] += 1
            for line in range(start, end + 1):
                if cls == "goes":
                    if (path, line) in seen and seen[(path, line)] != n:
                        bad.append(f"{table}:{n}: {path}:{line} is also in row {seen[(path, line)]} ({item})")
                        break
                    seen[(path, line)] = n
                    goes[(path, line)] = min(give, goes.get((path, line), give))
                else:
                    stays.setdefault(give, set()).add((path, line))
    for line in bad:
        print("BAD", line)
    print(f"at {git('rev-parse', '--short=8', commit).strip()}; a line two give-ups name is under the lower")
    head = ("give-up", "rows", "3 prod", "3 test", "else prod", "else test", "other", "data")
    print("goes:")
    print("  ".join(f"{h:>9}" for h in head))
    sums = {}
    for (path, line), give in goes.items():
        cls = classes(commit, path)[line - 1]
        where = "3" if path.startswith(THREE) else "else"
        key = cls if cls in ("other", "data") else f"{where} {cls}"
        sums.setdefault(give, {}).setdefault(key, 0)
        sums[give][key] += 1
    keys = ("3 production", "3 test", "else production", "else test", "other", "data")

    def table(sums, which):
        total = {}
        for give in sorted(set(rows) | set(sums)):
            got = sums.get(give, {})
            print("  ".join(f"{c:>9}" for c in [give, rows.get(give, [0, 0])[which]] + [got.get(k, 0) for k in keys]))
            for k, v in got.items():
                total[k] = total.get(k, 0) + v
        print("  ".join(f"{c:>9}" for c in ["all", sum(r[which] for r in rows.values())] + [total.get(k, 0) for k in keys]))

    table(sums, 0)
    # may-stay: listed apart, added to no total; a line a `goes` row holds
    # is left out, and a line two give-ups list is under the lower
    lowest = {}
    for give, lines in stays.items():
        for at in lines:
            if at not in goes:
                lowest[at] = min(give, lowest.get(at, give))
    maybe = {}
    for (path, line), give in lowest.items():
        cls = classes(commit, path)[line - 1]
        where = "3" if path.startswith(THREE) else "else"
        key = cls if cls in ("other", "data") else f"{where} {cls}"
        maybe.setdefault(give, {}).setdefault(key, 0)
        maybe[give][key] += 1
    print("may-stay, in no total:")
    print("  ".join(f"{h:>9}" for h in head))
    table(maybe, 1)
    return 1 if bad else 0


if __name__ == "__main__":
    if len(sys.argv) >= 4 and sys.argv[1] == "count":
        count(sys.argv[2], sys.argv[3:])
    elif len(sys.argv) >= 4 and sys.argv[1] == "ranges":
        sys.exit(ranges(sys.argv[2], sys.argv[3:]))
    else:
        sys.exit(__doc__)
