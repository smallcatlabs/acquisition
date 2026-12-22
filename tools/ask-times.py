#!/usr/bin/env python3
"""What an ask costs: synthetic worlds of the sizes named, built through
the store's own ingest, and the release `acq search` timed over each from
process start to exit, with what `acq show` of one item costs, and what
one landed tab costs a process that holds the corpus. Standard library
alone; it joins no gate stage. Unix only (it reads each child's peak
memory from `wait4`).

    python3 -I tools/ask-times.py [ITEMS ...] [--runs N]

  ITEMS defaults to 22600 44000 113000; N, the asks of each query, to 8.
  It builds, then for each size writes the world anew, asks, and prints
  two tables: a line per world, and a line per ask. Take it alone on the
  machine (C185, a measurement runs alone): no build, gate or other run
  beside it. It exits 1 where a build, a world or an ask fails, and where
  two runs of one ask give different answers; it judges no time.

What it builds, under `HINDSIGHT_DIR` (default `~/.cache/acq-investigation`)
and never in the tree, so the gate's executables are not touched:

  target/       the release's own build of its four programs, then the
                two examples, `responses-world` and `landed-tab`; each
                is run from the path its build reports
  worlds/w<n>/  the world of n items and the responses it was written
                from, removed and written anew by every run, so its
                first ask is the first ever asked of it. It removes a
                folder of that name only where it holds the `ask-times`
                file this script leaves in each, and refuses another.
  logs/         `ACQ_LOG_DIR`

A world is one account's pc Standard: the 8,028 item bodies of
`search/pseudo-stats/data/bodies.json` (captured from public trade
listings) as git holds the file at one blob, never as the tree has it,
since each sitting at the trade site adds bodies to it; repeated until
there are n, a hundred to a quad tab. Each copy
has an id of its own, an icon drawn from its base (a unique's from its
name and base), so icons repeat as a stash's do, and, after the first
pass over the bodies, numbers
moved by up to a fifth, so copies differ; the mods are put in the stash
API's plain strings; every fourth item carries a price note and every
second tab is public, so an eighth of the items are priced. The generator
is seeded and its input is fixed, so a size is one world on every machine
and at every commit.

Every `acq` it starts is in a mock world and reaches no daemon (C88, a
released build's default is the real provider): `ACQ_PROVIDER=mock`, `ACQ_NO_SPAWN=1`,
`ACQ_NO_KEYRING=1`, its store and its log under `HINDSIGHT_DIR`, and no
other `ACQ_*` of the caller's; nor any `MIMALLOC_*`, which `acq`'s
allocator would read (C213).

The times are whole-process, as a person at a shell meets them: the first
run of each ask is left out, and the rest give the median and the range.
Memory is each child's peak resident size, in megabytes of a million
bytes, as the facts file's size is. An answer's mark is the first twelve
hex digits of the SHA-256 of its JSON less what moves with the clock or
the build (`basis`, every `*_age` and the times of fetching), so two
commits that answer alike print the same mark for the same world. Every
answer timed is marked, the first ask's among the empty query's.
"""
import hashlib
import json
import os
import random
import re
import shlex
import shutil
import statistics
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# The blob of `search/pseudo-stats/data/bodies.json` the worlds are made
# from, read from git: the file in the tree grows, and a world that grew
# with it would make two commits' times and marks no comparison.
BODIES_BLOB = "7c874229bc00ddf72f94f5247c6704337493e083"
SIZES = (22600, 44000, 113000)
PER_TAB = 100
SEED = 7
# The release's own build line (`.github/workflows/release.yml`), so the
# `acq` timed is the one a user runs: another set of packages can unify
# other features into it.
PROGRAMS = ["-p", "acquisition-cli", "-p", "acquisition-daemon", "-p", "acquisition-mcp", "-p", "acquisition-desktop"]
LIFE = '"# to maximum Life"'
ASKS = [
    ("the empty query", []),
    ("a line's number", [f"{LIFE}>=90"]),
    ("a computed total", ["pseudo.total_ele_res>=80"]),
    ("facts alone", ["rarity=rare ilvl>=84"]),
    ("a pattern over all text", ['text~"explo(de|sion)s?"']),
    ("counted by class", ["--count", "class"]),
    ("priced", ["has:priced"]),
    ("sorted by a line's number", [f"{LIFE}>=90", "--sort", f"line({LIFE}).arg1", "--desc"]),
]
# An answer's fields that move with the clock or the build, left out of its mark.
MOVING = {"basis", "oldest_fetch", "newest_fetch", "list_seen", "fetched_at"}
# The file at the root of a world this script wrote, by which it knows
# the folder is its own to remove.
OWNED = "ask-times"


def fail(message):
    sys.exit(f"ask-times: {message}")


def responses(bodies, n_items, out):
    """Write the responses of a world of `n_items` to `out`; its tab count."""
    rng = random.Random(SEED)
    # sorted, so the numbers are drawn in one order in every process
    mod_keys = sorted({k for item in bodies for k in item if k.endswith("Mods")})
    number = re.compile(r"\d+(?:\.\d+)?")

    def moved(match):
        text = match.group(0)
        if "." in text:
            return text
        value = int(text)
        reach = max(1, value // 5)
        return str(max(1, value + rng.randint(-reach, reach)))

    def jitter(text, copy):
        return text if copy == 0 else number.sub(moved, text)

    def item(body, made, tab_n, slot):
        copy = made // len(bodies)
        o = dict(body)
        # the trade site's own fields, which the stash API never sends
        o.pop("extended", None)
        o.pop("verified", None)
        # the site flags a crafted or a fractured line among the explicit
        # ones; the stash API lists each under a key of its own
        flagged = {"crafted": [], "fractured": []}
        for key in mod_keys:
            if key not in o:
                continue
            kept = []
            for mod in o[key]:
                if isinstance(mod, dict) and "description" in mod:
                    text = jitter(mod["description"], copy)
                    flags = mod.get("flags") or {}
                    flag = next((f for f in flagged if flags.get(f)), None)
                    (flagged[flag] if flag else kept).append(text)
                elif isinstance(mod, str):
                    kept.append(jitter(mod, copy))
                else:
                    kept.append(mod)  # GGG's own object shape (an ultimatum's, a logbook's)
            o[key] = kept
        for flag, texts in flagged.items():
            if texts:
                o[f"{flag}Mods"] = o.get(f"{flag}Mods", []) + texts
        if isinstance(o.get("hybrid"), dict):
            hybrid = dict(o["hybrid"])
            for key in list(hybrid):
                if key.endswith("Mods"):
                    hybrid[key] = [m["description"] if isinstance(m, dict) and "description" in m else m
                                   for m in hybrid[key]]
            o["hybrid"] = hybrid
        uid = hashlib.sha256(f"item{made}".encode()).hexdigest()
        o["id"] = uid
        o["x"], o["y"] = slot % 24, slot // 24
        o["inventoryId"] = f"Stash{tab_n}"
        # the art is the base's, and a unique's its own (#557): a world's
        # icons repeat as a stash's do, never one an item
        unique = o.get("rarity") == "Unique" or o.get("frameType") == 3
        art = f"{o.get('name', '')}|{o.get('baseType', '')}" if unique else o.get("baseType", "")
        o["icon"] = f"https://web.poecdn.com/gen/image/{hashlib.sha256(art.encode()).hexdigest()[:40]}/item.png"
        if made % 4 == 0:
            o["note"] = f"~price {1 + made % 40} chaos"
        return o

    tabs, lines, made = [], [], 0
    while made < n_items:
        tab_n = len(tabs) + 1
        tab_id = hashlib.sha256(f"tab{tab_n}".encode()).hexdigest()[:10]
        items = []
        for slot in range(min(PER_TAB, n_items - made)):
            items.append(item(bodies[made % len(bodies)], made, tab_n, slot))
            made += 1
        metadata = {"colour": "7c5436", "items": len(items)}
        if tab_n % 2 == 0:
            metadata["public"] = True
        tabs.append({"id": tab_id, "name": f"Tab {tab_n}", "type": "QuadStash", "index": tab_n - 1,
                     "metadata": metadata})
        lines.append({"kind": "stash", "id": tab_id, "body": {"stash": {**tabs[-1], "items": items}}})
    with open(out, "w", encoding="utf-8") as f:
        for line in [{"kind": "stashes", "body": {"stashes": tabs}}, *lines]:
            f.write(json.dumps(line, separators=(",", ":")) + "\n")
    return len(tabs)


def shown(value):
    """A time as printed: to the tenth below a hundred milliseconds."""
    return f"{value:.1f}" if value < 100 else f"{value:,.0f}"


def mark(answer):
    """The answer's mark: a digest of its JSON less what moves."""
    def still(value):
        if isinstance(value, dict):
            return {k: still(v) for k, v in value.items() if k not in MOVING and not k.endswith("_age")}
        if isinstance(value, list):
            return [still(v) for v in value]
        return value
    text = json.dumps(still(answer), sort_keys=True, separators=(",", ":"))
    return hashlib.sha256(text.encode()).hexdigest()[:12]


def run(command, env, out):
    """One child to its exit: its milliseconds, its peak resident size in
    megabytes of a million bytes, and its stdout, which went to the file
    `out`."""
    with open(out, "wb") as stdout, open(out + ".err", "wb") as stderr:
        started = time.perf_counter()
        child = subprocess.Popen(command, env=env, stdin=subprocess.DEVNULL, stdout=stdout, stderr=stderr)
        _, status, usage = os.wait4(child.pid, 0)
        ms = (time.perf_counter() - started) * 1000
    child.returncode = os.waitstatus_to_exitcode(status)
    if child.returncode != 0:
        with open(out + ".err", encoding="utf-8", errors="replace") as f:
            fail(f"{' '.join(command)} exited {child.returncode}: {f.read().strip()[-2000:]}")
    # ru_maxrss is kibibytes on Linux and bytes on macOS
    peak = usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024) / 1e6
    with open(out, "rb") as f:
        return ms, peak, f.read()


def alike(what, command, env, out, runs, marks):
    """`command` run `runs` times: the milliseconds of each run but the
    first, the peak memory of them all, the answer and its mark. It fails
    where two runs, or one and the answers `marks` holds, differ."""
    times, peaks = [], []
    for _ in range(runs):
        ms, peak, stdout = run(command, env, out)
        answer = json.loads(stdout)
        marks.add(mark(answer))
        times.append(ms)
        peaks.append(peak)
    if len(marks) != 1:
        fail(f"{what}: its runs gave {len(marks)} different answers: {sorted(marks)}")
    return times[1:], max(peaks), answer, marks.pop()


def main():
    args, sizes, runs = sys.argv[1:], [], 8
    while args:
        word = args.pop(0)
        if word == "--runs" and args and args[0].isdigit() and int(args[0]) >= 2:
            runs = int(args.pop(0))
        elif word.isdigit() and int(word) > 0:
            sizes.append(int(word))
        else:
            sys.exit(__doc__)
    sizes = sizes or list(SIZES)
    if not hasattr(os, "wait4"):
        fail("this platform has no wait4, which each child's peak memory is read from")

    home = os.environ.get("HINDSIGHT_DIR") or os.path.expanduser("~/.cache/acq-investigation")
    home = os.path.abspath(home)
    if os.path.commonpath([home, ROOT]) == ROOT:
        fail(f"HINDSIGHT_DIR is {home}, inside the tree: name a folder outside it")
    target = os.path.join(home, "target")
    os.makedirs(os.path.join(home, "worlds"), exist_ok=True)
    os.makedirs(os.path.join(home, "logs"), exist_ok=True)

    def git(*words):
        return subprocess.run(["git", "-C", ROOT, *words], capture_output=True, text=True, check=True).stdout.strip()
    commit = git("rev-parse", "--short", "HEAD")
    if git("status", "--porcelain", "--untracked-files=no"):
        commit += ", with uncommitted changes"

    cargo = dict(os.environ, CARGO_TARGET_DIR=target)

    def built(name, build):
        """Build, and the path cargo reports writing the program `name`
        at: a target the caller's configuration names moves it, and a
        path guessed could be an older build's."""
        line = ["cargo", "build", "--release", "--locked", "--message-format=json-render-diagnostics", *build]
        done = subprocess.run(line, cwd=ROOT, env=cargo, stdout=subprocess.PIPE, text=True)
        if done.returncode != 0:
            fail(f"{' '.join(line)} failed")
        for message in done.stdout.splitlines():
            message = json.loads(message) if message.startswith("{") else {}
            if message.get("reason") == "compiler-artifact" and message.get("executable") \
                    and message["target"]["name"] == name:
                return message["executable"]
        fail(f"{' '.join(line)} reported no program named {name}")
    acq = built("acq", PROGRAMS)
    responses_world = built("responses-world", ["-p", "acquisition-store", "--example", "responses-world"])
    landed_tab = built("landed-tab", ["-p", "acquisition-search", "--example", "landed-tab"])

    blob = subprocess.run(["git", "-C", ROOT, "cat-file", "blob", BODIES_BLOB], capture_output=True)
    if blob.returncode != 0:
        fail(f"this clone does not hold the blob {BODIES_BLOB} the worlds are made from (a shallow clone lacks it: "
             "git fetch --unshallow)")
    bodies = [item for search in json.loads(blob.stdout)["searches"].values() for item in search]

    worlds, asked = [], []
    for n in sizes:
        world = os.path.join(home, "worlds", f"w{n}")
        if os.path.lexists(world):
            if not os.path.isfile(os.path.join(world, OWNED)):
                fail(f"{world} is there and holds no `{OWNED}` file, so this script did not write it and will not "
                     "remove it: move it away, or name another folder in HINDSIGHT_DIR")
            shutil.rmtree(world)
        os.mkdir(world)
        with open(os.path.join(world, OWNED), "w", encoding="utf-8") as f:
            f.write("a world tools/ask-times.py wrote, and removes when it next runs at this size\n")
        corpus = os.path.join(world, "responses.jsonl")
        out = os.path.join(world, "answer")
        tabs = responses(bodies, n, corpus)
        env = {k: v for k, v in os.environ.items() if not k.startswith(("ACQ_", "MIMALLOC_"))}
        env.update(ACQ_PROVIDER="mock", ACQ_NO_SPAWN="1", ACQ_NO_KEYRING="1",
                   ACQ_STORE_DIR=world, ACQ_LOG_DIR=os.path.join(home, "logs"))
        print(f"ask-times: a world of {n} items in {tabs} tabs", file=sys.stderr)
        ingest, _, _ = run([responses_world, world, corpus], env, out)
        facts = sum(os.path.getsize(os.path.join(world, "mock", name))
                    for name in os.listdir(os.path.join(world, "mock")) if ".db" in name)

        def command(words):
            return [acq, "--json", "search", "--realm", "pc", "--limit", "10", *words]
        first, _, stdout = run(command(ASKS[0][1]), env, out)
        first_mark = mark(json.loads(stdout))
        medians, peaks = [], []
        for name, words in ASKS:
            # the first ask ever is the empty query's, and is held to its answer
            times, peak, answer, digest = alike(f"{n} items, {name}", command(words), env, out, runs,
                                                {first_mark} if words == ASKS[0][1] else set())
            matched = answer["total"]["matched"]
            if matched == 0 or (not words and matched != n):
                fail(f"{n} items, {name}: {matched} matched, so the ask times no answer of this world")
            asked.append((n, name, shlex.join(words), matched, statistics.median(times), min(times), max(times),
                          peak, digest))
            medians.append(asked[-1][4])
            peaks.append(peak)
        # the last item made: its tab is the last written, not the first a read meets
        sought = hashlib.sha256(f"item{n - 1}".encode()).hexdigest()
        shows, _, answer, show_mark = alike(f"{n} items, `acq show {sought}`", [acq, "--json", "show", sought],
                                            env, out, runs, set())
        if answer["item"]["facts"]["id"] != sought:
            fail(f"{n} items: `acq show {sought}` showed another item")
        _, _, stdout = run([landed_tab, world, corpus], env, out)
        landed = json.loads(stdout)
        if landed["items"] != n:
            fail(f"{n} items: the holder's corpus held {landed['items']}")
        worlds.append((n, tabs, ingest / 1000, facts / 1e6, first, min(medians), max(medians), max(peaks),
                       statistics.median(shows), show_mark, landed["load_ms"], statistics.median(landed["landing_ms"])))
        for leftover in (out, out + ".err"):
            os.remove(leftover)

    print(f"`tools/ask-times.py` at `{commit}`, {os.cpu_count()} cores, {runs} runs an ask; times in ms, memory in MB.\n")
    print("| Items | Tabs | Ingest, s | Facts file | First ask | Warm medians | Peak memory "
          "| One item shown | Its answer | A holder's load | One landed tab |")
    print("| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | ---: | ---: |")
    for n, tabs, ingest, facts, first, low, high, peak, one, digest, load, landing in worlds:
        print(f"| {n:,} | {tabs:,} | {ingest:.1f} | {facts:.0f} | {shown(first)} | {shown(low)}–{shown(high)} | {peak:,.0f} "
              f"| {shown(one)} | `{digest}` | {shown(load)} | {shown(landing)} |")
    print("\n| Items | Ask | `acq --json search --realm pc --limit 10` and | Matched | Median | Range | Peak memory "
          "| Answer |")
    print("| ---: | --- | --- | ---: | ---: | ---: | ---: | --- |")
    for n, name, words, matched, median, low, high, peak, digest in asked:
        # a bar inside a cell is escaped, or it ends the cell
        query = "`" + words.replace("|", "\\|") + "`" if words else ""
        print(f"| {n:,} | {name} | {query} | {matched:,} | {shown(median)} | {shown(low)}–{shown(high)} | {peak:,.0f} "
              f"| `{digest}` |")

if __name__ == "__main__":
    main()
