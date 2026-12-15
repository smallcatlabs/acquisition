#!/usr/bin/env python3
"""C229's bar read on the programs a user leaves running (`roadmap/briefs/layout-6.md`):
`acq web`, `acq-mcp` and `acq-desktop`, each driven through its own surface as a
user's client drives it, its process read from outside by the system's own
count, which each reading names (`count`): on macOS as `measure.py` reads the
example's (`vmmap --summary` and `footprint`, imported from it), on Linux
/proc's `smaps_rollup` and `status`, on Windows PowerShell's `Get-Process`.
Standard library alone; it joins no gate stage, and `resident_test.py` beside
it checks what it parses. Take each reading alone on the machine (C185), on
macOS under `caffeinate -i`. Linux and Windows are written, not yet run.

    python3 -I audits/corpus-memory-2026-12/resident.py PROGRAM PHASE WORLD --out DIR [--runs N] [--landings N] [--ask A] [--idle S]

  PROGRAM is `web` (`acq web --no-browser`, asked by GET `search` with the
  form's fields and `Accept: application/json`), `mcp` (`acq-mcp`, JSON-RPC
  `tools/call search` on its stdio) or `desktop` (`acq-desktop --no-window`,
  asked by POST `ask` with the body its page's `ask.js` sends), each the tree's
  release build at `target/release`, beside the example `corpus-bytes` that
  changes a store: BUILD makes them, and the driver refuses one that is
  missing or older than a file its build read.
  PHASE is one of:
    asks     the program started, read; its first search (`empty`), read: what
             it holds; then the yardstick's asks (`corpus-bytes.rs`, `asks`)
             in turns, the first turn untimed and --runs timed (default 11),
             each the client's whole wait; the desktop also asks each again at
             once, which it answers from what it kept; under --idle S, read
             again with no ask at 10, 30, 60, 120 and 300 s after the asks,
             each up to S: what the allocator gives back idle
    reload   40 searches that each make it load again (membership `live` and
             `all` by turns), read after each; the desktop's holder is of one
             membership, so it has none and says so
    landing  its first search, then the example `corpus-bytes landing`
             (--landings, default 40) changes one tab of the store a landing
             at a time, each then a search, read after it
    alone    as `landing`, by `corpus-bytes doubling --idle` (32): texts that
             grow the tables until a landing's corpus is a whole load, which is
             the landing the example marks whole
    worst    as `alone`, each landing staged (`stage`): `named` asked again
             and again from before the example records it; the moment the
             record is in the store, `empty` sent, which makes the program
             load; `named` asked on until both have answered. Each ask's
             start and end are written, so the reading shows what answered
             while the load ran and what waited for it
    sample   its first search, then the ask --ask names (default `named`;
             the desktop's `evaluated`, `line` and `named` by turns) again
             and again while `sample` reads the process for ten
             seconds: the samples under the program's handler of a search
             and, within them, under the search's own call
  WORLD is a store directory, absolute, beneath ~/.cache/acq-investigation: a copy,
  since every phase that lands writes to it.

Each reading begins when the load average's first figure is under 2, or after
twenty minutes with the load said; Windows keeps no load average, and there a
reading begins at once and says it was not settled. Every program runs in the world named and
reaches no daemon: `ACQ_PROVIDER=mock`, `ACQ_NO_SPAWN=1`, `ACQ_NO_KEYRING=1`,
the store the world, the log under DIR, no other `ACQ_*` nor `MIMALLOC_*` of
the caller's. It is stopped by its pid when the phase ends, or fails (`stop`
says how on each system). It writes DIR/readings/<program>-<world>-<phase>.jsonl, a line a
reading or an ask, and DIR/raw/ as `measure.py` does; it prints a summary in
MB and ms. No id, name or note of an item is written: counts, bytes and times.
"""
import importlib.util
import json
import os
import pathlib
import queue
import re
import signal
import sqlite3
import statistics
import subprocess
import sys
import threading
import time
import urllib.parse
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
HERE = os.path.realpath(os.path.expanduser("~/.cache/acq-investigation"))
# the worlds every reading is copied from, never driven themselves: the
# measurement copy of the owner's store, and the yardstick's worlds
KEPT = [os.path.realpath(os.path.join(HERE, "owner")), os.path.realpath(os.path.join(HERE, "steps", "worlds"))]
spec = importlib.util.spec_from_file_location("measure", os.path.join(os.path.dirname(__file__), "measure.py"))
measure = importlib.util.module_from_spec(spec)
spec.loader.exec_module(measure)

LIFE = '"# to maximum Life"'
# the yardstick's asks (corpus-bytes.rs, `asks`): (name, text, view), the view
# the rows view's sort and desc, or a count's key
ASKS = [("empty", "", {}), ("line", f"{LIFE}>=90", {}), ("total", "pseudo.total_ele_res>=80", {}),
        ("facts", "rarity=rare ilvl>=84", {}), ("pattern", 'text~"explo(de|sion)s?"', {}),
        ("counted", "", {"count": "class"}), ("priced", "has:priced", {}),
        ("sorted", f"{LIFE}>=90", {"sort": f"line({LIFE}).arg1", "desc": True}),
        ("named", "", {"sort": "name"})]
# the rows a desktop page asks for: about a list pane's height
DESKTOP_ROWS = 40


def fail(message):
    sys.exit(f"resident: {message}")


# what makes the executables the driver runs, from the tree
BUILD = "cargo build --release --workspace && cargo build --release -p acquisition-search --example corpus-bytes"


def built(path):
    """`path`, refused where it is missing or older than a file its build
    read, by the dep-info cargo writes beside it (`<path>.d`). Not by its
    age against the programs: cargo leaves an executable it need not
    remake untouched, so an example older than `acq` can be current."""
    exe = path + (".exe" if os.name == "nt" else "")
    if not os.path.isfile(exe) or not os.path.isfile(path + ".d"):
        fail(f"{exe} is not built: build it from the tree with `{BUILD}`")
    with open(path + ".d", encoding="utf-8") as f:
        rule = f.readline()
    made = os.path.getmtime(exe)
    sources = re.split(r"(?<!\\) ", rule.split(": ", 1)[1].strip())
    stale = [s for s in (s.replace("\\ ", " ") for s in sources) if not os.path.exists(s) or os.path.getmtime(s) > made]
    if stale:
        fail(f"{exe} is older than {len(stale)} file(s) it was built from, {stale[0]} first: "
             f"build it again with `{BUILD}`")
    return exe


def env(world, logs):
    e = {k: v for k, v in os.environ.items() if not k.startswith(("ACQ_", "MIMALLOC_"))}
    e.update(ACQ_PROVIDER="mock", ACQ_NO_SPAWN="1", ACQ_NO_KEYRING="1", ACQ_STORE_DIR=world, ACQ_LOG_DIR=logs)
    return e


class Program:
    """One program over one world, asked through its surface."""

    def __init__(self, kind, world, out, raw):
        """Spawned, and nothing more: whoever holds it stops it, from here."""
        self.kind, self.raw = kind, raw
        line = {"web": ["acq", "web", "--no-browser"], "mcp": ["acq-mcp"],
                "desktop": ["acq-desktop", "--no-window"]}[kind]
        line[0] = built(os.path.join(ROOT, "target", "release", line[0]))
        self.err = open(os.path.join(raw, f"{kind}.err"), "ab")
        self.child = subprocess.Popen(line, env=env(world, os.path.join(out, "logs")), stdin=subprocess.PIPE,
                                      stdout=subprocess.PIPE, stderr=self.err)
        self.pid = self.child.pid
        self.lock, self.waiting, self.next_id = threading.Lock(), {}, 0

    def begin(self):
        """Its surface opened: `acq-mcp` initialized, a listener's address read."""
        kind = self.kind
        if kind == "mcp":
            threading.Thread(target=self.replies, daemon=True).start()
            self.rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                    "clientInfo": {"name": "resident", "version": "0"}})
            self.child.stdin.write(b'{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
            self.child.stdin.flush()
        else:
            self.url = self.child.stdout.readline().decode().strip()
            if not self.url.startswith("http://127.0.0.1"):
                fail(f"{kind} printed no loopback address first: {self.url!r}")
            self.origin = "/".join(self.url.split("/")[:3])
        self.league = None

    # ---- the three surfaces
    def replies(self):
        for line in self.child.stdout:
            msg = json.loads(line)
            if "id" in msg and msg["id"] in self.waiting:
                self.waiting.pop(msg["id"]).put(msg)

    def rpc(self, method, params):
        with self.lock:
            self.next_id += 1
            n, box = self.next_id, queue.Queue()
            self.waiting[n] = box
            self.child.stdin.write((json.dumps({"jsonrpc": "2.0", "id": n, "method": method, "params": params})
                                    + "\n").encode())
            self.child.stdin.flush()
        msg = box.get(timeout=600)
        if "result" not in msg or msg["result"].get("isError"):
            fail(f"acq-mcp answered {method} with an error: {json.dumps(msg)[:400]}")
        return msg["result"]

    def tool(self, name, args):
        return json.loads(self.rpc("tools/call", {"name": name, "arguments": args})["content"][0]["text"])

    def http(self, path, body=None):
        request = urllib.request.Request(self.url + path, data=body, headers={"Accept": "application/json"})
        if body is not None:
            request.add_header("Content-Type", "application/json")
            request.add_header("Origin", self.origin)
        with urllib.request.urlopen(request, timeout=600) as reply:
            return json.loads(reply.read())

    def window(self, acts, address=""):
        return self.http("ask", json.dumps({"address": address, "acts": acts,
                                            "rows": {"at": {"row": 0}, "count": DESKTOP_ROWS}}).encode())

    # ---- one ask, as each surface spells it: the client's wait in ms, and the count it matched
    def ask(self, name, membership="live", places=None):
        text, view = next((t, v) for n, t, v in ASKS if n == name)
        started = time.perf_counter()
        if self.kind == "mcp":
            args = {"query": {"text": text}, "scope": {"realm": "pc", "membership": membership}}
            args["view"] = {"counts": {"keys": [view["count"]]}} if "count" in view else \
                {"rows": {"limit": 10, **{k: view[k] for k in ("sort", "desc") if k in view}}}
            if places is not None:
                args["scope"]["places"] = places
            answer = self.tool("search", args)
            matched = answer["total"]["matched"]
        elif self.kind == "web":
            fields = [("text", text), ("realm", "pc"), ("membership", membership)]
            fields += [("view.count", view["count"])] if "count" in view else [("view.limit", "10")]
            fields += [("view.sort", view["sort"])] if "sort" in view else []
            fields += [("view.desc", "true")] if view.get("desc") else []
            answer = self.http("search?" + urllib.parse.urlencode(fields))
            matched = answer["total"]["matched"]
        else:
            document = self.window(self.desktop_acts(name), self.address)
            matched = document["body"]["drawn"]["items"] if "drawn" in document["body"] else None
        return (time.perf_counter() - started) * 1000, matched

    def desktop_acts(self, name):
        """The window's ask equal to the yardstick's, where it has one: the
        query box's text, and a column's head clicked for an order."""
        text, view = next((t, v) for n, t, v in ASKS if n == name)
        if "count" in view:
            return None
        acts = [{"on": {"search": self.search, "act": {"edit": {"input": "query", "text": text}}}}]
        if "sort" in view:
            acts.append({"on": {"search": self.search, "act": {"order": {"column": view["sort"]}}}})
        return acts

    def stand(self):
        """The desktop window stood in the pc league holding most items, its
        list one list under one head: the address every ask is made from. A
        window stands in one league, so its asks are of that league's items;
        each league's count is returned, never its name."""
        counts = []
        for league in self.window([])["leagues"]:
            if league["realm"] == "pc":
                stood = self.window([{"league": {"realm": "pc", "name": league["name"]}}])
                counts.append((stood["body"]["drawn"]["items"], league["name"]))
        if not counts:
            fail("the desktop window lists no pc league")
        _, name = max(counts)
        stood = self.window([{"league": {"realm": "pc", "name": name}}])
        self.search = stood["search"]
        stood = self.window([{"on": {"search": self.search, "act": {"by": "item"}}}], stood["address"])
        self.address = stood["address"]
        return sorted((items for items, _ in counts), reverse=True)

    def read(self, stem):
        return reading(self.pid, os.path.join(self.raw, stem))

    def stop(self):
        """Stopped by its pid: `acq-mcp` by its stdin closed, then on macOS
        and Linux SIGINT as Ctrl-C, on Windows TerminateProcess (its exit
        is then 1, not a clean one), then a kill."""
        if self.child.poll() is None:
            if self.kind == "mcp":
                self.child.stdin.close()
                try:
                    self.child.wait(timeout=20)
                except subprocess.TimeoutExpired:
                    pass
        if self.child.poll() is None:
            if os.name == "posix":
                self.child.send_signal(signal.SIGINT)
            else:
                self.child.terminate()
            try:
                self.child.wait(timeout=20)
            except subprocess.TimeoutExpired:
                self.child.kill()
                self.child.wait()
        self.err.close()
        return self.child.returncode


def settle():
    """The load average's first figure, once under 2 or after twenty
    minutes; None where the system keeps none (Windows), which is not
    settled."""
    if not hasattr(os, "getloadavg"):
        return None
    started = time.time()
    while True:
        load = os.getloadavg()[0]
        if load < 2 or time.time() - started > 1200:
            return load
        time.sleep(15)


# ---- the process's memory, by each system's own count: `dirty` is what the
# bar reads, `swapped` what was paged out beside it (None where `dirty`
# already counts it), `peak` the most it held; `count` names them

def kb(text, field):
    """A `Field:   N kB` line of /proc, in bytes."""
    m = re.search(rf"^{field}:\s+(\d+) kB$", text, re.M)
    if not m:
        fail(f"no `{field}` line in what /proc printed")
    return int(m.group(1)) * 1024


def linux_reading(status, rollup):
    """/proc/<pid>/status and /proc/<pid>/smaps_rollup, as printed."""
    return {"count": "Linux: smaps_rollup's Private_Dirty, its Swap beside; status's VmHWM as the peak",
            "dirty": kb(rollup, "Private_Dirty"), "swapped": kb(rollup, "Swap"), "peak": kb(status, "VmHWM"),
            "rss": kb(status, "VmRSS")}


# Windows' reading is PowerShell's Get-Process, not psapi through ctypes: one
# command and a JSON line, which this file's check parses on any system,
# against a struct, a handle and its close that only Windows could run
WINDOWS = ("Get-Process -Id {pid} | Select-Object PrivateMemorySize64,PeakWorkingSet64,WorkingSet64"
           " | ConvertTo-Json -Compress")


def windows_reading(text):
    """What WINDOWS printed."""
    got = json.loads(text)
    return {"count": "Windows: Get-Process's PrivateMemorySize64 (private bytes, what was paged out in it); "
                     "PeakWorkingSet64 as the peak",
            "dirty": got["PrivateMemorySize64"], "swapped": None, "peak": got["PeakWorkingSet64"],
            "rss": got["WorkingSet64"]}


def reading(pid, stem):
    """The process read now, what the system printed kept under `stem`."""
    if sys.platform == "darwin":
        return {"count": "macOS: vmmap's total dirty, its swapped beside; footprint's peak",
                **measure.dirty({"reading": measure.reading(pid, stem)})}
    if sys.platform.startswith("linux"):
        texts = []
        for name in ("status", "smaps_rollup"):
            with open(f"/proc/{pid}/{name}", encoding="utf-8") as f:
                texts.append(f.read())
            with open(f"{stem}.{name}.txt", "w", encoding="utf-8") as f:
                f.write(texts[-1])
        return linux_reading(*texts)
    if sys.platform == "win32":
        done = subprocess.run(["powershell", "-NoProfile", "-Command", WINDOWS.format(pid=pid)],
                              capture_output=True, text=True)
        with open(f"{stem}.get-process.json", "w", encoding="utf-8") as f:
            f.write(done.stdout + done.stderr)
        if done.returncode != 0:
            fail(f"Get-Process -Id {pid} exited {done.returncode}: see {stem}.get-process.json")
        return windows_reading(done.stdout)
    fail(f"this driver knows no count of a process's memory on {sys.platform}")


def spread(ms):
    if not ms:
        return None
    return {"median": statistics.median(ms), "min": min(ms), "max": max(ms)}


def mb(n):
    return round(n / 1e6)


class Example:
    """`corpus-bytes landing|doubling --hold` over the world: each checkpoint
    held until the program has answered over the store it left."""

    def __init__(self, mode, world, landings, log):
        responses = os.path.join(world, "responses.jsonl")
        if not os.path.isfile(responses):
            fail(f"{world} holds no responses.jsonl, so no tab can be landed in it")
        line = [built(os.path.join(ROOT, "target", "release", "examples", "corpus-bytes")), mode, world,
                "--responses", responses, "--landings", str(landings), "--hold", *(["--idle"] if mode == "doubling" else [])]
        self.err = open(log, "ab")
        self.child = subprocess.Popen(line, env=env(world, os.path.dirname(log)), stdin=subprocess.PIPE,
                                      stdout=subprocess.PIPE, stderr=self.err)

    def next(self):
        """Its next checkpoint, at which it waits for `go`; None at its end."""
        for raw_line in self.child.stdout:
            line = json.loads(raw_line)
            if "checkpoint" in line:
                return line
        return None

    def go(self):
        self.child.stdin.write(b"\n")
        self.child.stdin.flush()

    def stop(self):
        if self.child.poll() is None:
            self.child.stdin.close()
            try:
                self.child.wait(timeout=600)
            except subprocess.TimeoutExpired:
                self.child.kill()
                self.child.wait()
        self.err.close()
        return self.child.returncode


def facts_version(world):
    """The world's facts' `PRAGMA data_version` as it stands, on a
    connection of its own that only reads: it moves when another
    connection commits there, so it tells the moment the example's record
    lands, and reads nothing of the schema."""
    mock = os.path.join(world, "mock")
    names = [n for n in os.listdir(mock) if n.endswith(".db") and not n.endswith(".annotations.db")]
    if len(names) != 1:
        fail(f"{mock} holds {len(names)} facts files, not one")
    con = sqlite3.connect(pathlib.Path(mock, names[0]).as_uri() + "?mode=ro", uri=True)
    return lambda: con.execute("PRAGMA data_version").fetchone()[0]


IN_FLIGHT = 0.02


def stage(p, example, facts):
    """One landing of `worst`, staged so the order is known: `named` asked
    again and again, one answered and the next in flight; the example let go, so it records the
    next landing; the moment that record is in the facts, the ask that
    makes the program load (`empty`) sent; `named` asked on until that ask
    is answered and the `named` then in flight has answered. Returns the
    load's ask and, by the driver's clock in ms from the let-go, when the
    record landed and when each ask began and ended."""
    stop, named, asking, failed = threading.Event(), [], [None], []

    def again():
        # an ask that fails ends the asking and is the stage's failure:
        # the stage waits on `named`, and would wait for ever on an asker
        # that died
        try:
            while not stop.is_set():
                asking[0] = began = time.perf_counter()
                p.ask("named")
                asking[0] = None
                named.append((began, time.perf_counter()))
        except BaseException as e:  # SystemExit of `fail` among them
            failed.append(e)
    asker = threading.Thread(target=again)
    asker.start()
    try:
        # let go once a `named` has been in flight 20 ms, or half the last
        # one's time where that is less, so it has its corpus before the
        # landing as the record lands, some ms after
        staged = time.perf_counter()
        while not (named and asking[0] and
                   time.perf_counter() - asking[0] > min(IN_FLIGHT, (named[-1][1] - named[-1][0]) / 2)):
            if failed:
                fail(f"`named` failed before the landing was staged: {failed[0]}")
            if time.perf_counter() - staged > 600:
                fail("no `named` was answered and asked again in ten minutes")
            time.sleep(0.0005)
        before = facts()
        let_go = time.perf_counter()
        example.go()
        while facts() == before:
            if time.perf_counter() - let_go > 600:
                fail("the example recorded no landing in ten minutes")
            time.sleep(0.0005)
        landed = began = time.perf_counter()
        ms, matched = p.ask("empty")
        ended = time.perf_counter()
    finally:
        stop.set()
        asker.join()
    if failed:
        fail(f"`named` failed beside the load: {failed[0]}")

    def at(t):
        return round((t - let_go) * 1000, 1)
    return {"ms": ms, "matched": matched, "landed_at": at(landed), "load_at": [at(began), at(ended)],
            "named_at": [[at(b), at(e)] for b, e in named if e > let_go]}


def overlaps(r):
    """Of a staged landing, the `named` answering as the load's ask began,
    and those begun while it ran."""
    began, ended = r["load_at"]
    return ([n for n in r["named_at"] if n[0] < began < n[1]],
            [n for n in r["named_at"] if began < n[0] < ended])


def places_of(p):
    """Every location that holds an item, as `acq-mcp`'s tools list them
    (`leagues`, `tabs`, `characters`), and the corpus's first item's, which
    the first row of `empty` names: `scoped`'s and `one`'s scopes."""
    places = []
    for league in p.tool("leagues", {"stored": True})["leagues"]:
        if league["realm"] == "pc" and league["held"]["tabs"]:
            for tab in p.tool("tabs", {"league": league["id"], "expand": True})["rows"]:
                if tab["item_count"]:
                    places.append({"kind": "stash", "id": tab["id"], "league": league["id"]})
    for character in p.tool("characters", {"realm": "pc", "expand": True})["rows"]:
        if character["item_count"]:
            places.append({"kind": "character", "id": character["name"]})
    first = p.tool("search", {"query": {"text": ""}, "scope": {"realm": "pc"}, "view": {"rows": {"limit": 1}}})
    place = first["rows"][0]["place"]
    one = {"kind": place["kind"], "id": place["id"], **({"league": place["league"]} if place["kind"] == "stash" else {})}
    return places, [one]


# the frames `shares` counts, as `sample` prints Rust's v0 names: each
# program's handler of a search; within it, the search crate's own frames,
# `acq web`'s table block (`cut`), which asks the search again, the store's
# read of the leagues it holds, which the window makes at every ask, and the
# window's places counted under the query and values made for its rows, which
# it keeps for an equal ask and makes again for another
HANDLER = re.compile(r"3web8blocking|6Window3ask|6AcqMcp6search")
COUNTED = {"search": "acquisition_search", "web block": re.compile(r"3web3cut"),
           "leagues read": re.compile(r"17acquisition_store15leagues_held_in"),
           "places counted": re.compile(r"7Counted2of"), "values made": re.compile(r"6Values2of")}


def crate_of(frame):
    """The crate a v0 name's path begins in: its first `Cs<hash>_<len><name>`."""
    m = re.search(r"Cs[0-9A-Za-z]+_(\d+)", frame)
    return frame[m.end():m.end() + int(m.group(1))] if m else None


def counted(kind, frame):
    pattern = COUNTED[kind]
    return crate_of(frame) == pattern if isinstance(pattern, str) else bool(pattern.search(frame))


def shares(path):
    """Of a `sample` call graph, the samples under each program's handler of
    a search and, within them, under each of COUNTED, each counted at its
    outermost frame."""
    counts = dict.fromkeys(["handler", *COUNTED], 0)
    stack = []
    with open(path, encoding="utf-8", errors="replace") as f:
        for text in f:
            m = re.match(r"^([\s+!:|]*)(\d+)\s+(\S.*)$", text)
            if not m or "Thread_" in text:
                continue
            depth, n, frame = len(m.group(1)), int(m.group(2)), m.group(3)
            while stack and stack[-1][0] >= depth:
                stack.pop()
            inside = {kind for _, kinds in stack for kind in kinds}
            here = set()
            if "handler" not in inside and HANDLER.search(frame):
                here.add("handler")
            # a frame that names the handler is the handler's, though it be
            # the search's (the window's ask runs inside the search's `reread`)
            if "handler" in inside and not HANDLER.search(frame):
                here |= {kind for kind in COUNTED if kind not in inside and counted(kind, frame)}
            for kind in here:
                counts[kind] += n
            stack.append((depth, here))
    return counts


def run(kind, phase, world, out, runs, landings, ask="named", idle=0):
    label = f"{kind}-{os.path.basename(world)}-{phase}" + (f"-{ask}" if phase == "sample" else "")
    raw = os.path.join(out, "raw", label)
    os.makedirs(raw, exist_ok=True)
    os.makedirs(os.path.join(out, "readings"), exist_ok=True)
    os.makedirs(os.path.join(out, "logs"), exist_ok=True)
    lines = []
    load = settle()
    lines.append({"phase": phase, "program": kind, "world": os.path.basename(world), "loadavg": load,
                  "commit": subprocess.run(["git", "-C", ROOT, "rev-parse", "--short", "HEAD"], capture_output=True,
                                           text=True).stdout.strip()})
    p = Program(kind, world, out, raw)
    example = None
    try:
        p.begin()
        time.sleep(1)
        lines.append({"reading": "started", **p.read("started")})
        if kind == "desktop":
            lines.append({"leagues": p.stand()})
        ms, matched = p.ask("empty")
        lines.append({"reading": "held", "ms": ms, "matched": matched, **p.read("held")})
        if phase == "asks":
            asks = [n for n, _, _ in ASKS if not (kind == "desktop" and n == "counted")]
            scoped = places_of(p) if kind == "mcp" else None
            times = {n: [] for n in asks}
            for turn in range(runs + 1):
                for n in asks:
                    ms, matched = p.ask(n)
                    if turn:
                        times[n].append(ms)
                        if kind == "desktop":
                            again, _ = p.ask(n)
                            times.setdefault(n + " kept", []).append(again)
                    if scoped is not None and n == "priced":
                        for name, places in (("scoped", scoped[0]), ("one", scoped[1])):
                            ms, got = p.ask("priced", places=places)
                            if name == "scoped" and got != matched:
                                fail(f"`priced` over the {len(places)} places the tools list matched {got}, "
                                     f"and over the corpus {matched}")
                            if turn:
                                times.setdefault(name, []).append(ms)
                            if not turn:
                                lines.append({"places": len(places), "ask": name, "matched": got})
                    if not turn:
                        lines.append({"ask": n, "matched": matched})
            for n, ms in times.items():
                if ms:
                    lines.append({"ask": n, "ms": spread(ms), "runs": len(ms)})
            # what it gives back idle: read again with no ask, each begun
            # at these seconds from the last answer, and `began_s` says when
            # it did begin, since the reading before it takes its own time
            idle_from = time.perf_counter()
            lines.append({"reading": "after the asks", **p.read("asked")})
            for s in (s for s in (10, 30, 60, 120, 300) if s <= idle):
                time.sleep(max(0, s - (time.perf_counter() - idle_from)))
                began = round(time.perf_counter() - idle_from, 1)
                lines.append({"reading": "idle", "s": s, "began_s": began, **p.read(f"idle-{s:03}")})
        elif phase == "sample":
            # one ask again and again while `sample` reads the process at
            # 1 ms for ten seconds: what of the client's wait is the search
            stop, waits = threading.Event(), []
            # `scoped` and `one` are `priced` over the places `acq-mcp` lists
            places = dict(zip(("scoped", "one"), places_of(p))).get(ask) if kind == "mcp" else None

            # the window's `evaluated` is `line` and `named` by turns, so it
            # keeps neither and evaluates each
            turns = ["line", "named"] if ask == "evaluated" else ["priced" if places else ask]

            def again():
                while not stop.is_set():
                    waits.append(p.ask(turns[len(waits) % len(turns)], places=places)[0])
            asker = threading.Thread(target=again)
            asker.start()
            time.sleep(1)
            subprocess.run(["sample", str(p.pid), "10", "1", "-mayDie", "-file", os.path.join(raw, f"{ask}.sample.txt")],
                           capture_output=True)
            stop.set()
            asker.join()
            lines.append({"sampled": ask, "asks": len(waits), "ms": spread(waits)})
            lines.append({"sampled": ask, **shares(os.path.join(raw, f"{ask}.sample.txt"))})
        elif phase == "reload":
            if kind == "desktop":
                lines.append({"reload": None, "why": "the window's holder is of the live items alone: "
                                                     "only a changed store makes it load again"})
            for n in range(40 if kind != "desktop" else 0):
                ms, matched = p.ask("empty", membership="all" if n % 2 == 0 else "live")
                lines.append({"reading": "reload", "n": n + 1, "ms": ms, "matched": matched, **p.read(f"reload-{n + 1:02}")})
        else:
            mode = "landing" if phase == "landing" else "doubling"
            example = Example(mode, world, landings if phase == "landing" else 32, os.path.join(raw, "example.err"))
            facts = facts_version(world) if phase == "worst" else None
            staged, at = None, example.next()
            while at is not None:
                if at["checkpoint"] in ("landing", "doubling"):
                    if staged is None:
                        ms, matched = p.ask("empty")
                        staged = {"ms": ms, "matched": matched}
                    n = at.get("landing") or at.get("doubling")
                    lines.append({"reading": mode, "n": n, "example_ms": at["ms"],
                                  "whole": at["tables"] == at["whole"] if mode == "doubling" else None,
                                  **staged, **p.read(f"{mode}-{n:02}")})
                # the example stops after the doubling that is whole: what it
                # records then is left unread
                last = at["checkpoint"] == "doubling" and at["tables"] == at["whole"]
                if facts and at["checkpoint"] in ("load", "doubling") and not last:
                    staged = stage(p, example, facts)
                else:
                    staged = None
                    example.go()
                at = example.next()
            code = example.stop()
            example = None
            if code != 0:
                fail(f"corpus-bytes {mode} exited {code}: see {raw}/example.err")
    finally:
        if example:
            example.child.kill()
            example.stop()
        code = p.stop()
        lines.append({"exit": code})
        with open(os.path.join(out, "readings", label + ".jsonl"), "w", encoding="utf-8") as f:
            for line in lines:
                f.write(json.dumps(line, separators=(",", ":")) + "\n")
    summary(lines)


def held(r):
    """What a reading holds by the bar's count: dirty with what was swapped."""
    return r["dirty"] + (r["swapped"] or 0)


def summary(lines):
    for line in lines:
        if "sampled" in line:
            print(json.dumps(line))
        if line.get("reading") == "started":
            print(f"count: {line['count']}")
        if "reading" in line and line["reading"] in ("started", "held", "after the asks", "idle"):
            print(f"{line['reading']}" + (f" {line['s']} s" if "s" in line else "") + f": dirty {mb(line['dirty'])} (swapped {mb(line['swapped'] or 0)}), "
                  + (f"zones {mb(line['zones'])}, " if "zones" in line else "")
                  + f"peak {mb(line['peak'])}" + (f", {line['ms']:,.0f} ms" if "ms" in line else ""))
        elif "ask" in line and "ms" in line:
            s = line["ms"]
            print(f"{line['ask']}: {s['median']:.1f} ({s['min']:.1f}-{s['max']:.1f}) ms")
    read = [l for l in lines if l.get("reading") in ("reload", "landing", "doubling")]
    if read:
        most = max(read, key=held)
        first = read[0]
        print(f"{read[0]['reading']}: {len(read)}; first dirty {mb(first['dirty'])}; most dirty with swapped "
              f"{mb(held(most))} at {most['n']}"
              + (f", zones there {mb(most['zones'])}, Large empty {mb(most['large_empty'])}" if "zones" in most else "")
              + f"; peak {mb(max(r['peak'] for r in read))}; ms median "
              f"{statistics.median(r['ms'] for r in read):,.0f}, most {max(r['ms'] for r in read):,.0f}")
        for r in read:
            if r.get("whole"):
                print(f"  whole at {r['n']}: {r['ms']:,.0f} ms, dirty {mb(r['dirty'])}, peak {mb(r['peak'])}")
                if "load_at" in r:
                    over, during = overlaps(r)
                    print(f"  staged, ms from the let-go: landed {r['landed_at']}, load {r['load_at']}, "
                          f"named answering as it began {over}, named begun during it {during}")
    load = lines[0]["loadavg"]
    print(f"exit {lines[-1].get('exit')}, " + (f"load {load}" if load is not None else
                                                "not settled: this system keeps no load average"))


def main():
    args, out, runs, landings, ask, idle, words = sys.argv[1:], None, 11, 40, "named", 0, []
    while args:
        word = args.pop(0)
        if word == "--out" and args:
            out = os.path.abspath(args.pop(0))
        elif word == "--runs" and args:
            runs = int(args.pop(0))
        elif word == "--ask" and args:
            ask = args.pop(0)
        elif word == "--idle" and args:
            idle = int(args.pop(0))
        elif word == "--landings" and args:
            landings = int(args.pop(0))
        else:
            words.append(word)
    if len(words) != 3 or words[0] not in ("web", "mcp", "desktop") or \
            words[1] not in ("asks", "reload", "landing", "alone", "worst", "sample") or not out:
        sys.exit(__doc__)
    kind, phase, world = words
    if phase == "sample" and ask == "evaluated" and kind != "desktop":
        fail("`--ask evaluated` is the window's: `line` and `named` by turns, neither kept")
    if phase == "sample" and sys.platform != "darwin":
        fail("`sample` reads the process with macOS's `sample`, which this system has not")
    # resolved, so a link to a kept world is refused as the world is
    world = os.path.realpath(world)
    if os.path.commonpath([world, HERE]) != HERE or not os.path.isdir(os.path.join(world, "mock")):
        fail(f"{world} is no store directory beneath {HERE}")
    for kept in KEPT:
        if os.path.commonpath([world, kept]) == kept:
            fail(f"{world} is a world the readings are copied from: give a copy of it, since a landing writes to its store")
    if os.path.commonpath([out, ROOT]) == ROOT:
        fail(f"--out {out} is inside the tree")
    run(kind, phase, world, out, runs, landings, ask, idle)


if __name__ == "__main__":
    main()
