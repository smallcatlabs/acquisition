#!/usr/bin/env python3
"""The driver of the corpus-bytes measurement (`roadmap/briefs/corpus-bytes.md`):
it makes the worlds, runs `crates/acquisition-search/examples/corpus-bytes.rs`
one mode a process, reads each process from outside at the example's
checkpoints, takes whole-process peaks from `wait4` as `tools/ask-times.py`
does, drives `acq-mcp` over stdio as M8 (`search/MEASUREMENTS.md`) did, and
writes what it read under the directory `--out` names, outside the tree.
Standard library alone; it joins no gate stage. Take it alone on the
machine (C185, a measurement runs alone): no build, gate or other run
beside it.

    python3 -I audits/corpus-memory-2026-12/measure.py STEP WORLD --out DIR [--worlds W] [--asks A,B] [--runs N] [--step S]

  STEP is one of:
    world     writes the world WORLD under DIR/worlds: a number of items,
              or `onepass` (the trade bodies once each, decision 3), made
              by `tools/ask-times.py`'s own generator and ingested by
              `responses-world`, as ask-times.py makes its worlds; or
              `owner-<n>`, the owner-shaped world of about n items
              (`roadmap/briefs/layout-0.md`, decision 2): the live pc
              items of the copy `owner` made, each location as its last
              fetch carried it, written as the responses that carried it
              and repeated, every copy after the first with ids of its own
              for its items, tabs and characters, the last cut at a
              location; ingested by `responses-world` through the store's
              own `record`, so every column the store derives is what an
              ingest writes. The copy's intent is not carried: its world
              holds none, so no price is manual
    owner     copies the owner-shaped store at $HINDSIGHT_DIR/owner/store
              to DIR/worlds/owner (WORLD is `owner`); the copy is the
              driver's to write a kept file into and remove it from
    phases    decision 1: the checkpoints read where the load derives and
              where it reads what was kept, then the peaks: open alone,
              load (derived, kept), and load and one ask, each ask on one
              worker and on every core (derived, kept)
    warm      decision 6: the asks on the crate's own choice of workers,
              then again on one (`roadmap/briefs/layout-5.md`, decision 7)
    sweep     decision 7, and the least scope an ask's workers pay at
    reload    decision 8: a holder's 40 loads, then (where the world holds
              the responses it was written from) 40 landings of one tab,
              then the worst made to happen (`layout-4`'s decision 10:
              the example's `doubling`, its texts sized to double the
              tables in about 32 landings), each checkpoint read; the
              landings and the worst are each run three times, an
              ask answering over the corpus before each landing (`empty`,
              then WORST_ASK), then that corpus held idle
    mcp       decision 8: `acq-mcp` over stdio, 40 searches alternating
              membership, the process read after each
    oneshot   the release `acq` asks the empty query once with no kept
              file, then --runs times: each from start to exit
    all       phases, warm, sweep, reload, mcp and oneshot
    yardstick phases, warm, oneshot and reload: what a row of
              `audits/corpus-layout-2026-12/STEPS.md` is cut from
    row       prints that table's row for the world, the layout step
              --step names, from the readings `yardstick` left, and
              beneath it the warm asks on one worker; it builds
              and runs nothing, and refuses readings of two commits, of a
              process that exited other than 0, or short of the 40 reloads
              or the 40 landings (none only where the world holds no
              responses it was written from)

  The asks are the example's nine: `tools/ask-times.py`'s eight and
  `named`, every item ordered by name; `warm` asks `priced` again over a
  scope that names every location holding an item (`scoped`) and over
  one that names the first item's location (`one`). `reload`'s landings are 40, each
  read with an ask answering over the corpus before it, and again with
  that corpus held and no ask; so is the worst.

  `phases` leaves the world's kept file written, so the warm asks and
  the sweep after it hold the corpus a kept read makes, as a resident
  program's next load does; each load's line says whether
  it derived (`locations_derived`).

  WORLD names W/<WORLD>, W being --worlds where it is given and
  DIR/worlds where not, so one step's readings can go to an --out of
  their own over the worlds another made; a number names `w<number>`; an
  absolute path names a store directory this driver did not make, which
  every step but world, owner, phases and reload's landings reads (each
  load may write its kept file there, as any search's does), its
  readings under the label `at-<its folder's name>`. Every file the
  driver writes or removes, but in a world it made, is beneath DIR. --asks
  narrows the phases' asks (default all eight); --runs is the warm asks'
  and the sweep's runs (default 11). It exits 1 where a build, a world or
  a run fails.

What it builds, into $HINDSIGHT_DIR/target (default
~/.cache/acq-investigation/target, CARGO_TARGET_DIR) and never into the
tree's target: the release line of `tools/ask-times.py` (for `acq-mcp`, and
`acq`, which `warm` holds the example's eight asks to, by their matches),
then the examples `corpus-bytes` and `responses-world`.

What it writes, under DIR:
  worlds/<WORLD>/   each world it made (under --worlds where it is
                    given), with the `corpus-bytes` file that
                    marks it its own: it removes or rewrites a world, or
                    its `mock/derived` kept file, only where that file is
  readings/<WORLD>/<STEP>.jsonl   every line the example printed, each
                    checkpoint's with its `reading`; a run's own line
                    `{"run": …}` with its command, its exit and its peak;
                    a step run again rewrites its own file
  raw/<WORLD>/      each `vmmap --summary` as printed and each `footprint`
                    as its JSON
  logs/             ACQ_LOG_DIR

A reading, on macOS, is `vmmap --summary <pid>` (the physical footprint
and its peak, the process's total dirty and swapped bytes, the malloc
zones' resident and dirty bytes, their allocation count and bytes
allocated, and the malloc regions, the empty ones among them) and
`footprint --format bytes <pid>` (the physical footprint and its peak,
in bytes). Of these a row reads three numbers: vmmap's total dirty
bytes, the zones' allocated bytes and footprint, with "Malloc Large
(empty)" beside a reload, and beside the reloads, the landings and the
worst, the most of dirty with swapped and of footprint's peak, which
counts what a load held between two readings; footprint leaves out pages that hold live data
(`audits/corpus-layout-2026-12/reports/alloc.md`), so a bar is read from
dirty. A peak is the child's `ru_maxrss` at
its exit, in bytes. On another system there is no vmmap and no
footprint: each checkpoint is recorded with `"reading": null` and the
peaks alone are read; it has not been run there.

Every program it starts is in a mock world and reaches no daemon:
`ACQ_PROVIDER=mock`, `ACQ_NO_SPAWN=1`, `ACQ_NO_KEYRING=1`, its store under
DIR and its log under DIR, no other `ACQ_*` of the caller's, nor any
`MIMALLOC_*`. The example prints no id, name or note of an item, so the
readings of the owner-shaped copy hold counts and bytes alone.
"""
import hashlib
import importlib.util
import json
import os
import re
import shutil
import sqlite3
import statistics
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OWNED = "corpus-bytes"
STEPS = ("world", "owner", "phases", "warm", "sweep", "reload", "mcp", "oneshot", "all",
         "yardstick", "row")
# the loads of `reload`, and its landings, each read with an ask answering over the corpus before it
RELOADS = 40
LANDINGS = 40
# the landings the worst's texts are sized to double the tables in
DOUBLING = 32
# the ask answering beside a landing that `transients.md` (audits/corpus-layout-2026-12/reports)
# shows holds most at once, beside `empty`
WORST_ASK = "named"
# the one reason a row's landing cell may be empty
NO_RESPONSES = "the world holds no responses it was written from"
# the release line ask-times.py builds `acq` by, so `acq-mcp` is the one a user runs
ASK_TIMES = os.path.join(ROOT, "tools", "ask-times.py")
MCP_LOADS = 40


def fail(message):
    sys.exit(f"measure: {message}")


def beneath(path, root):
    """Whether `path` is `root` or beneath it: never where the two are on
    two drives (Windows), which `commonpath` refuses with an error."""
    try:
        return os.path.commonpath([path, root]) == root
    except ValueError:
        return False


def ask_times():
    """`tools/ask-times.py` as a module: its generator, its bodies' blob
    and its release line, never a copy of them."""
    spec = importlib.util.spec_from_file_location("ask_times", ASK_TIMES)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# ---- the process read from outside ---------------------------------------------------------------

UNITS = {"": 1, "B": 1, "K": 1024, "M": 1024 ** 2, "G": 1024 ** 3, "T": 1024 ** 4}


def size(text):
    """A vmmap size, `72.9M` or `2352`, in bytes."""
    m = re.fullmatch(r"([\d.]+)([BKMGT]?)", text)
    if not m:
        raise ValueError(text)
    return round(float(m.group(1)) * UNITS[m.group(2)])


def vmmap(pid, raw):
    """What `vmmap --summary` says of the process, its text kept at `raw`."""
    done = subprocess.run(["vmmap", "--summary", str(pid)], capture_output=True, text=True)
    with open(raw, "w", encoding="utf-8") as f:
        f.write(done.stdout + done.stderr)
    if done.returncode != 0:
        fail(f"vmmap --summary {pid} exited {done.returncode}: {done.stderr.strip()[-500:]}")
    read = {"regions": {}, "zones": {}}
    zone_table = False
    for line in done.stdout.splitlines():
        m = re.match(r"Physical footprint( \(peak\))?:\s+(\S+)", line)
        if m:
            read["footprint_peak" if m.group(1) else "footprint"] = size(m.group(2))
            continue
        if line.startswith("MALLOC ZONE"):
            zone_table = True
            continue
        words = line.split()
        if zone_table and len(words) >= 10 and not line.startswith("="):
            name, fields = " ".join(words[:-9]), words[-9:]
            try:
                read["zones"][name] = {
                    "virtual": size(fields[0]), "resident": size(fields[1]), "dirty": size(fields[2]),
                    "swapped": size(fields[3]), "allocations": int(fields[4]), "allocated": size(fields[5]),
                    "frag": size(fields[6]),
                }
            except ValueError:
                pass
            continue
        m = re.match(r"((?:Malloc|TOTAL)[^\d]*?)\s{2,}(\S+)\s+(\S+)\s+(\S+)\s+(\S+)", line)
        if m and not zone_table:
            try:
                read["regions"][m.group(1).strip()] = {
                    "virtual": size(m.group(2)), "resident": size(m.group(3)), "dirty": size(m.group(4)),
                    "swapped": size(m.group(5)),
                }
            except ValueError:
                pass
    if "TOTAL" not in read["zones"]:
        fail(f"vmmap --summary {pid} printed no malloc zones' total: see {raw}")
    return read


def footprint(pid, raw):
    """`footprint`'s physical footprint and its peak, in bytes, its JSON
    kept at `raw`."""
    done = subprocess.run(["footprint", "--format", "bytes", "-j", raw, str(pid)], capture_output=True, text=True)
    if done.returncode != 0:
        fail(f"footprint {pid} exited {done.returncode}: {done.stderr.strip()[-500:]}")
    with open(raw, encoding="utf-8") as f:
        process = json.load(f)["processes"][0]
    return {"footprint": process["footprint"], "footprint_peak": process["auxiliary"]["phys_footprint_peak"]}


def reading(pid, raw_stem):
    """The process read now, or None where the system has no instrument."""
    if sys.platform != "darwin":
        return None
    return {"vmmap": vmmap(pid, raw_stem + ".vmmap.txt"), "footprint": footprint(pid, raw_stem + ".footprint.json")}


# ---- the runs ------------------------------------------------------------------------------------

class Measure:
    def __init__(self, out, world, worlds=None):
        home = os.path.abspath(os.environ.get("HINDSIGHT_DIR") or os.path.expanduser("~/.cache/acq-investigation"))
        self.out = os.path.abspath(out)
        self.worlds = os.path.abspath(worlds) if worlds else os.path.join(self.out, "worlds")
        for path, what in ((home, "HINDSIGHT_DIR"), (self.out, "--out"), (self.worlds, "--worlds")):
            if beneath(path, ROOT):
                fail(f"{what} is {path}, inside the tree: name a folder outside it")
        self.home = home
        # a path names a world another made, which only the steps that
        # remove nothing of it read; its readings go under a label of
        # their own, as every output goes, beneath --out
        if os.path.isabs(world):
            self.world = os.path.normpath(world)
            self.world_name = os.path.basename(self.world)
            label = f"at-{self.world_name}"
        elif re.fullmatch(r"[A-Za-z0-9_-]+", world):
            self.world = os.path.join(self.worlds, world)
            self.world_name = label = world
        else:
            fail(f"a world is a name of letters, digits, `-` and `_`, or an absolute path, not {world}")
        if not re.fullmatch(r"[A-Za-z0-9_.-]+", label):
            fail(f"the world's folder name {self.world_name} does not make a label: rename it or copy it")
        self.readings = self.inside("readings", label)
        self.raw = self.inside("raw", label)
        self.logs = self.inside("logs")
        for d in (self.readings, self.raw, self.logs):
            os.makedirs(d, exist_ok=True)
        # a label is one world's: two folders of one name would write, and
        # remove, each other's readings
        owner = os.path.join(self.readings, "world")
        if os.path.exists(owner):
            with open(owner, encoding="utf-8") as f:
                other = f.read().strip()
            if other != self.world:
                fail(f"the readings under {self.readings} are of the world {other}, not {self.world}: "
                     "name another --out, or rename one of the two folders")
        else:
            with open(owner, "w", encoding="utf-8") as f:
                f.write(self.world + "\n")
        self.cores = os.cpu_count() or 1
        self.counter = 0
        self.programs = {}

    def inside(self, *parts):
        """A path beneath --out: every file this driver writes or removes
        but a world it made is one."""
        path = os.path.normpath(os.path.join(self.out, *parts))
        if not beneath(path, self.out) or path == self.out:
            fail(f"{path} is not beneath --out {self.out}")
        return path

    def env(self):
        env = {k: v for k, v in os.environ.items() if not k.startswith(("ACQ_", "MIMALLOC_"))}
        env.update(ACQ_PROVIDER="mock", ACQ_NO_SPAWN="1", ACQ_NO_KEYRING="1",
                   ACQ_STORE_DIR=self.world, ACQ_LOG_DIR=self.logs)
        return env

    def build(self):
        """The programs, built into $HINDSIGHT_DIR/target, each by the path
        its build reports."""
        cargo = dict(os.environ, CARGO_TARGET_DIR=os.path.join(self.home, "target"))

        def built(name, build):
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
        self.programs = {
            "acq": built("acq", ask_times().PROGRAMS),
            "acq-mcp": built("acq-mcp", ask_times().PROGRAMS),
            "corpus-bytes": built("corpus-bytes", ["-p", "acquisition-search", "--example", "corpus-bytes"]),
            "responses-world": built("responses-world", ["-p", "acquisition-store", "--example", "responses-world"]),
        }
        git = ["git", "-C", ROOT]
        self.commit = subprocess.run([*git, "rev-parse", "--short", "HEAD"], capture_output=True, text=True).stdout.strip()
        if subprocess.run([*git, "status", "--porcelain", "--untracked-files=no"], capture_output=True, text=True).stdout:
            self.commit += ", with uncommitted changes"

    def own(self):
        if not os.path.isfile(os.path.join(self.world, OWNED)):
            fail(f"{self.world} holds no `{OWNED}` file, so this driver did not make it: make it with `world` or `owner`")

    def forget_kept(self):
        """The world's kept file removed, so the next load derives."""
        self.own()
        derived = os.path.join(self.world, "mock", "derived")
        if os.path.isdir(derived):
            shutil.rmtree(derived)

    def kept_bytes(self):
        derived = os.path.join(self.world, "mock", "derived")
        return sum(os.path.getsize(os.path.join(derived, f)) for f in os.listdir(derived)) if os.path.isdir(derived) else 0

    def run(self, step, mode, *words, hold=False, state=None):
        """One example process to its exit, every line it prints kept in
        the step's readings, each checkpoint read before it is answered
        under `hold`: its lines and its peak in bytes."""
        self.counter += 1
        n = self.counter
        command = [self.programs["corpus-bytes"], mode, self.world, *words, *(["--hold"] if hold else [])]
        return self.drive(step, n, command, hold, state)

    def drive(self, step, n, command, hold, state):
        lines = []
        with open(os.path.join(self.raw, f"{n:03}-{step}.err"), "wb") as err:
            started = time.perf_counter()
            child = subprocess.Popen(command, env=self.env(), stdin=subprocess.PIPE if hold else subprocess.DEVNULL,
                                     stdout=subprocess.PIPE, stderr=err)
            for raw_line in child.stdout:
                line = json.loads(raw_line)
                if "checkpoint" in line and hold:
                    stem = os.path.join(self.raw, f"{n:03}-{step}-{len(lines):03}-{line['checkpoint'].replace(':', '-')}")
                    line["reading"] = reading(child.pid, stem)
                    child.stdin.write(b"\n")
                    child.stdin.flush()
                lines.append(line)
            if hold:
                child.stdin.close()
            _, status, usage = os.wait4(child.pid, 0)
            ms = (time.perf_counter() - started) * 1000
        code = os.waitstatus_to_exitcode(status)
        # ru_maxrss is bytes on macOS and kibibytes elsewhere
        peak = usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024)
        record = {"run": n, "command": [os.path.basename(command[0]), *command[1:]], "state": state,
                  "exit": code, "ms": ms, "peak": peak, "commit": self.commit}
        self.write(step, [*lines, record])
        if code != 0:
            with open(os.path.join(self.raw, f"{n:03}-{step}.err"), encoding="utf-8", errors="replace") as f:
                fail(f"{' '.join(command)} exited {code}: {f.read().strip()[-2000:]}")
        return lines, peak

    def fresh(self, step):
        """The step's readings and raw files of an earlier run removed, so
        each file holds one run of its step."""
        path = self.inside(self.readings, f"{step}.jsonl")
        if os.path.exists(path):
            os.remove(path)
        for name in os.listdir(self.raw):
            if re.match(rf"\d{{3}}-{step}([-.])", name):
                os.remove(self.inside(self.raw, name))

    def write(self, step, lines):
        with open(os.path.join(self.readings, f"{step}.jsonl"), "a", encoding="utf-8") as f:
            for line in lines:
                f.write(json.dumps(line, separators=(",", ":")) + "\n")

    def say(self, text):
        print(text)


# ---- the steps -----------------------------------------------------------------------------------

def world(m):
    if not m.world.startswith(m.worlds + os.sep):
        fail("a world this driver makes is named by a number, `onepass` or `owner-<n>`, never by a path")
    shaped = re.fullmatch(r"owner-(\d+)", m.world_name)
    if shaped:
        source = facts_of(os.path.join(m.worlds, "owner"))
    else:
        module = ask_times()
        blob = subprocess.run(["git", "-C", ROOT, "cat-file", "blob", module.BODIES_BLOB], capture_output=True)
        if blob.returncode != 0:
            fail(f"this clone does not hold the blob {module.BODIES_BLOB} the worlds are made from")
        bodies = [item for search in json.loads(blob.stdout)["searches"].values() for item in search]
        if m.world_name == "onepass":
            n = len(bodies)
        elif re.fullmatch(r"w\d+", m.world_name):
            n = int(m.world_name[1:])
        else:
            fail(f"a world is a number of items, `onepass` or `owner-<n>`, not {m.world_name}")
    m.fresh("world")
    if os.path.lexists(m.world):
        m.own()
        shutil.rmtree(m.world)
    os.makedirs(m.world)
    with open(os.path.join(m.world, OWNED), "w", encoding="utf-8") as f:
        f.write("a world audits/corpus-memory-2026-12/measure.py wrote, and removes when it is made again\n")
    responses = os.path.join(m.world, "responses.jsonl")
    if shaped:
        made = owner_shaped(source, int(shaped.group(1)), responses)
        n, tabs = made["items"], made["locations"]
    else:
        tabs = module.responses(bodies, n, responses)
        made = {"items": n, "tabs": tabs}
    done = subprocess.run([m.programs["responses-world"], m.world, responses], env=m.env(), capture_output=True, text=True)
    if done.returncode != 0:
        fail(f"responses-world exited {done.returncode}: {done.stderr.strip()[-2000:]}")
    m.write("world", [{"world": m.world_name, **made, "commit": m.commit}])
    m.say(f"{m.world_name}: {n} items in {tabs} locations at {m.world}")


def facts_of(world):
    """The facts file of the one account a world made by `owner` holds."""
    mock = os.path.join(world, "mock")
    if not os.path.isfile(os.path.join(world, OWNED)) or not os.path.isdir(mock):
        fail(f"{world} is not the owner-shaped copy this driver made: make it with `owner owner` first")
    facts = [f for f in os.listdir(mock) if f.endswith(".db") and not f.endswith(".annotations.db")
             and f not in ("user.db", "daemon.db")]
    if len(facts) != 1:
        fail(f"{mock} holds {len(facts)} facts files, not one")
    return os.path.join(mock, facts[0])


def owner_shaped(source, n, out):
    """Write to `out` the responses of the owner-shaped world of about `n`
    items: the live pc items of the copy whose facts file is `source`,
    each location as its last fetch carried it, repeated until `n` is
    reached, every copy after the first with ids of its own for its
    items, its tabs and its characters (and a name of its own for each
    character), and the last copy cut at a location. One listing a league
    and one of the characters carry every copy, since a listing retires
    what it does not name. What it made: items, locations, copies."""
    db = sqlite3.connect(f"file:{source}?mode=ro", uri=True)
    q = lambda sql: db.execute(sql).fetchall()
    leagues = q("SELECT envelope FROM responses WHERE endpoint = 'leagues' ORDER BY id DESC LIMIT 1")
    tabs = q("""SELECT t.league, t.id, t.parent, t.idx, t.json, t.listed_json, r.endpoint, t.fetched_at
                FROM tabs t JOIN responses r ON r.id = t.listed_response
                WHERE t.realm = 'pc' AND t.removed_at IS NULL ORDER BY t.league, t.idx, t.rowid""")
    characters = q("""SELECT id, name, json, listed_json, fetched_at FROM characters
                      WHERE realm = 'pc' AND removed_at IS NULL ORDER BY rowid""")
    rows = q("""SELECT id, location_kind, location_id, socketed_in, container, json, league FROM items
                WHERE realm = 'pc' AND removed_at IS NULL ORDER BY rowid""")
    db.close()
    # each location's items as its fetch carries them: a socketed item
    # inside its holder, which counts it among its location's
    live = {r[0]: r for r in rows}
    sockets = {}
    for r in rows:
        if r[3] in live:
            sockets.setdefault(r[3], []).append(r)
    held = {}  # (kind, league or None, location id) -> container -> [(text, [ids])]
    for r in rows:
        if r[3] in live:
            continue
        gems = sockets.get(r[0], [])
        text = r[5]
        if gems:
            text = text[:-1] + ',"socketedItems":[' + ",".join(g[5] for g in gems) + "]}"
        held.setdefault((r[1], r[6] if r[1] == "stash" else None, r[2]), {}).setdefault(r[4] or "items", []).append((text, [r[0], *(g[0] for g in gems)]))
    count = {loc: sum(len(ids) for c in arrays.values() for _, ids in c) for loc, arrays in held.items()}
    per_copy = sum(count.values())
    if per_copy == 0:
        fail(f"{source} holds no live pc item")

    def plain(text):
        return {k: v for k, v in json.loads(text).items() if not k.startswith("_")}
    tab_ids = {t[1] for t in tabs}
    by_id = {(t[0], t[1]): t for t in tabs}  # a tab id can stand in two leagues
    listed = [t for t in tabs if t[6] == "stashes"]
    span = {}
    for t in listed:
        span[t[0]] = max(span.get(t[0], 0), (json.loads(t[5]).get("index") or 0) + 1)
    fetched = [t for t in tabs if t[7] is not None]
    # parents before the substashes their fetch lists
    fetched.sort(key=lambda t: t[6] != "stashes")
    locations = [("stash", t[0], t[1]) for t in fetched] + [("character", None, c[0]) for c in characters
                                                            if c[4] is not None]

    def new_id(k, old, length=None):
        return old if k == 0 else hashlib.sha256(f"{k}/{old}".encode()).hexdigest()[:length or len(old)]

    def moved(value, k):
        """A tab's JSON with every tab id in it the copy's own."""
        if isinstance(value, dict):
            return {key: moved(v, k) for key, v in value.items()}
        if isinstance(value, list):
            return [moved(v, k) for v in value]
        return new_id(k, value) if isinstance(value, str) and value in tab_ids else value

    copies, total = [], 0
    while total < n:
        k = len(copies)
        if total + per_copy <= n:
            keep = None  # the copy whole
            total += per_copy
        else:
            keep = set()
            for loc in locations:
                if total >= n:
                    break
                keep.add(loc)
                total += count.get(loc, 0)
                # a tab is reached through its parent, or the folder it sits in
                parent = by_id[loc[1:]][2] if loc[0] == "stash" else None
                while (loc[1], parent) in by_id:
                    keep.add(("stash", loc[1], parent))
                    parent = by_id[(loc[1], parent)][2]
        copies.append((k, keep))
    kept = lambda keep, *loc: keep is None or loc in keep

    with open(out, "w", encoding="utf-8") as f:
        def put(kind, params, body):
            f.write(json.dumps({"kind": kind, "params": params, "body": body}, separators=(",", ":")) + "\n")
        if leagues:
            put("leagues", {}, json.loads(leagues[0][0]))
        entries = []
        for k, keep in copies:
            for c in characters:
                if kept(keep, "character", None, c[0]):
                    entry = json.loads(c[3])
                    entry["id"], entry["name"] = new_id(k, c[0]), c[1] if k == 0 else f"{c[1]}_{k}"
                    entries.append(entry)
        put("characters", {"realm": "pc"}, {"characters": entries})
        for league in sorted({t[0] for t in tabs}):
            entries = []
            for k, keep in copies:
                top, folders = [], {}
                for t in listed:
                    if t[0] != league or not kept(keep, "stash", league, t[1]):
                        continue
                    entry = moved(json.loads(t[5]), k)
                    entry["index"] = (entry.get("index") or 0) + k * span[league]
                    # a tab in a folder is listed among the folder's children
                    if (league, t[2]) in by_id and by_id[(league, t[2])][6] == "stashes":
                        folders.setdefault(t[2], []).append(entry)
                    else:
                        top.append((t[1], entry))
                for id_, entry in top:
                    if id_ in folders:
                        entry["children"] = folders.pop(id_)
                if folders:
                    fail(f"{sum(map(len, folders.values()))} tabs of {league} sit in a folder no listing names")
                entries.extend(entry for _, entry in top)
            put("stashes", {"realm": "pc", "league": league}, {"stashes": entries})
        for k, keep in copies:
            for t in fetched:
                if not kept(keep, "stash", t[0], t[1]):
                    continue
                body = moved(plain(t[4]), k)
                if t[6] == "stashes":
                    body["index"] = (body.get("index") or 0) + k * span[t[0]]
                    params = {"realm": "pc", "league": t[0], "id": new_id(k, t[1])}
                    children = [moved(json.loads(s[5]), k) for s in tabs
                                if s[0] == t[0] and s[2] == t[1] and s[6] == "stash"
                                and kept(keep, "stash", s[0], s[1])]
                    if children:
                        body["children"] = children
                else:
                    params = {"realm": "pc", "league": t[0], "id": new_id(k, t[2]), "sub": new_id(k, t[1])}
                items = held.get(("stash", t[0], t[1]), {}).get("items", [])
                text = json.dumps({"stash": body}, separators=(",", ":"))
                text = text[:-2] + ',"items":[' + ",".join(copied(item, k, new_id) for item in items) + "]}}"
                f.write('{"kind":"stash","params":' + json.dumps(params, separators=(",", ":")) + ',"body":' + text + "}\n")
            for c in characters:
                if c[4] is None or not kept(keep, "character", None, c[0]):
                    continue
                body = plain(c[2])
                name = c[1] if k == 0 else f"{c[1]}_{k}"
                body["id"], body["name"] = new_id(k, c[0]), name
                for container, items in held.get(("character", None, c[0]), {}).items():
                    body[container] = [json.loads(copied(item, k, new_id)) for item in items]
                put("character", {"realm": "pc", "name": name}, {"character": body})
    # counted from what was written: a cut copy also carries the parents
    # and folders its tabs are reached through, and their items
    places = [loc for k, keep in copies for loc in locations if kept(keep, *loc)]
    return {"items": sum(count.get(loc, 0) for loc in places), "locations": sum(1 for loc in places if count.get(loc)),
            "fetched": len(places), "copies": len(copies), "items_a_copy": per_copy,
            "locations_a_copy": sum(1 for loc in locations if count.get(loc))}


def copied(item, k, new_id):
    """An item's text, and its socketed items', with the copy's own ids."""
    text, ids = item
    for old in ids:
        text = text.replace(old, new_id(k, old))
    return text


def owner(m):
    if m.world != os.path.join(m.worlds, "owner"):
        fail("the owner-shaped copy is the world `owner`")
    source = os.path.join(m.home, "owner", "store", "mock")
    if not os.path.isdir(source):
        fail(f"{source} is not there: the owner-shaped copy is made by the session that holds it")
    if os.path.lexists(m.world):
        m.own()
        shutil.rmtree(m.world)
    os.makedirs(m.world)
    with open(os.path.join(m.world, OWNED), "w", encoding="utf-8") as f:
        f.write("a copy audits/corpus-memory-2026-12/measure.py made of the owner-shaped store\n")
    shutil.copytree(source, os.path.join(m.world, "mock"))
    m.say(f"owner: copied to {m.world}")


ASK_NAMES = ["empty", "line", "total", "facts", "pattern", "counted", "priced", "sorted", "named"]
# `priced` again, over a scope naming every location that holds an item, then one location
SCOPED_NAMES = ["scoped", "one"]
# the example's ninth ask, which ask-times.py does not ask, as `acq` words
NAMED = ("every item ordered by name", ["--sort", "name"])


def ask_names(m):
    return m.asks or ASK_NAMES


def phases(m):
    m.fresh("phases")
    m.own()
    for state in ("derived", "kept"):
        if state == "derived":
            m.forget_kept()
        lines, _ = m.run("phases", "ask", "--ask", "all", hold=True, state=state)
        load = next(l for l in lines if l.get("checkpoint") == "load")
        m.say(f"{state}: {load['items']} items, {load['locations_derived']} locations derived, "
              f"load {load['load_ms']:.0f} ms; checkpoints read: {sum('reading' in l for l in lines)}")
    m.write("phases", [{"kept_file_bytes": m.kept_bytes()}])
    _, open_peak = m.run("phases", "open", state="open")
    peaks = {"open": open_peak}
    for state in ("derived", "kept"):
        if state == "derived":
            m.forget_kept()
        _, peaks[f"load {state}"] = m.run("phases", "load", state=state)
    for state in ("derived", "kept"):
        for name in ask_names(m):
            for workers in sorted({1, m.cores}):
                if state == "derived":
                    m.forget_kept()
                _, peaks[f"ask {name} {workers} {state}"] = m.run(
                    "phases", "ask", "--ask", name, "--workers", str(workers), state=state)
    m.write("phases", [{"peaks": peaks}])
    for name, peak in peaks.items():
        m.say(f"peak {name}: {peak / 1e6:,.1f} MB")


def warm(m):
    m.fresh("warm")
    lines, _ = m.run("warm", "warm", "--runs", str(m.runs))
    asked = [line for line in lines if line.get("warm") in ASK_NAMES]
    # the example writes ask-times.py's eight asks as requests, then the
    # ninth: each is held to what `acq` matches for its words, so the two
    # lists stay one
    asks = [*ask_times().ASKS, NAMED]
    if len(asks) != len(asked):
        fail(f"ask-times.py names {len(asks)} asks and the example {len(asked)}")
    for (name, words), line in zip(asks, asked):
        done = subprocess.run([m.programs["acq"], "--json", "search", "--realm", "pc", "--limit", "10", *words],
                              env=m.env(), stdin=subprocess.DEVNULL, capture_output=True)
        if done.returncode != 0:
            fail(f"acq search for {name} exited {done.returncode}: {done.stderr.decode(errors='replace')[-500:]}")
        matched = json.loads(done.stdout)["total"]["matched"]
        if matched != line["matched"]:
            fail(f"the example's ask {line['warm']} matched {line['matched']} where `acq` matches {matched} for "
                 f"ask-times.py's {name}: the two are not one ask")
    # the same asks on one worker, beside the crate's own choice
    # (`roadmap/briefs/layout-5.md`, decision 7): a row's section reads them
    one, _ = m.run("warm", "warm", "--runs", str(m.runs), "--workers", "1")
    for line in [*lines, *one]:
        if "warm" in line:
            on = " on one worker" if line.get("workers") == 1 else ""
            m.say(f"warm {line['warm']}{on}: {line['ms']['median']:.2f} ms "
                  f"({line['ms']['min']:.2f}–{line['ms']['max']:.2f})")


def sweep(m):
    m.fresh("sweep")
    lines, _ = m.run("sweep", "sweep", "--runs", str(m.runs))
    cells = [l for l in lines if "sweep" in l]
    least = {}
    for one in (c for c in cells if c["workers"] == 1):
        for more in (c for c in cells if c["sweep"] == one["sweep"] and c["asked"] == one["asked"] and c["workers"] > 1):
            # more workers pay where the median falls by over a tenth and the ranges do not meet
            if more["ms"]["median"] < 0.9 * one["ms"]["median"] and more["ms"]["max"] < one["ms"]["min"]:
                best = least.get(one["sweep"])
                if best is None or (one["items"], more["workers"]) < (best["items"], best["workers"]):
                    least[one["sweep"]] = {"items": one["items"], "workers": more["workers"]}
    names = sorted({c["sweep"] for c in cells})
    m.write("sweep", [{"least_paying": {name: least.get(name) for name in names}}])
    for name in names:
        found = least.get(name)
        m.say(f"sweep {name}: " + (f"more workers pay from {found['items']:,} items ({found['workers']} workers)"
                                   if found else "no scope measured where more workers pay"))


def reload(m):
    m.fresh("reload")
    lines, _ = m.run("reload", "reload", "--loads", str(RELOADS), hold=True)
    m.say(f"reload: {sum(1 for l in lines if l.get('checkpoint') == 'reload')} loads read")
    responses = os.path.join(m.world, "responses.jsonl")
    if not os.path.isfile(os.path.join(m.world, OWNED)):
        m.say("landing: the world is not this driver's, and a landing writes to it, so no tab is landed")
    elif os.path.isfile(responses):
        besides = (("--answering", "--ask", "empty"), ("--answering", "--ask", WORST_ASK), ("--idle",))
        for beside in besides:
            lines, _ = m.run("reload", "landing", "--responses", responses, "--landings", str(LANDINGS), *beside,
                             hold=True)
            m.say(f"landing {' '.join(beside)}: "
                  f"{sum(1 for l in lines if l.get('checkpoint') == 'landing')} landings read")
        for beside in (("--ask", "empty"), ("--ask", WORST_ASK), ("--idle",)):
            lines, _ = m.run("reload", "doubling", "--responses", responses, "--landings", str(DOUBLING), *beside,
                             hold=True)
            at = next(l["doubled_at"] for l in lines if "doubled_at" in l)
            m.say(f"doubling {' '.join(beside)}: "
                  f"{sum(1 for l in lines if l.get('checkpoint') == 'doubling')} landings read, "
                  f"the whole load at {at}")
        return
    else:
        m.say(f"landing: {NO_RESPONSES}, so no tab is landed")
    m.write("reload", [{"landing": None, "why": NO_RESPONSES
                        if os.path.isfile(os.path.join(m.world, OWNED)) else "the world is not this driver's"}])


def mcp(m):
    """M8's way: one `acq-mcp`, `initialize`, then `tools/call` lines, each
    timed from its write to its answer and the process read after it."""
    m.fresh("mcp")
    m.counter += 1
    n = m.counter
    err = open(os.path.join(m.raw, f"{n:03}-mcp.err"), "wb")
    started = time.perf_counter()
    child = subprocess.Popen([m.programs["acq-mcp"]], env=m.env(), stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                             stderr=err)

    def exchange(id_, method, params):
        child.stdin.write((json.dumps({"jsonrpc": "2.0", "id": id_, "method": method, "params": params}) + "\n").encode())
        child.stdin.flush()
        while True:
            line = child.stdout.readline()
            if not line:
                fail(f"acq-mcp closed its stdout before answering {method}: see {err.name}")
            msg = json.loads(line)
            if msg.get("id") == id_:
                return msg

    lines = []
    init = exchange(0, "initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                      "clientInfo": {"name": "corpus-bytes", "version": "0"}})
    if "result" not in init:
        fail(f"acq-mcp refused initialize: {init}")
    child.stdin.write(b'{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
    child.stdin.flush()
    lines.append({"checkpoint": "initialize", "reading": reading(child.pid, os.path.join(m.raw, f"{n:03}-mcp-init"))})
    for call in range(MCP_LOADS):
        membership = "live" if call % 2 == 0 else "all"
        args = {"scope": {"realm": "pc", "membership": membership}, "view": {"rows": {"limit": 0}}}
        t = time.perf_counter()
        msg = exchange(call + 1, "tools/call", {"name": "search", "arguments": args})
        ms = (time.perf_counter() - t) * 1000
        result = msg.get("result") or {}
        if result.get("isError") or "result" not in msg:
            fail(f"acq-mcp's search {call + 1} answered an error: {json.dumps(msg)[:500]}")
        total = json.loads(result["content"][0]["text"])["total"]["matched"]
        lines.append({"checkpoint": "search", "call": call + 1, "membership": membership, "matched": total, "ms": ms,
                      "reading": reading(child.pid, os.path.join(m.raw, f"{n:03}-mcp-{call + 1:03}"))})
    child.stdin.close()
    _, status, usage = os.wait4(child.pid, 0)
    err.close()
    peak = usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024)
    code = os.waitstatus_to_exitcode(status)
    m.write("mcp", [*lines, {"run": n, "command": ["acq-mcp"], "exit": code,
                             "ms": (time.perf_counter() - started) * 1000, "peak": peak, "commit": m.commit}])
    if code != 0:
        fail(f"acq-mcp exited {code}: see {err.name}")
    m.say(f"mcp: {MCP_LOADS} searches, peak {peak / 1e6:,.1f} MB")


def oneshot(m):
    """A one-shot ask as a person at a shell meets it: the release `acq`
    asks the empty query, first with no kept file, so it derives, then
    --runs times more, each from start to exit, with its peak."""
    m.fresh("oneshot")
    m.forget_kept()
    command = [m.programs["acq"], "--json", "search", "--realm", "pc", "--limit", "10"]
    for i in range(m.runs + 1):
        m.counter += 1
        err = os.path.join(m.raw, f"{m.counter:03}-oneshot.err")
        with open(err, "wb") as stderr:
            started = time.perf_counter()
            child = subprocess.Popen(command, env=m.env(), stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                     stderr=stderr)
            stdout = child.stdout.read()
            _, status, usage = os.wait4(child.pid, 0)
            ms = (time.perf_counter() - started) * 1000
        if os.waitstatus_to_exitcode(status) != 0:
            fail(f"{' '.join(command)} exited {os.waitstatus_to_exitcode(status)}: see {err}")
        matched = json.loads(stdout)["total"]["matched"]
        peak = usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024)
        m.write("oneshot", [{"oneshot": "first" if i == 0 else "warm", "ms": ms, "peak": peak, "matched": matched,
                             "commit": m.commit}])
        m.say(f"oneshot {'first' if i == 0 else 'warm'}: {ms:,.0f} ms, peak {peak / 1e6:,.1f} MB, {matched:,} matched")


# ---- the row ------------------------------------------------------------------------------------

def runs_of(path):
    """A readings file's runs: each run's lines, ending with its own
    `{"run": …}` line, and the lines no run printed, as one list each."""
    groups, lines = [], []
    if not os.path.isfile(path):
        return groups
    with open(path, encoding="utf-8") as f:
        for text in f:
            line = json.loads(text)
            lines.append(line)
            if "run" in line:
                groups.append(lines)
                lines = []
    if lines:
        groups.append(lines)
    return groups


def dirty(line):
    """A reading's three numbers: vmmap's total dirty bytes, the zones'
    allocated bytes, and footprint; with what vmmap says was swapped (on
    this Mac, compressed) beside them, and "Malloc Large (empty)"."""
    read = line["reading"]
    regions = read["vmmap"]["regions"]
    return {"dirty": regions["TOTAL"]["dirty"], "swapped": regions["TOTAL"]["swapped"],
            "zones": read["vmmap"]["zones"]["TOTAL"]["allocated"], "footprint": read["footprint"]["footprint"],
            "peak": read["footprint"]["footprint_peak"],
            "large_empty": regions.get("Malloc Large (empty)", {}).get("dirty", 0)}


def row(m, step):
    """STEPS.md's row for a world, cut from the readings `yardstick` left
    (`audits/corpus-layout-2026-12/STEPS.md` says what each cell is), and
    printed as one line of that table. It cuts only from complete
    readings: every process exited 0, the reloads are RELOADS and the
    landings LANDINGS, or none where the world holds no responses it was
    written from; anything else is refused, never a row."""
    if step is None:
        fail("row takes --step, the layout step the row is (0 to 5)")
    for name in ("phases", "warm", "reload"):
        for g in runs_of(os.path.join(m.readings, f"{name}.jsonl")):
            if "run" in g[-1] and g[-1].get("exit") != 0:
                fail(f"the readings' run {g[-1]['run']} of `{name}` exited {g[-1].get('exit')}: "
                     "run `yardstick` again")

    def shown(ms):
        return f"{ms:.2f}" if ms < 10 else f"{ms:.1f}" if ms < 100 else f"{ms:,.0f}"

    def spread(ms):
        return f"{shown(ms['median'])} ({shown(ms['min'])}–{shown(ms['max'])})"

    def mb(n):
        return f"{n / 1e6:,.0f}"

    phases_runs = runs_of(os.path.join(m.readings, "phases.jsonl"))
    held = next((g for g in phases_runs if g[-1].get("state") == "kept" and "--hold" in g[-1].get("command", [])), None)
    if held is None:
        fail(f"{m.readings} holds no held kept run of `phases`: run `yardstick` first")
    at = {l["checkpoint"]: dirty(l) for l in held if l.get("checkpoint") in ("open", "load", "ids")}
    items = next(l["items"] for l in held if l.get("checkpoint") == "load")
    gone = next((l for l in held if "gone" in l), {"gone": {}, "distinct": 0})
    commits = {g[-1]["commit"] for g in phases_runs if "commit" in g[-1]}
    loads = {"kept": [], "derived": []}
    for g in phases_runs:
        state = g[-1].get("state")
        for l in g:
            if l.get("checkpoint") == "load" and state in loads:
                loads[state].append(l["load_ms"])

    def a_item(a, b, key):
        return round((at[b][key] - at[a][key]) / items)
    warm_lines = [l for g in runs_of(os.path.join(m.readings, "warm.jsonl")) for l in g if "warm" in l]
    # the crate's own choice of workers is the row's; one worker is its section's
    warm_by = {l["warm"]: l for l in warm_lines if l.get("workers") is None}
    warm_one = {l["warm"]: l for l in warm_lines if l.get("workers") == 1}
    commits |= {g[-1]["commit"] for g in runs_of(os.path.join(m.readings, "warm.jsonl")) if "commit" in g[-1]}
    shots = [l for g in runs_of(os.path.join(m.readings, "oneshot.jsonl")) for l in g if "oneshot" in l]
    commits |= {l["commit"] for l in shots}
    reload_runs = runs_of(os.path.join(m.readings, "reload.jsonl"))
    reloads = [dirty(l) for g in reload_runs for l in g if l.get("checkpoint") == "reload"]
    def beside(name, idle, ask="empty"):
        """A landing run's readings, each with the ask `ask` answering over
        the corpus before it (`empty` where a line names none), or with
        that corpus held idle; and the landing the run's tables doubled
        at, where it says one."""
        runs = [g for g in reload_runs
                if any(l.get("checkpoint") == name and bool(l.get("idle")) == idle
                       and (idle or (l.get("answering") and (l.get("ask") or "empty") == ask)) for l in g)]
        read = [dirty(l) for g in runs for l in g if l.get("checkpoint") == name]
        at = next((l["doubled_at"] for g in runs for l in g if "doubled_at" in l), None)
        return read, at
    landings, _ = beside("landing", False)
    idle_landings, _ = beside("landing", True)
    doublings, doubled_at = beside("doubling", False)
    idle_doublings, idle_doubled_at = beside("doubling", True)
    worst_landings, _ = beside("landing", False, WORST_ASK)
    worst_doublings, worst_doubled_at = beside("doubling", False, WORST_ASK)
    no_landing = next((l["why"] for g in reload_runs for l in g if l.get("landing", 0) is None), None)
    commits |= {g[-1]["commit"] for g in reload_runs if "commit" in g[-1]}
    if len(commits) != 1:
        fail(f"the readings are of {len(commits)} commits, {sorted(commits)}: run `yardstick` again")
    # readings taken before the scoped cells were asked hold neither, and
    # their cells say so; one without the other is no complete reading
    scoped = [a for a in SCOPED_NAMES if a in warm_by]
    missing = [a for a in ASK_NAMES + (SCOPED_NAMES if scoped else []) if a not in warm_by] + \
        (["oneshot"] if len(shots) < 2 else []) + \
        (["reload"] if not reloads else [])
    if missing:
        fail(f"the readings lack {', '.join(missing)}: run `yardstick` first")
    if len(reloads) != RELOADS:
        fail(f"the readings hold {len(reloads)} reloads where a row reads {RELOADS}: run `yardstick` again")
    if not (len(landings) == LANDINGS or (not landings and no_landing == NO_RESPONSES)):
        fail(f"the readings hold {len(landings)} landings beside an ask where a row reads {LANDINGS}"
             + (f" ({no_landing})" if no_landing else "") + ": run `yardstick` again")
    for read, what in ((idle_landings, "an idle corpus"), (worst_landings, f"`{WORST_ASK}`")):
        if landings and len(read) != LANDINGS:
            fail(f"the readings hold {len(read)} landings beside {what} where a row reads "
                 f"{LANDINGS}: run `yardstick` again")
    for read, whole in ((doublings, doubled_at), (idle_doublings, idle_doubled_at),
                        (worst_doublings, worst_doubled_at)):
        if landings and (whole is None or len(read) != whole):
            fail(f"the readings hold {len(read)} doubling landings and no whole load read after them: "
                 "run `yardstick` again")

    def worst(readings):
        """The most of dirty with what was swapped, and the most peak
        footprint, of a process's readings, in MB."""
        return (f"{mb(max(r['dirty'] + r['swapped'] for r in readings))} with swapped, "
                f"peak {mb(max(r['peak'] for r in readings))}")

    most = max(reloads, key=lambda r: r["dirty"])
    reloaded = f"{mb(reloads[0]['dirty'])} / {mb(most['dirty'])} ({mb(most['large_empty'])} Large empty"
    swapped = max(r["swapped"] for r in reloads)
    reloaded += f", {mb(swapped)} swapped; {worst(reloads)})" if swapped else f"; {worst(reloads)})"
    def cut(readings, what):
        most = max(readings, key=lambda r: r["dirty"])
        return f"{mb(most['dirty'])} ({len(readings)} {what}" + \
            (f", {mb(most['swapped'])} swapped" if most["swapped"] else "") + f"; {worst(readings)})"
    if landings:
        landed = f"{cut(landings, 'landings')}; {WORST_ASK} {cut(worst_landings, 'landings')}; " \
            f"idle {cut(idle_landings, 'landings')}"
        whole = 'landings, the last a whole load'
        doubled = f"{cut(doublings, whole)}; {WORST_ASK} {cut(worst_doublings, whole)}; " \
            f"idle {cut(idle_doublings, whole)}"
    else:
        landed = doubled = f"none: {no_landing}"
    first, warm_shots = shots[0], [s["ms"] for s in shots[1:]]
    gone_cell = f"{gone['distinct']:,} ({sum(k['id_bytes'] for k in gone['gone'].values()) / 1e6:,.2f} MB of ids)"
    cells = [
        step, f"`{commits.pop()}`", m.world_name, f"{items:,}",
        f"{a_item('open', 'load', 'dirty'):,} / {a_item('open', 'load', 'zones'):,}",
        f"{a_item('load', 'ids', 'dirty'):,} / {a_item('load', 'ids', 'zones'):,}",
        gone_cell,
        *(spread(warm_by[a]["ms"]) for a in ASK_NAMES),
        *(spread(warm_by[a]["ms"]) if scoped else "–" for a in SCOPED_NAMES),
        f"{shown(statistics.median(loads['kept']))} / {shown(statistics.median(loads['derived']))}",
        f"{shown(first['ms'])} / {shown(statistics.median(warm_shots))} "
        f"({shown(min(warm_shots))}–{shown(max(warm_shots))})",
        reloaded, landed, doubled,
    ]
    print("| " + " | ".join(str(c) for c in cells) + " |")
    print()
    asked_one = [a for a in ASK_NAMES + SCOPED_NAMES if a in warm_one]
    if asked_one:
        print("On one worker: " + "; ".join(f"`{a}` {spread(warm_one[a]['ms'])}" for a in asked_one) + ".")
    else:
        print("On one worker: none, the readings were taken before `warm` asked so.")
    print()
    where(m, held, items, a_item("open", "ids", "dirty"), a_item("open", "ids", "zones"))


# the `bytes` reading's tables but the ids' strings: what a world `owner-<n>`
# holds once, where the owner-shaped copies it repeats would each hold their own
TABLES_BUT_IDS = ("strings, words", "strings, headers", "strings, templates", "strings, shown", "strings, texts",
                  "lines", "properties", "lists", "sockets", "classes, categories and unread")
WHERE = (("The tables, but the ids", TABLES_BUT_IDS),
         ("The strings that are ids", ("strings, ids",)),
         ("Bodies, fixed rows", ("bodies, fixed rows",)),
         ("Bodies, runs", ("bodies, runs",)),
         ("Bodies, what a location and some items say", ("bodies, what their location and some items say",)),
         ("Placements, price columns", ("placements, price columns",)),
         ("Placements, the rest", ("placements, the rest",)),
         ("Holdings", ("holdings and where each item lies",)),
         ("Index of ids", ("index of ids",)))


def where(m, held, items, dirty_an_item, zones_an_item):
    """Where the bytes are, by the tables' and the columns' lengths (the
    example's `bytes` reading of the held kept run of `phases`), in MB;
    and, for a world `owner-<n>`, the ceiling: what is held an item, the
    index of ids with it, with
    the tables counted once a copy of the owner-shaped copy, by the
    lengths, the zones and dirty, the copies read as the world's items
    over `owner`'s under the same --out. The ids' strings are each copy's
    own, so they are counted as they are, never multiplied."""
    read = next((l["bytes"] for l in held if "bytes" in l), None)
    if read is None:
        fail(f"{m.readings}'s held kept run of `phases` holds no `bytes` reading: run `yardstick` again")
    known = {k for _, keys in WHERE for k in keys} | {"what left"}
    if set(read) - known:
        fail(f"the `bytes` reading names {sorted(set(read) - known)}, which this table does not place")
    print("| | MB |")
    print("| --- | ---: |")
    for name, keys in WHERE:
        print(f"| {name} | {sum(read.get(k, 0) for k in keys) / 1e6:,.2f} |")
    total = sum(v for k, v in read.items() if k != "what left")
    print(f"| **All, B an item** | **{total / items:,.0f}** |")
    if not re.fullmatch(r"owner-\d+", m.world_name):
        return
    owner = os.path.join(m.out, "readings", "owner", "phases.jsonl")
    counted = [l["items"] for g in runs_of(owner) for l in g if l.get("checkpoint") == "load" and "items" in l] \
        if os.path.isfile(owner) else []
    if not counted:
        print(f"\nThe ceiling: no readings of `owner` under {m.out} say how many items a copy holds.")
        return
    copies = items / counted[0]
    tables = sum(read.get(k, 0) for k in TABLES_BUT_IDS)
    more = tables * (copies - 1) / items
    print(f"\nThe ceiling: {copies:,.1f} copies of {counted[0]:,} items; the tables but the ids, "
          f"{tables / 1e6:,.2f} MB, counted once a copy are {tables * copies / 1e6:,.0f} MB, {more:,.0f} B an item "
          f"more: {total / items + more:,.0f} by the lengths, {zones_an_item + more:,.0f} by the zones, "
          f"{dirty_an_item + more:,.0f} by dirty.")


def main():
    args = sys.argv[1:]
    out, worlds, asks, runs, row_step, words = None, None, None, 11, None, []
    while args:
        word = args.pop(0)
        if word == "--out" and args:
            out = args.pop(0)
        elif word == "--worlds" and args:
            worlds = args.pop(0)
        elif word == "--asks" and args:
            asks = args.pop(0).split(",")
        elif word == "--runs" and args and args[0].isdigit() and int(args[0]) >= 1:
            runs = int(args.pop(0))
        elif word == "--step" and args:
            row_step = args.pop(0)
        else:
            words.append(word)
    if len(words) != 2 or words[0] not in STEPS or not out:
        sys.exit(__doc__)
    step, name = words
    if name.isdigit():
        name = f"w{name}"
    # `world` and `owner` run no example and read no peak, so they make a
    # world on a system without wait4 (Windows) as on any other
    if step not in ("world", "owner") and not hasattr(os, "wait4"):
        fail("this platform has no wait4, which each run's peak is read from")
    m = Measure(out, name, worlds)
    m.asks, m.runs = asks, runs
    if step == "row":
        return row(m, row_step)
    m.build()
    if step == "world":
        world(m)
    elif step == "owner":
        owner(m)
    elif step == "all":
        for each in (phases, warm, sweep, reload, mcp, oneshot):
            each(m)
    elif step == "yardstick":
        for each in (phases, warm, oneshot, reload):
            each(m)
    else:
        {"phases": phases, "warm": warm, "sweep": sweep,
         "reload": reload, "mcp": mcp, "oneshot": oneshot}[step](m)


if __name__ == "__main__":
    main()
