#!/usr/bin/env python3
"""bucket-probe: ask GGG how long it counts a hit, and read any send journal for the answer.

    tools/bucket-probe.py plan                                  the schedule; sends nothing
    tools/bucket-probe.py run --tab <id> --character <name>     the live run: the owner's, from a terminal
    tools/bucket-probe.py read <sends.jsonl> [--driver <driver.tsv>] [--table]
    tools/bucket-probe.py selftest                              the schedule and the reader against simulated servers

When to run it: before a change to how the limiter paces, and after a sign
that GGG's counting changed (a game update or a league launch, a 429 the
limiter did not predict, a policy whose windows changed). `read` needs no
run: it reads the journal of any ordinary use, and says less the fewer
requests fell near a window's edge.

The question (ground truth N62, N13). A window of period P is counted in
buckets of b seconds, [0, b), [b, 2b) and so on from the UTC epoch. A hit
that arrives inside a bucket is counted
  floor     from the bucket's start: until that start + P (N62, what real traffic shows)
  sliding   for exactly P after it arrived
  up        to the bucket's end and P more (the reading N13's margin is for)
Three requests tell them apart on one window: the first early in a bucket,
the second just after that bucket's start + P, the third just after the
first + P and before the bucket's end + P. Each answer reports the count
after its own request: 1 then 2 under floor, 2 then 2 under sliding, 2 then
3 under up.

What `read` claims. A journal line is written when an answer has come
back, so a request arrived at GGG some time before its line. With a run's
`driver.tsv` that time is bounded by when its verb started, and a report
below the least a reading allows REFUTES the reading: no other client's
hit can lower a count. Without one, `read` takes each request to have
arrived within `--uncertainty` seconds before its line and says so beside
every verdict; a slower answer can make a true reading look too low. A
report above the most a reading allows refutes nothing: a hit the journal
does not hold explains it. A request whose answer carried no report, and
a HEAD, may or may not have been counted: each raises the most and never
the least. Counts are compared within one counter: a policy, a rule, a
period and the account its route names.

`run` is a live run under `.claude/skills/live-run/SKILL.md`. It sends
nothing itself: after the live drivers' shared preflight it starts `acqd`
under the rails (the tripwire and a send ceiling), holds it to its own
process id, and runs ordinary `acq` verbs at chosen instants of the UTC
clock, so every request is the daemon's, through its choke point, in its
journal. Each route's first use is checked before the next verb starts:
its policy must report the windows POLICIES names and no hit but the
run's own, or nothing more is sent. A verb that fails, a daemon that is
no longer the run's and a schedule missed by a second each end the run.
With the reported limits held to POLICIES, no request can take a window
past its limit under any reading at the timing `selftest` simulates, and
`plan` prints the fullest each window gets (2 of 2 at the tightest, and
that only if GGG counts a hit longest). If GGG changes a limit, change
POLICIES first and run `selftest`.

`--tab` is a plain stash tab's id as `acq tabs` lists it and `--character`
a character's name as `acq characters` lists it, both in `--league`. They
go to `acq` and nowhere else. What `read` prints holds policy names, times
within the journal and counts: no path, no account, no header value.
"""
import argparse
import bisect
import datetime
import json
import math
import os
import pathlib
import random
import signal
import subprocess
import sys
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parents[1]
ACQ = ROOT / "target" / "debug" / "acq"
ACQD = ROOT / "target" / "debug" / "acqd"
LEFTOVER = ["ACQ_GGG", "ACQ_TRIPWIRE", "ACQ_MAX_SENDS", "ACQ_IDLE_SHUTDOWN", "ACQ_JOURNAL", "ACQ_NO_SPAWN"]
ISOLATION = ["ACQ_PROVIDER", "ACQ_STORE_DIR", "ACQ_LOG_DIR", "ACQ_NO_KEYRING"]
LATE = 1.0  # a verb started this many seconds after its instant ends the run

# Each policy's windows as (limit, period in seconds), as GGG reported them in 2026 (N7, N39, N40).
POLICIES = {
    "stash": [(15, 10), (30, 300)],
    "stash-list": [(10, 15), (30, 60)],
    "character": [(5, 10), (30, 300)],
    "character-list": [(2, 10), (5, 300)],
    "league": [(5, 10), (10, 60)],
}
PROBED = ["character-list", "stash-list", "character", "stash"]  # routes whose first use sends a HEAD (league's does not)


def bucket_of(period, periods):
    """The bucket GGG named for the four data policies (N12): 5 s for the shortest window, a minute after."""
    return 5 if period == min(periods) else 60


def schedule():
    """(seconds after the UTC minute M at which a verb is started, phase, label), in order."""
    ev = []
    # A: each route's first use, late in minute M: the long windows' first hit.
    for at, label in [(38, "character-list"), (40, "league"), (42, "stash-list"), (44, "character"), (46, "stash")]:
        ev.append((at, "A", label))
    # B: the 60 s windows: just into minute M+1, then after the first hit + 60 and before minute M+2.
    for at, label in [(63, "league"), (64, "stash-list"), (114, "league"), (115, "stash-list")]:
        ev.append((at, "B", label))
    # C: the short windows, one policy at a time, from a 5 s boundary.
    for base, label in [(130, "stash"), (150, "character"), (170, "league"), (190, "stash-list")]:
        period = POLICIES[label][0][1]
        for off in (2.0, period + 0.4, period + 3.3):
            ev.append((base + off, "C", label))
    # D: the 300 s windows: just into minute M+5, then after the first hit + 300 and before minute M+6.
    for at, label in [(303, "stash"), (304, "character"), (305, "character-list"),
                      (354, "stash"), (355, "character"), (356, "character-list")]:
        ev.append((at, "D", label))
    # E: character-list's short window, whose limit is 2: two requests, the second where only `up` still counts the first.
    for off in (2.0, 13.3):
        ev.append((370 + off, "E", "character-list"))
    return sorted(ev)


CEILING = len(schedule()) + len(PROBED) + 3  # every GET, each first use's HEAD, a token POST or two, one to spare


def expiry(reading, b, period, a):
    """The instant from which a hit that arrived at `a` is no longer counted."""
    if reading == "sliding":
        return a + period
    start = math.floor(a / b) * b  # the bucket [start, start + b) holds a, a boundary belonging to the bucket it opens
    return start + period if reading == "floor" else start + b + period


def alive(reading, b, period, a, t):
    return t < expiry(reading, b, period, a)


# ---------------------------------------------------------------- read

def parse_journal(path):
    """One row per send: its time, method, status, route, policy, and {(rule, period): (count, limit)} or None."""
    rows = []
    for line in open(path, encoding="utf-8"):
        try:
            j = json.loads(line)
            if "method" not in j:
                continue
            ts = datetime.datetime.strptime(j["ts"], "%Y-%m-%dT%H:%M:%S.%fZ").replace(tzinfo=datetime.timezone.utc).timestamp()
        except (ValueError, KeyError, TypeError):
            continue
        rate = {str(k).lower(): v for k, v in (j.get("rate") or {}).items()}
        policy, windows = rate.get("x-rate-limit-policy"), {}
        try:
            for rule in (rate.get("x-rate-limit-rules") or "").split(","):
                rule = rule.strip().lower()
                if not rule:
                    continue
                limits = {int(w.split(":")[1]): int(w.split(":")[0]) for w in rate[f"x-rate-limit-{rule}"].split(",")}
                for w in rate[f"x-rate-limit-{rule}-state"].split(","):
                    count, period = int(w.split(":")[0]), int(w.split(":")[1])
                    windows[(rule, period)] = (count, limits[period])
        except (KeyError, ValueError, IndexError, AttributeError):
            windows = None  # a report this reader cannot take apart: its request counts as one that may have arrived
        rows.append({"ts": ts, "method": j["method"], "status": j.get("status"), "route": j.get("route") or "",
                     "policy": policy, "windows": windows if policy else None})
    return rows


def parse_driver(path):
    """label -> [(started, ended)], in absolute seconds, from a run's driver.tsv."""
    spans, minute = {}, None
    for line in open(path, encoding="utf-8"):
        f = line.rstrip("\n").split("\t")
        if f[0] == "# minute":
            minute = float(f[1])
        elif minute is not None and len(f) == 6 and f[0] != "phase":
            spans.setdefault(f[1], []).append((minute + float(f[3]), minute + float(f[4])))
    return spans


def read(journal, driver=None, uncertainty=1.0, out=sys.stdout, skip=0, table=False):
    """Prints the reading; returns {(policy, account index, rule, period): {reading: (explained, below, above)}}."""
    rows = parse_journal(journal)[skip:]
    spans = parse_driver(driver) if driver else {}
    route_policy = {r["route"]: r["policy"] for r in rows if r["policy"]}
    counters = {}  # (policy, the account its route names) -> rows in the journal's order
    for r in rows:
        policy = r["policy"] or route_policy.get(r["route"])
        if not policy:
            continue
        lo, bounded = r["ts"] - uncertainty, False
        for started, ended in spans.get(policy.replace("-request-limit", ""), []):
            if started <= r["ts"] <= ended + 0.5:
                lo, bounded = started, True
        account = r["route"].split("@", 1)[1] if "@" in r["route"] else ""
        counters.setdefault((policy, account), []).append(dict(r, lo=min(lo, r["ts"]), bounded=bounded))
    if not counters:
        print("no report in this journal", file=out)
        return {}
    origin = math.floor(min(r["ts"] for rs in counters.values() for r in rs) / 60) * 60
    print("A count is beside the least and the most each reading allows from this journal's own requests.\n"
          "Below the least: the reading is refuted if the requests arrived when this says they did.\n"
          "Above the most: a hit this journal does not hold, or a reading that lets hits go too soon.\n", file=out)
    result, accounts = {}, {}
    for policy, account in sorted(counters):
        rs = sorted(counters[(policy, account)], key=lambda r: r["ts"])  # stable: the journal's order within one instant
        index = accounts.setdefault(policy, {}).setdefault(account, len(accounts[policy]) + 1)
        stamps = [r["ts"] for r in rs]
        widest = max(r["ts"] - r["lo"] for r in rs)
        every_bounded = all(r["bounded"] for r in rs)
        keys = sorted({k for r in rs if r["windows"] for k in r["windows"]})
        periods = sorted({p for _, p in keys})
        for rule, period in keys:
            b0 = bucket_of(period, periods)
            readings = [("floor", b) for b in sorted({b0, 5}, reverse=True)] + [("sliding", 0)] + \
                       [("up", b) for b in sorted({b0, 5}, reverse=True)]
            names = [f"{r} {b}" if b else r for r, b in readings]
            reports = [k for k, r in enumerate(rs) if r["windows"] and (rule, period) in r["windows"]]
            limit = rs[reports[-1]]["windows"][(rule, period)][1]
            who = f", account {index}" if index > 1 or any(p == policy and acc != account for p, acc in counters) else ""
            print(f"{policy}{who}, {rule} rule, {limit} per {period} s: {len(reports)} reports", file=out)
            show = table or len(reports) <= 40
            if show:
                print("     time  method  status  count   " + "  ".join(f"{n:>10}" for n in names), file=out)
            tally = {n: [0, 0, 0] for n in names}
            for k in reports:
                r, cells = rs[k], []
                first = bisect.bisect_left(stamps, r["lo"] - period - 61 - widest)
                last = bisect.bisect_right(stamps, r["ts"] + widest)
                for (reading, b), name in zip(readings, names):
                    least = most = 0 if r["method"] == "HEAD" else 1
                    for q in rs[first:k] + rs[k + 1:last]:
                        if q["lo"] > r["ts"]:
                            continue  # it arrived after this report's request did
                        # The most: it arrived as late, and this report's request as soon after, as the lines allow.
                        late = min(q["ts"], r["ts"])
                        if any(alive(reading, b, period, x, max(r["lo"], x)) for x in {q["lo"], late, min(max(q["lo"], r["lo"]), late)}):
                            most += 1
                        # The least: a counted request that surely arrived first, as early and as long before as the lines allow.
                        if q["method"] != "HEAD" and q["windows"] and q["ts"] <= r["lo"] and alive(reading, b, period, q["lo"], r["ts"]):
                            least += 1
                    c = r["windows"][(rule, period)][0]
                    verdict = "LOW" if c < least else "high" if c > most else "ok"
                    tally[name][("ok", "LOW", "high").index(verdict)] += 1
                    cells.append(f"{(str(least) if least == most else f'{least}-{most}') + ' ' + verdict:>10}")
                if show:
                    print(f"  {r['ts'] - origin:7.1f}  {r['method']:>6}  {r['status']!s:>6}  {r['windows'][(rule, period)][0]:>5}   "
                          + "  ".join(cells), file=out)
            for name in names:
                ok, low, high = tally[name]
                if low and every_bounded:
                    word = "REFUTED"
                elif low:
                    word = f"refuted, unless a request arrived more than {uncertainty:g} s before its line"
                else:
                    word = "explains every report" if not high else "needs hits this journal does not hold"
                print(f"  {name:>10}: {ok} explained, {low} below, {high} above: {word}", file=out)
            result[(policy, index, rule, period)] = {n: tuple(tally[n]) for n in names}
            print(file=out)
    unread = sum(1 for r in rows if r["policy"] and r["windows"] is None)
    if unread:
        print(f"{unread} reports could not be taken apart and were read as requests that may have arrived", file=out)
    return result


def fitting(tallies):
    return sorted(n for n, (_, low, high) in tallies.items() if not low and not high)


# ---------------------------------------------------------------- selftest

def stamp(ts):
    return datetime.datetime.fromtimestamp(ts, datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.%f")[:-3] + "Z"


def line(ts, label, method, counts, account="", status=200, upper=False, swap=False):
    """A journal line as the daemon writes one; `counts` None is an answer with no report."""
    rate = {}
    if counts is not None:
        state = [f"{c}:{p}:0" for c, (_, p) in zip(counts, POLICIES[label])]
        rate = {"x-rate-limit-policy": f"{label}-request-limit", "x-rate-limit-rules": "Account",
                "x-rate-limit-account": ",".join(f"{m}:{p}:60" for m, p in POLICIES[label]),
                "x-rate-limit-account-state": ",".join(reversed(state) if swap else state)}
        if upper:
            rate = {k.title(): v for k, v in rate.items()}
    return json.dumps({"ts": stamp(ts), "method": method, "route": label + (f"@{account}" if account else ""),
                       "status": status, "rate": rate})


def simulate(reading, rng, path, driver):
    """Writes the journal and the driver's record a run would leave against a server of one reading."""
    hits = {p: [] for p in POLICIES}
    lines, spans = [], ["# minute\t0\n", "phase\tlabel\ttarget\tstarted\tended\texit\n"]
    opened, worst = set(), {}

    def answer(label, method, arrive, ts):
        periods = [p for _, p in POLICIES[label]]
        counts = []
        for _, period in POLICIES[label]:
            n = sum(alive(reading, bucket_of(period, periods), period, a, arrive) for a in hits[label]) + (method != "HEAD")
            counts.append(n)
            worst[(label, period)] = max(worst.get((label, period), 0), n)
        if method != "HEAD":
            hits[label].append(arrive)
        lines.append(line(ts, label, method, counts, account="a"))

    for at, phase, label in schedule():
        t = started = at + rng.uniform(0.0, 0.03)  # the verb's start
        if label in PROBED and label not in opened:
            t += rng.uniform(0.05, 0.4)
            answer(label, "HEAD", t - 0.02, t)
        opened.add(label)
        arrive = t + rng.uniform(0.03, 0.45)
        ts = arrive + rng.uniform(0.02, 0.35)
        answer(label, "GET", arrive, ts)
        spans.append(f"{phase}\t{label}\t{at}\t{started:.3f}\t{ts + 0.05:.3f}\t0\n")
    pathlib.Path(path).write_text("\n".join(lines) + "\n", encoding="utf-8")
    pathlib.Path(driver).write_text("".join(spans), encoding="utf-8")
    return worst


def fullest():
    """{(label, period): the most hits any reading puts in that window}, over simulated runs."""
    rng, most = random.Random(1), {}
    with tempfile.TemporaryDirectory() as d:
        for reading in ("floor", "sliding", "up"):
            for _ in range(50):
                for key, n in simulate(reading, rng, f"{d}/j", f"{d}/d").items():
                    most[key] = max(most.get(key, 0), n)
    return most


def cases():
    """(name, journal lines, what must hold of the text read() prints): each a journal a sliding server wrote."""
    def sliding_never_below(text):
        said = [l for l in text.splitlines() if l.strip().startswith("sliding:")]
        return bool(said) and all(" 0 below" in l for l in said)

    out = []
    # Two accounts' counters under one policy name: each counts its own hits.
    out.append(("two accounts are two counters",
                [line(100.0, "stash", "GET", [1, 1], "a"), line(101.0, "stash", "GET", [1, 1], "b"),
                 line(102.0, "stash", "GET", [2, 2], "a"), line(103.0, "stash", "GET", [2, 2], "b")],
                sliding_never_below))
    # A slow answer: it arrived at 100.0 and its line was written at 102.0; a sliding window has let it go by 110.5.
    out.append(("a slow answer does not refute a true reading outright",
                [line(102.0, "stash", "GET", [1, 1], "a"), line(110.6, "stash", "GET", [1, 2], "a")],
                lambda text: "REFUTED" not in text))
    # Two answers that finished in the order opposite to their arrival.
    out.append(("answers that cross are not ordered by their lines",
                [line(100.9, "stash", "GET", [2, 2], "a"), line(101.0, "stash", "GET", [1, 1], "a")],
                sliding_never_below))
    # A send with no answer may never have arrived.
    out.append(("a send with no report is not a sure hit",
                [line(100.0, "stash", "GET", [1, 1], "a"), line(101.0, "stash", "GET", None, "a", status=None),
                 line(102.0, "stash", "GET", [2, 2], "a")],
                sliding_never_below))
    # The state's windows in another order than the limits'.
    out.append(("a window is matched by its period, not its place",
                [line(100.0, "stash", "GET", [1, 1], "a", swap=True), line(120.0, "stash", "GET", [1, 2], "a", swap=True)],
                sliding_never_below))
    # Header names as a server spells them.
    out.append(("header names are read in any case",
                [line(100.0, "stash", "GET", [1, 1], "a", upper=True), line(101.0, "stash", "GET", [2, 2], "a", upper=True)],
                sliding_never_below))
    # A report that cannot be taken apart is said, not thrown.
    broken = json.loads(line(101.0, "stash", "GET", [2, 2], "a"))
    broken["rate"]["x-rate-limit-account-state"] = "2:ten:0"
    out.append(("a malformed report is named",
                [line(100.0, "stash", "GET", [1, 1], "a"), json.dumps(broken), line(102.0, "stash", "GET", [3, 3], "a")],
                lambda text: "could not be taken apart" in text and sliding_never_below(text)))
    return out


def selftest(quiet=False):
    failures = []
    null = open(os.devnull, "w")
    # The readings at an exact boundary, by hand: an arrival at 5.0 is in the bucket [5, 10).
    for reading, a, gone in [("floor", 5.0, 15.0), ("up", 5.0, 20.0), ("sliding", 5.0, 15.0),
                             ("floor", 4.999, 10.0), ("up", 4.999, 15.0), ("sliding", 4.999, 14.999)]:
        if not (alive(reading, 5, 10, a, gone - 0.001) and not alive(reading, 5, 10, a, gone)):
            failures.append(f"{reading}: a hit at {a} is not let go at {gone}")
    with tempfile.TemporaryDirectory() as d:
        rng = random.Random(20261208)
        told = set()
        for reading in ("floor", "sliding", "up"):
            for trial in range(200):
                worst = simulate(reading, rng, f"{d}/j", f"{d}/d")
                for (label, period), n in worst.items():
                    limit = dict((p, m) for m, p in POLICIES[label])[period]
                    if n > limit:
                        failures.append(f"{reading}: {label}'s {period} s window held {n} hits, over its limit {limit}")
                res = read(f"{d}/j", f"{d}/d", out=null)
                if len(res) != sum(len(v) for v in POLICIES.values()):
                    failures.append(f"{reading}: {len(res)} windows read, not every one")
                for (policy, _, _, period), tallies in res.items():
                    label = policy.replace("-request-limit", "")
                    b = bucket_of(period, [p for _, p in POLICIES[label]])
                    truth = "sliding" if reading == "sliding" else f"{reading} {b}"
                    got = {f"floor {b}", "sliding", f"up {b}"} & set(fitting(tallies))
                    if truth not in got:
                        failures.append(f"{reading}: {policy}, {period} s: the true reading does not explain its own reports")
                    elif (label, period) == ("character-list", 10):
                        # two requests only: they tell `up` from the other two, and no more
                        if (f"up {b}" in got) != (reading == "up"):
                            failures.append(f"{reading}: {policy}, {period} s: `up` is not told apart")
                    elif got != {truth}:
                        failures.append(f"{reading}: {policy}, {period} s: {sorted(got)} all explain the run, trial {trial}")
                    else:
                        told.add((label, period))
        for name, lines, holds in cases():
            pathlib.Path(f"{d}/c").write_text("\n".join(lines) + "\n", encoding="utf-8")
            with open(f"{d}/t", "w+", encoding="utf-8") as text:
                read(f"{d}/c", out=text)
                text.seek(0)
                if not holds(text.read()):
                    failures.append(f"case: {name}")
        # A long journal of ordinary use is read in seconds, as a summary.
        lines = [line(1_000_000.0 + i * 12.0, "stash", "GET", [1, min(i + 1, 25)], "a") for i in range(12000)]
        pathlib.Path(f"{d}/big").write_text("\n".join(lines) + "\n", encoding="utf-8")
        with open(f"{d}/t2", "w+", encoding="utf-8") as text:
            began = time.time()
            res = read(f"{d}/big", out=text)
            text.seek(0)
            if time.time() - began > 20 or len(text.read().splitlines()) > 40 or not all(t["sliding"][1] == 0 for t in res.values()):
                failures.append("case: a long journal is read quickly, as a summary, and sliding explains it")
    for f in sorted(set(failures))[:20]:
        print(f"FAIL {f}")
    if failures:
        sys.exit(1)
    if not quiet:
        print(f"selftest: 600 simulated runs. {len(told)} windows name their server's reading among floor, sliding and up; "
              f"character-list's 10 s window tells up from the other two and no more. No window passes its limit "
              f"({len(schedule())} GETs, ceiling {CEILING}). {len(cases()) + 1} reader cases and the boundary hold.")


# ---------------------------------------------------------------- run

def verb(label, a):
    league = ["--league", a.league]
    return {
        "character-list": ["characters"],
        "league": ["leagues"],
        "stash-list": ["stashes"] + league,
        "character": ["character", a.character],
        "stash": ["stash", a.tab] + league,
    }[label]


def stop(msg):
    print(f"*** {msg}", file=sys.stderr)
    sys.exit(1)


def status(env):
    """The daemon's status as `acq` gives it, or None when it could not be asked."""
    try:
        out = subprocess.run([str(ACQ), "daemon", "status", "--json"], env=env, capture_output=True, text=True, timeout=20)
        got = json.loads(out.stdout)
        return got if isinstance(got, dict) else None
    except (OSError, ValueError, subprocess.TimeoutExpired):
        return None


def find(obj, key):
    """The first value under `key` anywhere in a JSON document, or None."""
    if isinstance(obj, dict):
        if key in obj:
            return obj[key]
        obj = list(obj.values())
    if isinstance(obj, list):
        for v in obj:
            got = find(v, key)
            if got is not None:
                return got
    return None


def first_use(rows, label):
    """What is wrong with a route's first reports, or None: the windows POLICIES names, and no hit but the run's own."""
    mine = [r for r in rows if r["policy"] == f"{label}-request-limit"]
    gets = [r for r in mine if r["method"] == "GET" and r["windows"]]
    if len(gets) != 1 or any(r["windows"] is None for r in mine):
        return f"{label}: {len(gets)} GET reports where the run sent one, or a report that could not be read"
    for r in mine:
        said = sorted((limit, period) for (_, period), (_, limit) in r["windows"].items())
        if said != sorted(POLICIES[label]):
            return (f"{label}: GGG reports the windows {said} where this tool holds {sorted(POLICIES[label])}. "
                    f"Change POLICIES, run `selftest`, and read `plan` before another run")
        own = 0 if r["method"] == "HEAD" else 1
        counts = [c for c, _ in r["windows"].values()]
        if any(c != own for c in counts):
            return (f"{label}: a first report counts {counts} where the run's own hits are {own}: something else has used "
                    f"this account within the window. Find it, wait six minutes, run again")
    return None


def run(a):
    selftest(quiet=True)  # a schedule that could pass a limit, or a reader that misnames a server, sends nothing
    ev = schedule()
    if not (a.tab and a.character):
        stop("name a stash tab and a character: --tab <id> --character <name>")
    env = dict(os.environ)
    for v in LEFTOVER:
        if v in env:
            stop(f"{v} is set in this shell; unset it (the live-run skill, \"Before\")")
    if a.mock:
        if env.get("ACQ_PROVIDER") != "mock" or not env.get("ACQ_STORE_DIR"):
            stop("--mock wants a mock world: ACQ_PROVIDER=mock and ACQ_STORE_DIR (the mock-session skill)")
    else:
        if a.attach:
            stop("--attach is for a rehearsal: a live run starts its own daemon under the rails")
        for v in ISOLATION:
            if v in env:
                stop(f"{v} is set in this shell; unset it (the live-run skill, \"Before\")")
        if not (sys.stdin.isatty() and sys.stderr.isatty()):
            stop("a live run is started from a terminal, by the owner")

    name = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d-bucket-probe-%H%M%S")
    run_dir = ROOT / "runs" / (("mock/" if a.mock else "") + name)
    run_dir.mkdir(parents=True)
    preflight = dict(env, here=str(ROOT), ACQ=str(ACQ), ACQD=str(ACQD), MODE="mock" if a.mock else "live", RUN_DIR=str(run_dir))
    daemon = None
    if a.attach:
        journal, skip = pathlib.Path(a.attach), len(parse_journal(a.attach))
        if not (status(env) or {}).get("pid"):
            stop("--attach: no daemon is up in this world")
    else:
        # The live drivers' shared preflight: the rung's files committed, no daemon up, a locked build,
        # the daemon signed, and what ran written beside what was checked out (C84).
        if subprocess.run(["bash", "-c", '. "$here/tools/preflight.sh"; preflight'], env=preflight).returncode != 0:
            stop("the preflight refused; nothing was started")
        env["ACQ_NO_SPAWN"] = "1"  # no verb starts a daemon: the only one is the run's, with the rails it says
        journal, skip = run_dir / "sends.jsonl", 0
        daemon = subprocess.Popen([str(ACQD)], stdout=open(run_dir / "acqd.txt", "w"), stderr=subprocess.STDOUT,
                                  env=dict(env, ACQ_TRIPWIRE="1", ACQ_MAX_SENDS=str(CEILING), ACQ_IDLE_SHUTDOWN="900",
                                           ACQ_JOURNAL=str(journal)))
    log = open(run_dir / "driver.tsv", "w", encoding="utf-8")
    errs = open(run_dir / "acq-stderr.txt", "w", encoding="utf-8")

    def ours():
        """Whether the daemon the verbs reach is the one this run started."""
        if a.attach:
            return True
        got = status(env)
        return bool(got) and got.get("pid") == daemon.pid and daemon.poll() is None

    def finish(code, words):
        if daemon is not None:
            if ours():
                subprocess.run([str(ACQ), "daemon", "stop"], env=env, capture_output=True)
            elif daemon.poll() is None:
                daemon.terminate()  # never stop a daemon this run did not start
        log.close()
        errs.close()
        print(words)
        print(f"what was written is in {run_dir}")
        sys.exit(code)

    signal.signal(signal.SIGINT, lambda *_: finish(130, "\n*** stopped; nothing more is sent."))
    if daemon is not None:
        for _ in range(100):
            if ours():
                break
            time.sleep(0.1)
        else:
            finish(1, f"*** the daemon this run started is not the one that answers; see {run_dir}/acqd.txt. Nothing was sent.")
        got = status(env)
        if find(got, "tripwire_enabled") is not True or find(got, "max_sends") != CEILING:
            finish(1, "*** the daemon does not report the tripwire and this run's ceiling; nothing was sent.")

    now = time.time()
    minute = (int(now) // 60) * 60
    while minute + ev[0][0] < now + 3:
        minute += 60
    log.write(f"# minute\t{minute}\nphase\tlabel\ttarget\tstarted\tended\texit\n")
    clock = lambda t: datetime.datetime.fromtimestamp(t).strftime("%H:%M:%S")
    print(f"the first request goes at {clock(minute + ev[0][0])} and the last at {clock(minute + ev[-1][0])}, "
          f"{int(minute + ev[-1][0] - now)} s from now; Ctrl-C stops it.")

    running = []

    def reap(block=False):
        for item in list(running):
            proc, phase, label, at, started = item
            if block:
                proc.wait()
            if proc.poll() is None:
                continue
            running.remove(item)
            log.write(f"{phase}\t{label}\t{at}\t{started - minute:.3f}\t{time.time() - minute:.3f}\t{proc.returncode}\n")
            log.flush()
            if proc.returncode != 0:
                finish(1, f"*** `acq {verb(label, a)[0]}` ({label}, phase {phase}) failed; nothing more is sent.\n"
                          f"*** Read {run_dir}/acq-stderr.txt and the journal before anything else "
                          f"(the live-run skill, \"If something trips\").")

    for at, phase, label in ev:
        while time.time() < minute + at:
            reap()
            time.sleep(min(0.02, max(0.0, minute + at - time.time())))
        if time.time() > minute + at + LATE:
            reap(block=True)
            finish(1, f"*** the schedule was missed by {time.time() - minute - at:.1f} s (a sleeping machine?); nothing more is sent.")
        if not ours():
            finish(1, "*** the daemon this run started is no longer the one that answers; nothing more is sent.")
        started = time.time()
        running.append((subprocess.Popen([str(ACQ)] + verb(label, a), env=env, stdout=subprocess.DEVNULL, stderr=errs),
                        phase, label, at, started))
        print(f"  {clock(started)}  {phase}  {label}")
        if phase == "A":
            # A route's first use is read before the next verb starts.
            reap(block=True)
            wrong = first_use(parse_journal(journal)[skip:], label)
            if wrong:
                finish(1, f"*** {wrong}.\n*** Nothing more is sent.")
    reap(block=True)
    log.flush()

    rows = parse_journal(journal)[skip:]
    by = {}
    for r in rows:
        by[r["method"]] = by.get(r["method"], 0) + 1
    bad = sum(1 for r in rows if not (isinstance(r["status"], int) and 200 <= r["status"] < 300))
    with open(run_dir / "reading.txt", "w", encoding="utf-8") as f:
        res = read(journal, run_dir / "driver.tsv", out=f, skip=skip, table=True)
    print()
    print((run_dir / "reading.txt").read_text(encoding="utf-8"))
    for (policy, _, rule, period), tallies in sorted(res.items()):
        print(f"{policy}, {period} s: {', '.join(fitting(tallies)) or 'no reading explains it alone'}")
    code = 0
    if daemon is not None:
        code = subprocess.run(["bash", "-c", '. "$here/tools/preflight.sh"; provenance_matches_journal "$1"', "-", str(journal)],
                              env=preflight).returncode
    finish(code, f"sends: {' '.join(f'{n} {m}' for m, n in sorted(by.items()))}; answers that were not 2xx: {bad}")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    sub.add_parser("plan")
    sub.add_parser("selftest")
    r = sub.add_parser("run")
    r.add_argument("--tab")
    r.add_argument("--character")
    r.add_argument("--league", default="Standard")
    r.add_argument("--mock", action="store_true", help="rehearse in the mock world the environment names")
    r.add_argument("--attach", metavar="JOURNAL", help="with --mock: use the daemon already up, whose journal this is")
    d = sub.add_parser("read")
    d.add_argument("journal")
    d.add_argument("--driver", help="the run's driver.tsv: a request then arrived after its verb started")
    d.add_argument("--uncertainty", type=float, default=1.0, help="without --driver: seconds a request arrived before its line")
    d.add_argument("--table", action="store_true", help="print every report, however many")
    a = p.parse_args()
    if a.cmd == "plan":
        for at, phase, label in schedule():
            print(f"  M+{int(at // 60)}:{at % 60:04.1f}   {phase}   {label}")
        most = fullest()
        print("the fullest each window gets, under the reading that counts a hit longest, at the timing `selftest` simulates:")
        for label, windows in POLICIES.items():
            print(f"  {label}: " + ", ".join(f"{most[(label, p)]} of {m} per {p} s" for m, p in windows))
        print(f"{len(schedule())} GETs over {int(schedule()[-1][0] - schedule()[0][0])} s, and a HEAD on four routes' "
              f"first use; the ceiling is {CEILING} sends")
    elif a.cmd == "selftest":
        selftest()
    elif a.cmd == "read":
        read(a.journal, a.driver, a.uncertainty, table=a.table)
    else:
        run(a)


if __name__ == "__main__":
    main()
