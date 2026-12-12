#!/usr/bin/env python3
"""bucket-probe: ask GGG how long it counts a hit, and read any send journal for the answer.

    tools/bucket-probe.py plan                                  the schedule; sends nothing
    tools/bucket-probe.py run --tab <id> --character <name>     the live run: the owner's, from a terminal
    tools/bucket-probe.py read <sends.jsonl> [--driver <driver.tsv>] [--table]
    tools/bucket-probe.py selftest                              the schedule, the reader and the driver against simulated ones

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
does not hold explains it. Only a GET or a POST answered 2xx is taken as
surely counted. A HEAD, a request answered anything else (a 429 above
all), and one whose answer carried no report may or may not have been:
each raises the most and never the least, its own report's included. A
line that cannot be read is counted and said: a send there is in no
count. A line that is well formed and says what did not happen (a wrong
time, a line written twice) is beyond this reader. Counts are compared within one
counter: a policy, a rule, a period and the account its route names, and
a request is a sure hit only on a counter its own answer reported.

`run` is a live run under `.claude/skills/live-run/SKILL.md`. It sends
nothing itself: after the live drivers' shared preflight it starts `acqd`
under the rails (a send ceiling) and runs ordinary `acq`
verbs at chosen instants of the UTC clock, so every request is the
daemon's, through its choke point, in its journal. What it holds, and
ends the run on, nothing more being sent:
  - the daemon that answers is the one it started, under those rails,
    asked before each verb; no verb can start another;
  - every line the journal gains, read before each verb starts: on one
    of the five routes or a token's or a login's, written by that
    daemon, a 2xx;
  - each verb's lines besides, read when the verb returns and before
    the same route is used again (a route's first use, before any other
    verb): the methods the verb should have sent, the route's policy
    under the Account rule with the windows POLICIES names, no
    restriction and no count over its limit, and on a first use no hit
    but the run's own;
  - a line that cannot be read, found before each verb starts and
    before a verb's failure is reported: a last line still unfinished
    150 ms after it was first seen is one;
  - a verb that fails, and one that would start a second late.
The daemon is stopped through its own process on every way out, a
terminating signal included. What it
cannot hold: a daemon someone else starts on this world in the instant
between the asking and the verb, which the journal check then finds one
verb later. With the reported limits held to POLICIES, no request can
take a window past its limit under any reading at the timing `selftest`
simulates, and `plan` prints the fullest each window gets (2 of 2 at the
tightest, and that only if GGG counts a hit longest). If GGG changes a
limit, change POLICIES first and run `selftest`. `run --mock` is the same
path in a mock world (ACQ_PROVIDER=mock and ACQ_STORE_DIR set), where the
tool logs a mock account in and the ceiling allows the mock's one-minute
tokens; the mock's `--tab dump --character StashHoarder` exist.

`--tab` is a plain stash tab's id as `acq tabs` lists it and `--character`
a character's name as `acq characters` lists it, both in `--league`. They
go to `acq` and nowhere else. What `read` prints holds policy names, times
within the journal and counts: no path, no account, no header value.
"""
import argparse
import atexit
import bisect
import datetime
import json
import math
import os
import pathlib
import random
import re
import signal
import subprocess
import sys
import tempfile
import time
import urllib.parse
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[1]
ACQ = ROOT / "target" / "debug" / "acq"
ACQD = ROOT / "target" / "debug" / "acqd"
LEFTOVER = ["ACQ_GGG", "ACQ_MAX_SENDS", "ACQ_IDLE_SHUTDOWN", "ACQ_JOURNAL", "ACQ_NO_SPAWN"]
ISOLATION = ["ACQ_PROVIDER", "ACQ_STORE_DIR", "ACQ_LOG_DIR", "ACQ_NO_KEYRING"]
AUXILIARY = ("oauth-token", "profile")  # routes a run's daemon uses beside the five: a token, and a login's profile
VERBS = {"character-list": "characters", "league": "leagues", "stash-list": "stashes", "character": "character", "stash": "stash"}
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

SHAPE = {"method": (str,), "route": (str,), "status": (int, type(None)), "pid": (int,),
         "rate": (dict, type(None))}  # a send's fields, each in its line as the daemon writes it; a status of none is no answer


def digits(x):
    """A number of a rate-limit header: one to nine plain digits, and nothing else."""
    if not re.fullmatch(r"[0-9]{1,9}", x):
        raise ValueError("no plain number")
    return int(x)


def parse_journal(path, unread=None, data=None):
    """One row per send: its time, method, status, route, policy, and {(rule, period): (count, limit)} or None.
    Every line is a send read, an object that is no send, or a line that cannot be read, and `unread` takes the
    number of each of the last: bytes that are no text, text that is no object, a send with a field of another
    type than SHAPE's or a time that is none. A field is held to its type before any default stands in for it.
    A last line with no end is read if it is whole, and is otherwise one more line that cannot be read."""
    rows = []
    lines = (pathlib.Path(path).read_bytes() if data is None else data).split(b"\n")
    if not lines[-1]:
        lines.pop()  # the journal ends with its last line's end
    for number, line in enumerate(lines, 1):
        try:
            j = json.loads(line.decode("utf-8"))
            if not isinstance(j, dict):
                raise ValueError("no object")
            if "method" not in j:
                continue
            if any(field not in j or type(j[field]) not in types for field, types in SHAPE.items()) or not j["method"] or not j["route"]:
                raise ValueError("a field left out, or of another type")
            ts = datetime.datetime.strptime(j["ts"], "%Y-%m-%dT%H:%M:%S.%fZ").replace(tzinfo=datetime.timezone.utc).timestamp()
            rate = {str(k).lower(): v for k, v in (j.get("rate") or {}).items()}
            policy, windows, restricted = rate.get("x-rate-limit-policy"), {}, 0
            if not isinstance(policy, (str, type(None))):
                raise ValueError("a policy that is no text")
            f"{j['method']}{j['route']}{policy}".encode("utf-8")  # text a file can hold, or a ValueError
        except (ValueError, KeyError, TypeError, AttributeError, RecursionError):
            if unread is not None:
                unread.append(number)
            continue
        try:
            for rule in (rate.get("x-rate-limit-rules") or "").split(","):
                rule = rule.strip().lower()
                if not rule:
                    continue
                limit = [[digits(x) for x in w.split(":")] for w in rate[f"x-rate-limit-{rule}"].split(",")]
                state = [[digits(x) for x in w.split(":")] for w in rate[f"x-rate-limit-{rule}-state"].split(",")]
                limits, counts = {w[1]: w[0] for w in limit}, {w[1]: w[0] for w in state}
                if any(len(w) != 3 for w in limit + state) or len(limits) != len(limit) or len(counts) != len(state) \
                        or set(limits) != set(counts):
                    raise ValueError("a triplet short of three numbers, or the state's periods are not the limit's")
                for period in limits:
                    windows[(rule, period)] = (counts[period], limits[period])
                restricted = max([restricted] + [w[2] for w in state])
            if policy and not windows:
                raise ValueError("a policy with no rule")
        except (KeyError, ValueError, IndexError, AttributeError, TypeError):
            windows = None  # a report this reader cannot take apart: its request counts as one that may have arrived
        rows.append({"ts": ts, "method": j["method"], "status": j["status"], "route": j["route"], "pid": j["pid"],
                     "policy": policy, "windows": windows if policy else None, "restricted": restricted})
    return rows


def sure(r):
    """Whether GGG surely counted this request, if it arrived: a GET or a POST answered 2xx, which is all the
    record shows counted without exception. A HEAD (N39), a 429, any other answer and none are never a sure hit."""
    return r["method"] in ("GET", "POST") and isinstance(r["status"], int) and 200 <= r["status"] < 300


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


def read(journal, driver=None, uncertainty=1.0, out=sys.stdout, table=False):
    """Prints the reading; returns {(policy, account index, rule, period): {reading: (explained, below, above)}}."""
    lost = []
    rows = parse_journal(journal, lost)
    spans = parse_driver(driver) if driver else {}
    route_policy = {r["route"]: r["policy"] for r in rows if r["policy"]}
    counters = {}  # (policy, the account its route names) -> rows in the journal's order
    for r in rows:
        policy = r["policy"] or route_policy.get(r["route"])
        if not policy:
            continue
        # A line belongs to a verb of its policy that had started and had not long ended when it was written
        # (a journal's time is cut to the millisecond). Where two could own it, the earlier start is the bound.
        owners = [started for started, ended in spans.get(policy.replace("-request-limit", ""), [])
                  if started - 0.002 <= r["ts"] <= ended + 0.5]
        lo, bounded = (min(owners) - 0.002, True) if owners else (r["ts"] - uncertainty, False)
        account = r["route"].split("@", 1)[1] if "@" in r["route"] else ""
        counters.setdefault((policy, account), []).append(dict(r, lo=min(lo, r["ts"]), bounded=bounded))
    said = f"{len(lost)} line{'s' if len(lost) != 1 else ''} of the journal could not be read (the first is line " \
           f"{lost[0]}): a send there is in no count below" if lost else ""
    if not counters:
        print("no report in this journal" + (f"\n{said}" if said else ""), file=out)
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
                    # a HEAD may be counted (N39); whether a request answered 429 is, is not known
                    least, most = (1 if sure(r) else 0), 1
                    for q in rs[first:k] + rs[k + 1:last]:
                        if q["lo"] > r["ts"]:
                            continue  # it arrived after this report's request did
                        # The most: it arrived as late, and this report's request as soon after, as the lines allow.
                        late = min(q["ts"], r["ts"])
                        if any(alive(reading, b, period, x, max(r["lo"], x)) for x in {q["lo"], late, min(max(q["lo"], r["lo"]), late)}):
                            most += 1
                        # The least: a counted request that surely arrived first, as early and as long before as the lines allow.
                        if sure(q) and q["windows"] and (rule, period) in q["windows"] \
                                and q["ts"] <= r["lo"] and alive(reading, b, period, q["lo"], r["ts"]):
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
    if said:
        print(said, file=out)
    return result


def fitting(tallies):
    return sorted(n for n, (_, low, high) in tallies.items() if not low and not high)


# ---------------------------------------------------------------- selftest

def stamp(ts):
    return datetime.datetime.fromtimestamp(ts, datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.%f")[:-3] + "Z"


def line(ts, label, method, counts, account="", status=200, upper=False, swap=False, rule="Account", pid=1, restricted=0):
    """A journal line as the daemon writes one; `counts` None is an answer with no report."""
    rate = {}
    if counts is not None:
        state = [f"{c}:{p}:{restricted}" for c, (_, p) in zip(counts, POLICIES[label])]
        rate = {"x-rate-limit-policy": f"{label}-request-limit", "x-rate-limit-rules": rule,
                f"x-rate-limit-{rule.lower()}": ",".join(f"{m}:{p}:60" for m, p in POLICIES[label]),
                f"x-rate-limit-{rule.lower()}-state": ",".join(reversed(state) if swap else state)}
        if upper:
            rate = {k.title(): v for k, v in rate.items()}
    return json.dumps({"ts": stamp(ts), "pid": pid, "method": method, "route": label + (f"@{account}" if account else ""),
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
    """(name, journal lines, a driver's record or None, what must hold of read()'s result and text):
    each a journal a sliding server wrote."""
    def sliding_never_below(windows):
        def holds(res, text):
            return len(res) == windows and all(t["sliding"][1] == 0 for t in res.values())
        return holds

    def driver(*spans):
        return "# minute\t0\nphase\tlabel\ttarget\tstarted\tended\texit\n" + "".join(
            f"C\tstash\t{s}\t{s}\t{e}\t0\n" for s, e in spans)

    out = []
    # Two accounts' counters under one policy name: each counts its own hits.
    out.append(("two accounts are two counters",
                [line(100.0, "stash", "GET", [1, 1], "a"), line(101.0, "stash", "GET", [1, 1], "b"),
                 line(102.0, "stash", "GET", [2, 2], "a"), line(103.0, "stash", "GET", [2, 2], "b")],
                None, sliding_never_below(4)))
    # A slow answer: it arrived at 100.0 and its line was written at 102.0; a sliding window has let it go by 110.5.
    out.append(("a slow answer does not refute a true reading outright",
                [line(102.0, "stash", "GET", [1, 1], "a"), line(110.6, "stash", "GET", [1, 2], "a")],
                None, lambda res, text: len(res) == 2 and "REFUTED" not in text))
    # Two answers that finished in the order opposite to their arrival.
    out.append(("answers that cross are not ordered by their lines",
                [line(100.9, "stash", "GET", [2, 2], "a"), line(101.0, "stash", "GET", [1, 1], "a")],
                None, sliding_never_below(2)))
    # A send with no answer may never have arrived.
    out.append(("a send with no report is not a sure hit",
                [line(100.0, "stash", "GET", [1, 1], "a"), line(101.0, "stash", "GET", None, "a", status=None),
                 line(102.0, "stash", "GET", [2, 2], "a")],
                None, sliding_never_below(2)))
    # The state's windows in another order than the limits'.
    out.append(("a window is matched by its period, not its place",
                [line(100.0, "stash", "GET", [1, 1], "a", swap=True), line(120.0, "stash", "GET", [1, 2], "a", swap=True)],
                None, sliding_never_below(2)))
    # Header names as a server spells them.
    out.append(("header names are read in any case",
                [line(100.0, "stash", "GET", [1, 1], "a", upper=True), line(101.0, "stash", "GET", [2, 2], "a", upper=True)],
                None, sliding_never_below(2)))
    # A report that cannot be taken apart is said, not thrown: a word for a number, a state short of a window,
    # and a state with a window its limit does not name.
    # A number is plain digits: a count below nothing, one with a space or a sign, and one past any window are none.
    states = ("2:ten:0", "3:10:0", "4:10:0,4:300:0,4:900:0", "-1:10:0,-1:300:0", " 5 :10:0,+5:300:0",
              "7:10:0,7:" + "9" * 400 + ":0")
    odd = [json.loads(line(101.0 + i / 8, "stash", "GET", [2 + i, 2 + i], "a")) for i in range(len(states))]
    for report, state in zip(odd, states):
        report["rate"]["x-rate-limit-account-state"] = state
    odd[-1]["rate"]["x-rate-limit-account"] = "15:10:60,30:" + "9" * 400 + ":300"
    out.append(("a malformed report is named",
                [line(100.0, "stash", "GET", [1, 1], "a")] + [json.dumps(o) for o in odd] + [line(103.0, "stash", "GET", [5, 5], "a")],
                None, lambda res, text: "6 reports could not be taken apart" in text and sliding_never_below(2)(res, text)))
    # Two verbs' spans overlap, and the first one's answer is late: it arrived at 100.0, its line at 109.0, inside
    # the second verb's span. At 112.0 a sliding 10 s window has let it go.
    out.append(("a line two verbs could own is bounded by the earlier",
                [line(109.0, "stash", "GET", [1, 1], "a"), line(109.5, "stash", "GET", [2, 2], "a"),
                 line(112.0, "stash", "GET", [2, 3], "a")],
                driver((100.0, 109.1), (108.0, 109.6), (111.9, 112.1)), sliding_never_below(2)))
    # A rule that appears later: the first request was reported under Account alone, so it is no sure hit under Ip.
    both = json.loads(line(101.0, "stash", "GET", [2, 2], "a"))
    both["rate"].update({"x-rate-limit-rules": "Account,Ip", "x-rate-limit-ip": "15:10:60,30:300:300",
                         "x-rate-limit-ip-state": "1:10:0,1:300:0"})
    out.append(("a request is a sure hit only on a counter its answer reported",
                [line(100.0, "stash", "GET", [1, 1], "a"), json.dumps(both)],
                None, sliding_never_below(4)))
    # A request answered 429 may not have been counted: this one reports the hit before it and no more.
    out.append(("a 429 is no sure hit as the report's own request",
                [line(100.0, "stash", "GET", [1, 1], "a"), line(101.0, "stash", "GET", [1, 1], "a", status=429)],
                None, sliding_never_below(2)))
    out.append(("a 429 is no sure hit as an earlier request",
                [line(100.0, "stash", "GET", [1, 1], "a"), line(101.0, "stash", "GET", [1, 1], "a", status=429),
                 line(102.0, "stash", "GET", [2, 2], "a")],
                None, sliding_never_below(2)))
    # A send whose line holds no status is no sure hit either, and its line is one that cannot be read: the daemon
    # writes a status of none in so many words for a send with no answer.
    bare = json.loads(line(101.0, "stash", "GET", [1, 1], "a"))
    del bare["status"]
    out.append(("a send with no status in its line is no sure hit",
                [line(100.0, "stash", "GET", [1, 1], "a"), json.dumps(bare)],
                None, lambda res, text: "1 line of the journal could not be read" in text and "LOW" not in text
                and sliding_never_below(2)(res, text)))
    # Nor is an answer that is no 2xx, or a request by a method this tool does not hold GGG to count.
    out.append(("an answer that is no 2xx is no sure hit",
                [line(100.0, "stash", "GET", [1, 1], "a"), line(101.0, "stash", "GET", [1, 1], "a", status=500)],
                None, sliding_never_below(2)))
    out.append(("a method spelled another way is no sure hit",
                [line(100.0, "stash", "GET", [1, 1], "a"), line(101.0, "stash", "head", [1, 1], "a")],
                None, sliding_never_below(2)))
    # Nor is a report beside a status of none, which the daemon writes for a send with no answer.
    out.append(("a report with a status of none is no sure hit",
                [line(100.0, "stash", "GET", [1, 1], "a"), line(101.0, "stash", "GET", [1, 1], "a", status=None)],
                None, sliding_never_below(2)))
    # And it may have been: this one reports itself, and the request after it reports all three.
    out.append(("a 429 that was counted is within the most",
                [line(100.0, "stash", "GET", [1, 1], "a"), line(101.0, "stash", "GET", [2, 2], "a", status=429),
                 line(102.0, "stash", "GET", [3, 3], "a")],
                None, lambda res, text: len(res) == 2 and all(t["sliding"] == (3, 0, 0) for t in res.values())))
    # A line that is no send this reader can place is counted and said, a last line that was never finished too.
    first, second = line(100.0, "stash", "GET", [1, 1], "a"), line(102.0, "stash", "GET", [2, 2], "a")
    out.append(("a line that cannot be read is said",
                "\n".join([first, '{"method": "GET", "route": "stash@a", "status": 429, "ts": "soon"}', "not a journal line",
                           second, '{"method": "GET", "ts": "2026-']),
                None, lambda res, text: "3 lines of the journal could not be read" in text and sliding_never_below(2)(res, text)))
    # Damage of other shapes is counted by its line as well: no object, bytes that are no text, a report that is no table.
    # A field of another type is damage too, where a default would hide it: a report that is an empty list, and a
    # status in quotes, which no rule here would take for a 429.
    # So is a send with a field left out, and one whose text is no text a file can hold.
    listed, empty, quoted, routeless, pidless, half, nowhere, nobody = (
        json.loads(line(101.0, "stash", "GET", [1, 1], "a")) for _ in range(8))
    listed["rate"], empty["rate"], quoted["status"], half["route"] = [1], [], "429", "stash@\ud800"
    nowhere["route"], nobody["pid"] = "", None
    del routeless["route"], pidless["pid"]
    damaged = (listed, empty, quoted, routeless, pidless, half, nowhere, nobody)
    out.append(("a damaged line of any shape is said",
                "\n".join([first, "[]"] + [json.dumps(o) for o in damaged]).encode()
                + b'\n\xff{"method": "GET"}\n' + second.encode() + b"\n",
                None, lambda res, text: "10 lines of the journal could not be read (the first is line 2)" in text
                and sliding_never_below(2)(res, text)))
    # A saved journal whose last line is whole and has no end is read to its last line.
    out.append(("a whole last line with no end is read",
                first + "\n" + second,
                None, lambda res, text: len(res) == 2 and all(t["sliding"] == (2, 0, 0) for t in res.values())))
    # A HEAD that was counted (N39): its own report says one.
    out.append(("a HEAD that reports itself needs no other hit",
                [line(100.0, "league", "HEAD", [1, 1], "a")],
                None, lambda res, text: len(res) == 2 and all(t["sliding"] == (1, 0, 0) for t in res.values())))
    return out


def fake(args):
    """A stand-in for `acq`, for the driver's cases: it answers `daemon status` and writes each verb's journal lines
    from a plan beside it."""
    d = pathlib.Path(os.environ["BUCKET_PROBE_FAKE"])
    plan = json.loads((d / "plan.json").read_text(encoding="utf-8"))
    started = (d / "started").read_text(encoding="utf-8").splitlines() if (d / "started").exists() else []
    if args[:2] == ["daemon", "status"]:
        time.sleep(plan.get("status_sleep", {}).get(str(len(started)), 0))
        print(json.dumps(plan.get("status", {}).get(str(len(started)), plan["status_default"])))
        return
    label = {v: k for k, v in VERBS.items()}[args[0]]
    with open(d / "started", "a", encoding="utf-8") as f:
        f.write(label + "\n")
    with open(d / "sends.jsonl", "a", encoding="utf-8") as f:
        for spec in plan["answers"][len(started)]:
            if "raw" in spec or "tail" in spec:
                f.write(spec["raw"] + "\n" if "raw" in spec else spec["tail"])
                f.flush()
                continue
            if "sleep" in spec or "exit" in spec:
                f.flush()
                time.sleep(spec.get("sleep", 0))
                if "exit" in spec:
                    sys.exit(spec["exit"])
                continue
            f.write(line(time.time(), spec.get("route", label), spec["method"], spec.get("counts"), account="a",
                         status=spec.get("status", 200), rule=spec.get("rule", "Account"),
                         pid=spec.get("pid", plan["pid"]), restricted=spec.get("restricted", 0)) + "\n")


def sleeper(w, answers, status_default=None):
    """A daemon that only sleeps, and the stand-in's plan beside it."""
    child = subprocess.Popen([sys.executable, "-I", "-c", "import time; time.sleep(120)"])
    plan = {"pid": child.pid, "answers": answers, "status_default": dict(
        {"running": True, "pid": child.pid, "max_sends": 9}, **(status_default or {}))}
    (pathlib.Path(w) / "plan.json").write_text(json.dumps(plan), encoding="utf-8")
    return child


def fake_wait(w):
    """For `selftest`: a driver whose first verb is ten minutes off, to be terminated while it waits."""
    w = pathlib.Path(w)
    code, _ = drive([(600.0, "A", "league")], [sys.executable, "-I", __file__, "_fake"], lambda label: [VERBS[label]],
                    lambda: sleeper(w, []), dict(os.environ, BUCKET_PROBE_FAKE=str(w)), w, w / "sends.jsonl", 9,
                    origin=time.time(), say=lambda *_: None)
    sys.exit(code)


def driver_cases():
    """(name, a change to the plan of a clean three-verb run, how many verbs start, a word its ending must hold)."""
    return [
        ("a clean run starts every verb", {}, 3, "sends:"),
        ("a first HEAD with no report ends the run",
         {"answers": {1: [{"method": "HEAD"}, {"method": "GET", "counts": [1, 1]}]}}, 2, "carries no report"),
        ("a policy under another rule ends the run",
         {"answers": {0: [{"method": "GET", "counts": [1, 1], "rule": "Ip"}]}}, 1, "where this tool holds"),
        ("a first report that counts another hit ends the run",
         {"answers": {0: [{"method": "GET", "counts": [2, 2]}]}}, 1, "something else has used"),
        ("a line another daemon wrote ends the run",
         {"answers": {0: [{"method": "GET", "counts": [1, 1], "pid": 1}]}}, 1, "did not start"),
        ("a verb that sent twice ends the run",
         {"answers": {0: [{"method": "GET", "counts": [1, 1]}, {"method": "GET", "counts": [2, 2]}]}}, 1, "should have sent"),
        ("another daemon answering ends the run before the next verb",
         {"status": {"1": {"running": True, "pid": 1, "max_sends": 9}}}, 1, "no longer the one"),
        ("a status that cannot be had ends the run",
         {"status": {"1": None}}, 1, "no longer the one"),
        ("a status answered late ends the run before the next verb",
         {"status_sleep": {"1": 2.2}}, 1, "would start"),
        ("a daemon without the rails sends nothing",
         {"status_default": {"max_sends": None}}, 0, "does not report this run's ceiling"),
        ("a failed answer on another route ends the run",
         {"answers": {0: [{"method": "GET", "route": "profile", "status": 500}, {"method": "GET", "counts": [1, 1]}]}},
         1, "on profile was answered 500"),
        ("a send on a route the run did not schedule ends the run",
         {"answers": {0: [{"method": "GET", "route": "trade"}, {"method": "GET", "counts": [1, 1]}]}}, 1, "did not schedule"),
        ("a line that cannot be read ends the run",
         {"answers": {0: [{"raw": '{"method": "POST", "route": "oauth-token", "status": 429, "ts": "soon"}'},
                          {"method": "GET", "counts": [1, 1]}]}}, 1, "cannot be read"),
        ("a line that cannot be read ends the run before a verb that is due while its writer still runs",
         {"events": [(1.0, "A", "league"), (2.0, "B", "league"), (3.0, "C", "stash")],
          "answers": {1: [{"raw": '{"method": "POST", "route": "oauth-token", "status": 429, "ts": "soon"}'}, {"sleep": 4}]}},
         2, "line 2 of the journal cannot be read"),
        ("a line that cannot be read is named when its verb fails",
         {"answers": {0: [{"raw": '{"method": "POST", "route": "oauth-token", "status": 429, "ts": "soon"}'}, {"exit": 3}]}},
         1, "cannot be read"),
        ("a last line never finished ends the run",
         {"answers": {2: [{"method": "GET", "counts": [2, 2]}, {"tail": '{"method": "POST", "route": "oauth-to'}]}},
         3, "line 5 of the journal cannot be read"),
        ("a line its verb left unfinished ends the run before the next verb",
         {"answers": {0: [{"method": "GET", "counts": [1, 1]}, {"tail": '{"method": "POST", "route": "oauth-to'}]}},
         1, "line 2 of the journal cannot be read"),
        ("a line left unfinished is named when its verb fails",
         {"answers": {0: [{"method": "GET", "counts": [1, 1]}, {"tail": '{"method": "POST", "route": "oauth-to'}, {"exit": 3}]}},
         1, "line 2 of the journal cannot be read"),
        ("an answer that is no 2xx ends the run before a verb that is due while its own still runs",
         {"events": [(1.0, "A", "league"), (2.0, "B", "league"), (3.0, "C", "stash")],
          "answers": {1: [{"method": "GET", "counts": [2, 2], "status": 429}, {"sleep": 4}]}},
         2, "on league was answered 429"),
        ("a report of a restriction ends the run",
         {"answers": {2: [{"method": "GET", "counts": [2, 2], "restricted": 60}]}}, 3, "a restriction"),
        ("a count over its limit ends the run",
         {"answers": {2: [{"method": "GET", "counts": [99, 99]}]}}, 3, "a restriction"),
        ("a token's line beside a verb's is read and passed",
         {"answers": {0: [{"method": "POST", "route": "oauth-token"}, {"method": "GET", "counts": [1, 1]}]}}, 3, "sends:"),
    ]


def selftest(quiet=False, quick=False):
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
        for name, lines, record, holds in cases():
            # a case is its journal's lines, or the whole journal as text or bytes
            whole = "\n".join(lines) + "\n" if isinstance(lines, list) else lines
            pathlib.Path(f"{d}/c").write_bytes(whole if isinstance(whole, bytes) else whole.encode())
            if record:
                pathlib.Path(f"{d}/r").write_text(record, encoding="utf-8")
            with open(f"{d}/t", "w+", encoding="utf-8") as text:
                res = read(f"{d}/c", f"{d}/r" if record else None, out=text)
                text.seek(0)
                if not holds(res, text.read()):
                    failures.append(f"case: {name}")
        # An unfinished last line is judged by the bytes that failed to parse: one finished by the next look is
        # read, and one that stays unfinished is named. A reading that asked the journal twice would stop at the first.
        good, torn = line(100.0, "league", "GET", [1, 1], "a") + "\n", '{"method": "POST", "route": "oauth-to'
        looks = [(good + torn).encode(), (good + good).encode()]
        try:
            if len(settled(lambda: looks.pop(0) if len(looks) > 1 else looks[0], "j", sleep=lambda _: None)) != 2:
                failures.append("driver: a last line finished while it was looked at is not read")
        except Stop:
            failures.append("driver: a last line finished while it was looked at ends the run")
        try:
            settled(lambda: (good + torn).encode(), "j", sleep=lambda _: None)
            failures.append("driver: a last line that stays unfinished is let pass")
        except Stop as stop:
            if "line 2 of the journal cannot be read" not in stop.words:
                failures.append("driver: a last line that stays unfinished is not named by its number")
        # A run whose journal holds no send that can be read still writes its reading, the line counted.
        pathlib.Path(f"{d}/only").write_text('{"method": "POST", "route": "oauth-token", "status": 429, "ts": "soon"}\n', encoding="utf-8")
        write_reading(pathlib.Path(d), pathlib.Path(f"{d}/only"), out=null)
        if "1 line of the journal could not be read" not in pathlib.Path(f"{d}/reading.txt").read_text(encoding="utf-8"):
            failures.append("run: a journal with no send that can be read leaves no reading")
        # A journal that is not there is said in a line, not thrown.
        gone = subprocess.run([sys.executable, "-I", __file__, "read", f"{d}/no-such-journal"], capture_output=True, text=True)
        if gone.returncode != 1 or "cannot be opened" not in gone.stderr or "Traceback" in gone.stderr:
            failures.append("read: a journal that is not there is thrown, not said")
        # A long journal of ordinary use is read in seconds, as a summary.
        lines = [line(1_000_000.0 + i * 12.0, "stash", "GET", [1, min(i + 1, 25)], "a") for i in range(12000)]
        pathlib.Path(f"{d}/big").write_text("\n".join(lines) + "\n", encoding="utf-8")
        with open(f"{d}/t2", "w+", encoding="utf-8") as text:
            began = time.time()
            res = read(f"{d}/big", out=text)
            text.seek(0)
            if time.time() - began > 20 or len(text.read().splitlines()) > 40 or len(res) != 2 \
                    or any(t["sliding"] != (12000, 0, 0) for t in res.values()):
                failures.append("case: a long journal is read quickly, as a summary, and sliding explains it")

        # The driver, against a stand-in for `acq` and a daemon that only sleeps: what ends a run, and that
        # no verb starts after it.
        events = [(1.0, "A", "league"), (2.5, "A", "stash"), (4.0, "C", "stash")]
        clean = [[{"method": "GET", "counts": [1, 1]}],
                 [{"method": "HEAD", "counts": [0, 0]}, {"method": "GET", "counts": [1, 1]}],
                 [{"method": "GET", "counts": [2, 2]}]]
        for name, change, verbs, word in [] if quick else driver_cases():
            w = pathlib.Path(tempfile.mkdtemp(dir=d))
            children = []

            def start(w=w, change=change, children=children):
                child = subprocess.Popen([sys.executable, "-I", "-c", "import time; time.sleep(120)"])
                children.append(child)
                answers = list(clean)
                for k, v in change.get("answers", {}).items():
                    answers[k] = v
                plan = {"pid": child.pid, "answers": answers, "status": change.get("status", {}),
                        "status_sleep": change.get("status_sleep", {}),
                        "status_default": dict({"running": True, "pid": child.pid, "max_sends": 9},
                                               **change.get("status_default", {}))}
                (w / "plan.json").write_text(json.dumps(plan), encoding="utf-8")
                return child

            code, words = drive(change.get("events", events), [sys.executable, "-I", __file__, "_fake"],
                                lambda label: [VERBS[label]], start,
                                dict(os.environ, BUCKET_PROBE_FAKE=str(w)), w, w / "sends.jsonl", 9,
                                origin=time.time(), say=lambda *_: None)
            began = (w / "started").read_text(encoding="utf-8").splitlines() if (w / "started").exists() else []
            if len(began) != verbs or word not in words or (code == 0) != (word == "sends:"):
                failures.append(f"driver: {name} (started {len(began)}, exit {code}: {words.splitlines()[0][:90]})")
            if children[0].poll() is None:
                failures.append(f"driver: {name}: the daemon was left running")
                children[0].kill()
        if not quick:
            # Before any daemon: a preflight that fails, a status that cannot be had, and a daemon already up.
            for name, preflight, said in [("a preflight that fails", ["false"], {"running": False}),
                                          ("a status that cannot be had", ["true"], None),
                                          ("a daemon already up", ["true"], {"running": True, "pid": 7})]:
                w = pathlib.Path(tempfile.mkdtemp(dir=d))
                (w / "plan.json").write_text(json.dumps({"pid": 0, "answers": [], "status_default": said}), encoding="utf-8")
                acq, env, called = [sys.executable, "-I", __file__, "_fake"], dict(os.environ, BUCKET_PROBE_FAKE=str(w)), []
                code, words = drive(events, acq, lambda label: [VERBS[label]], lambda: called.append(1), env, w, w / "sends.jsonl", 9,
                                    origin=time.time(), before=lambda: prepare(acq, env, preflight, env), say=lambda *_: None)
                if called or code == 0 or "nothing was started" not in words:
                    failures.append(f"driver: {name} did not end the run before its daemon")
            # A terminating signal to the driver alone stops its daemon.
            w = pathlib.Path(tempfile.mkdtemp(dir=d))
            waiting = subprocess.Popen([sys.executable, "-I", __file__, "_wait", str(w)])
            for _ in range(200):
                if (w / "driver.tsv").exists():
                    break
                time.sleep(0.05)
            child = json.loads((w / "plan.json").read_text(encoding="utf-8"))["pid"]
            waiting.terminate()
            try:
                code = waiting.wait(timeout=30)
                os.kill(child, 0)
                failures.append("driver: a terminated driver left its daemon running")
                os.kill(child, signal.SIGKILL)
            except ProcessLookupError:
                if code != 128 + signal.SIGTERM:
                    failures.append(f"driver: a terminated driver exited {code}")
            except subprocess.TimeoutExpired:
                waiting.kill()
                failures.append("driver: a terminated driver did not exit")
            # The mock login asks nothing of any host but this machine.
            real = '{"authorize_url":"https://www.pathofexile.com/oauth/authorize?client_id=x&redirect_uri=http%3A%2F%2F127.0.0.1%3A46707%2Fauth"}'
            if approve_url(real) is not None or not (approve_url('{"authorize_url":"http://127.0.0.1:36957/authorize?state=s"}') or "").endswith("/approve?state=s"):
                failures.append("driver: the mock login's URL is not held to this machine")
            try:
                LoopbackOnly().redirect_request(urllib.request.Request("http://127.0.0.1/"), None, 302, "", {}, "https://www.pathofexile.com/")
                failures.append("driver: the mock login follows a redirect off this machine")
            except Stop:
                pass
            # A fault of the driver's own after its daemon is up still stops the daemon.
            w = pathlib.Path(tempfile.mkdtemp(dir=d))
            children = []

            def start(w=w, children=children):
                child = subprocess.Popen([sys.executable, "-I", "-c", "import time; time.sleep(120)"])
                children.append(child)
                (w / "plan.json").write_text(json.dumps({"pid": child.pid, "answers": clean, "status_default": {
                    "running": True, "pid": child.pid, "max_sends": 9}}), encoding="utf-8")
                return child
            try:
                drive(events, [sys.executable, "-I", __file__, "_fake"], lambda label: [VERBS[label]], start,
                      dict(os.environ, BUCKET_PROBE_FAKE=str(w)), w / "no-such-directory", w / "sends.jsonl", 9,
                      origin=time.time(), say=lambda *_: None)
                failures.append("driver: a run directory that does not exist raised nothing")
            except OSError:
                pass
            if children[0].poll() is None:
                failures.append("driver: its own fault left the daemon running")
                children[0].kill()
    for f in sorted(set(failures))[:20]:
        print(f"FAIL {f}")
    if failures:
        sys.exit(1)
    if not quiet:
        print(f"selftest: 600 simulated runs. {len(told)} windows name their server's reading among floor, sliding and up; "
              f"character-list's 10 s window tells up from the other two and no more. No window passes its limit "
              f"({len(schedule())} GETs, ceiling {CEILING}). {len(cases()) + 1} reader cases, the boundary and "
              f"{len(driver_cases()) + 6} driver cases hold.")


# ---------------------------------------------------------------- run

class Stop(Exception):
    """The run ends: nothing more is sent."""
    def __init__(self, code, words):
        super().__init__(words)
        self.code, self.words = code, words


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


def status(acq, env):
    """The daemon's status as `acq` gives it, or None when it could not be had."""
    try:
        out = subprocess.run(acq + ["daemon", "status", "--json"], env=env, capture_output=True, text=True, timeout=20)
        got = json.loads(out.stdout) if out.returncode == 0 else None
        return got if isinstance(got, dict) else None
    except (OSError, ValueError, subprocess.TimeoutExpired):
        return None


def judge(new, label, first):
    """What is wrong with the journal lines one verb left on its route, or None."""
    want = (["HEAD"] if first and label in PROBED else []) + ["GET"]
    if [r["method"] for r in new] != want:
        return f"{label}: the journal shows {[r['method'] for r in new] or 'no line'} where this verb should have sent {want}"
    for r in new:
        if r["policy"] != f"{label}-request-limit" or not r["windows"]:
            return f"{label}: a {r['method']} carries no report of {label}-request-limit that can be read"
        if r["restricted"] or any(count > limit for count, limit in r["windows"].values()):
            return (f"{label}: GGG reports a restriction, or a count over its limit, beside a {r['status']} "
                    f"(the live-run skill, \"If a run stops\")")
        said = sorted((rule, limit, period) for (rule, period), (_, limit) in r["windows"].items())
        held = sorted(("account", limit, period) for limit, period in POLICIES[label])
        if said != held:
            return (f"{label}: GGG reports the windows {said} where this tool holds {held}. "
                    f"Change POLICIES, run `selftest`, and read `plan` before another run")
        own = 0 if r["method"] == "HEAD" else 1
        counts = [count for count, _ in r["windows"].values()]
        if first and any(c != own for c in counts):
            return (f"{label}: a first {r['method']} reports {counts} where this run's own requests, a HEAD uncounted, make "
                    f"{own}. Either something else has used this account within the window, or GGG counts this HEAD now: "
                    f"wait six minutes and run again, and if it reports the same the HEAD is counted")
    return None


def settled(look, journal, sleep=time.sleep):
    """The journal's sends, every line of it read, or a Stop that names the first line that cannot be. `look()` is
    the journal's bytes now. A last line with no end may be one the daemon is writing at this instant, which takes
    it no time worth the name: the journal is looked at again, three times in 150 ms, and a line still unfinished
    then is one that cannot be read, whoever wrote it and whatever still runs. Each look is judged by its own bytes."""
    for wait in (0.05, 0.05, 0.05, 0):
        data, lost = look(), []
        rows = parse_journal(journal, lost, data)
        if not lost:
            return rows
        if not wait or data.endswith(b"\n"):
            break
        sleep(wait)
    raise Stop(1, f"*** line {lost[0]} of the journal cannot be read, so what it holds was not judged.\n"
                  f"*** Nothing more is sent. Read {journal} before anything else "
                  f"(the live-run skill, \"If a run stops\").")


def write_reading(run_dir, journal, out=sys.stdout):
    """Writes a run's reading beside its journal, whatever the journal holds, and prints it with one line a window."""
    with open(run_dir / "reading.txt", "w", encoding="utf-8") as f:
        res = read(journal, run_dir / "driver.tsv" if (run_dir / "driver.tsv").exists() else None, out=f, table=True)
    print(file=out)
    print((run_dir / "reading.txt").read_text(encoding="utf-8"), file=out)
    for (policy, _, rule, period), tallies in sorted(res.items()):
        print(f"{policy}, {period} s: {', '.join(fitting(tallies)) or 'no reading explains it alone'}", file=out)


def prepare(acq, env, preflight, shell):
    """Raises Stop unless the preflight command passes and a status then says that no daemon is up."""
    if subprocess.run(preflight, env=shell).returncode != 0:
        raise Stop(1, "*** the preflight refused; nothing was started")
    absent = status(acq, env)
    if absent is None or absent.get("running") is not False or absent.get("pid"):
        raise Stop(1, "*** could not establish that no daemon is up (`acq daemon status`); nothing was started")


def drive(ev, acq, argv, start_daemon, env, run_dir, journal, ceiling, origin=None, before=None, after_start=None, say=print):
    """Runs `before`, starts the daemon, runs the schedule's verbs under the checks the module's doc lists, and
    stops the daemon. Returns (exit code, the words of its ending). `acq` is the command's first words and
    `argv(label)` a verb's."""
    try:
        if before:
            before()
    except Stop as s:
        return s.code, s.words
    interrupted = []

    def terminated(signum, _frame):
        raise Stop(128 + signum, "*** terminated; nothing more is sent.")
    handlers = {sig: signal.signal(sig, terminated) for sig in (signal.SIGTERM, signal.SIGHUP)}
    daemon = start_daemon()

    def stop_daemon():
        if daemon.poll() is None:
            if not interrupted:
                daemon.terminate()  # the daemon drains on a terminating signal and leaves (C133); a Ctrl-C reached it already
            try:
                daemon.wait(timeout=25)
            except subprocess.TimeoutExpired:
                daemon.kill()
                daemon.wait()
    atexit.register(stop_daemon)
    try:
        return body(ev, acq, argv, daemon, env, run_dir, journal, ceiling, origin, after_start, say)
    except Stop as s:
        return s.code, s.words
    except KeyboardInterrupt:
        interrupted.append(True)
        return 130, "*** stopped; nothing more is sent."
    finally:
        stop_daemon()
        atexit.unregister(stop_daemon)
        for sig, handler in handlers.items():
            signal.signal(sig, handler)


def body(ev, acq, argv, daemon, env, run_dir, journal, ceiling, origin, after_start, say):
    def owned():
        got = status(acq, env)
        return bool(got) and got.get("pid") == daemon.pid and daemon.poll() is None

    for _ in range(100):
        if owned():
            break
        time.sleep(0.1)
    else:
        raise Stop(1, f"*** the daemon this run started is not the one that answers; see {run_dir}/acqd.txt. Nothing was sent.")
    got = status(acq, env)
    if find(got, "max_sends") != ceiling:
        raise Stop(1, "*** the daemon does not report this run's ceiling; nothing was sent.")
    with open(run_dir / "driver.tsv", "w", encoding="utf-8") as log, open(run_dir / "acq-stderr.txt", "w", encoding="utf-8") as errs:
        if after_start:
            after_start(errs)
        now = time.time()
        if origin is None:
            origin = (int(now) // 60) * 60
            while origin + ev[0][0] < now + 3:
                origin += 60
        log.write(f"# minute\t{origin}\nphase\tlabel\ttarget\tstarted\tended\texit\n")
        clock = lambda t: datetime.datetime.fromtimestamp(t).strftime("%H:%M:%S")
        say(f"the first request goes at {clock(origin + ev[0][0])} and the last at {clock(origin + ev[-1][0])}, "
            f"{int(origin + ev[-1][0] - now)} s from now; Ctrl-C stops it.")
        running, read_to, opened, others_to = [], {}, set(), [0]

        def whole():
            return settled(lambda: journal.read_bytes() if journal.exists() else b"", journal)

        def others(rows):
            """Every line not yet looked at, a running verb's too: on one of the five routes, or a token's or a
            login's, and written by the run's daemon with a 2xx. What a verb's own lines must hold besides is judge's."""
            for r in rows[others_to[0]:]:
                base = r["route"].split("@")[0]
                if base not in VERBS and base not in AUXILIARY:
                    raise Stop(1, f"*** the journal holds a {r['method']} on {base or 'no route'}, which this run did not "
                                  f"schedule.\n*** Nothing more is sent.")
                if r["pid"] != daemon.pid or not (isinstance(r["status"], int) and 200 <= r["status"] < 300):
                    raise Stop(1, f"*** a {r['method']} on {base} was answered {r['status']}, or written by a daemon this run "
                                  f"did not start (the live-run skill, \"If a run stops\").\n*** Nothing more is sent.")
            others_to[0] = len(rows)

        def reap(only=None, block=False):
            for item in list(running):
                proc, phase, label, at, started = item
                if only is not None and label != only:
                    continue
                if block:
                    proc.wait()
                if proc.poll() is None:
                    continue
                running.remove(item)
                log.write(f"{phase}\t{label}\t{at}\t{started - origin:.3f}\t{time.time() - origin:.3f}\t{proc.returncode}\n")
                log.flush()
                if proc.returncode != 0:
                    others(whole())  # what the journal says of it comes first
                    raise Stop(1, f"*** the verb for {label} (phase {phase}) failed; nothing more is sent.\n"
                                  f"*** Read {run_dir}/acq-stderr.txt and the journal before anything else "
                                  f"(the live-run skill, \"If a run stops\").")
                rows = whole()
                others(rows)
                mine = [r for r in rows if r["route"].split("@")[0] == label]
                wrong = judge(mine[read_to.get(label, 0):], label, label not in opened)
                read_to[label] = len(mine)
                opened.add(label)
                if wrong:
                    raise Stop(1, f"*** {wrong}.\n*** Nothing more is sent.")

        for at, phase, label in ev:
            while time.time() < origin + at:
                reap()
                time.sleep(min(0.02, max(0.0, origin + at - time.time())))
            reap(only=label, block=True)  # a route's lines are read before the route is used again
            if not owned():
                raise Stop(1, "*** the daemon this run started is no longer the one that answers; nothing more is sent.")
            others(whole())  # no verb starts after a line that cannot be read, or one off the five routes that failed
            late = time.time() - origin - at  # taken after the last thing that can wait
            if late > LATE:
                reap(block=True)
                raise Stop(1, f"*** a verb would start {late:.1f} s late (a sleeping machine, a slow daemon?); nothing more is sent.")
            started = time.time()
            running.append((subprocess.Popen(acq + argv(label), env=env, stdout=subprocess.DEVNULL, stderr=errs),
                            phase, label, at, started))
            say(f"  {clock(started)}  {phase}  {label}")
            if phase == "A":
                reap(block=True)  # a route's first use is read before any other verb starts
        reap(block=True)
        rows = whole()
        others(rows)
        for label in VERBS:
            if sum(1 for r in rows if r["route"].split("@")[0] == label) != read_to.get(label, 0):
                raise Stop(1, f"*** {label}: the journal holds lines this run's verbs did not leave.")
    by = {}
    for r in rows:
        by[r["method"]] = by.get(r["method"], 0) + 1
    return 0, f"sends: {' '.join(f'{n} {m}' for m, n in sorted(by.items()))}; every line read, every answer a 2xx"


def loopback(url):
    """Whether a URL's own destination is this machine, whatever its query names."""
    parts = urllib.parse.urlsplit(url)
    return parts.scheme == "http" and parts.hostname in ("127.0.0.1", "localhost", "::1")


def approve_url(printed):
    """The mock's approve URL from a line `acq auth --no-browser --json` printed, or None unless it is on this machine."""
    found = re.search(r'"authorize_url"\s*:\s*"([^"]+)"', printed)
    url = found.group(1).replace("/authorize?", "/approve?") if found else None
    return url if url and loopback(url) else None


class LoopbackOnly(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        if not loopback(newurl):
            raise Stop(1, "*** the mock login was redirected off this machine; nothing was sent there.")
        return super().redirect_request(req, fp, code, msg, headers, newurl)


def mock_login(acq, env, errs):
    """Logs a mock account in, as the mock-session skill does by hand: the mock approves any authorize URL.
    Nothing is asked of any host but this machine."""
    proc = subprocess.Popen(acq + ["auth", "--no-browser", "--json"], env=env, stdout=subprocess.PIPE, stderr=errs, text=True)
    url = None
    for _ in range(50):
        printed = proc.stdout.readline()
        if "authorize_url" in printed:
            url = approve_url(printed)
            break
    if not url:
        proc.kill()
        proc.wait()
        raise Stop(1, "*** the mock login printed no authorize URL on this machine; nothing was sent.")
    urllib.request.build_opener(urllib.request.ProxyHandler({}), LoopbackOnly).open(url, timeout=20).read()
    if proc.wait(timeout=30) != 0:
        raise Stop(1, "*** the mock login failed; nothing was sent.")


def run(a):
    selftest(quiet=True, quick=True)  # a schedule that could pass a limit, or a reader that misnames a server, sends nothing
    if not (a.tab and a.character):
        sys.exit("*** name a stash tab and a character: --tab <id> --character <name>")
    env = dict(os.environ)
    for v in LEFTOVER + ([] if a.mock else ISOLATION):
        if v in env:
            sys.exit(f"*** {v} is set in this shell; unset it (the live-run skill, \"Before\")")
    if a.mock:
        if env.get("ACQ_PROVIDER") != "mock" or not env.get("ACQ_STORE_DIR"):
            sys.exit("*** --mock wants a mock world: ACQ_PROVIDER=mock and ACQ_STORE_DIR (the mock-session skill)")
    elif not (sys.stdin.isatty() and sys.stderr.isatty()):
        sys.exit("*** a live run is started from a terminal, by the owner")
    if not a.mock:
        # The tree's build defaults to the mock and a world in the tree (C88): a live run names the real
        # provider and the owner's store, by the drivers' one function.
        named = subprocess.run(["bash", "-c", 'set -euo pipefail; . "$1/tools/preflight.sh"; name_the_live_world; printf %s "$ACQ_STORE_DIR"',
                                "bash", str(ROOT)], env=env, capture_output=True, text=True)
        if named.returncode != 0:
            sys.exit("*** " + named.stderr.strip())
        env.update(ACQ_PROVIDER="ggg", ACQ_STORE_DIR=named.stdout)
    acq = [str(ACQ)]
    name = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d-bucket-probe-%H%M%S")
    run_dir = ROOT / "runs" / (("mock/" if a.mock else "") + name)
    run_dir.mkdir(parents=True)
    journal = run_dir / "sends.jsonl"
    ceiling = CEILING + (12 if a.mock else 0)  # a mock token lives a minute: a login and a refresh a minute
    # The live drivers' shared preflight, under the shell options they run it with: the rung's files committed,
    # no daemon up, a locked build, the daemon signed, and what ran written beside what was checked out (C84).
    shell = dict(env, here=str(ROOT), ACQ=str(ACQ), ACQD=str(ACQD), MODE="mock" if a.mock else "live", RUN_DIR=str(run_dir))
    preflight = ["bash", "-c", 'set -euo pipefail; . "$here/tools/preflight.sh"; preflight']
    env["ACQ_NO_SPAWN"] = "1"  # no verb starts a daemon: the only one is the run's, with the rails it says
    league = ["--league", a.league]
    words = {"character-list": [], "league": [], "stash-list": league, "character": [a.character], "stash": [a.tab] + league}

    def start_daemon():
        return subprocess.Popen([str(ACQD)], stdout=open(run_dir / "acqd.txt", "w"), stderr=subprocess.STDOUT,
                                env=dict(env, ACQ_MAX_SENDS=str(ceiling), ACQ_IDLE_SHUTDOWN="900",
                                         ACQ_JOURNAL=str(journal)))

    code, said = drive(schedule(), acq, lambda label: [VERBS[label]] + words[label], start_daemon, env, run_dir, journal, ceiling,
                       before=lambda: prepare(acq, env, preflight, shell),
                       after_start=(lambda errs: mock_login(acq, env, errs)) if a.mock else None)
    if journal.exists():
        write_reading(run_dir, journal)
    if journal.exists() and parse_journal(journal):
        held = subprocess.run(["bash", "-c", 'set -euo pipefail; . "$here/tools/preflight.sh"; provenance_matches_journal "$1"',
                               "-", str(journal)], env=shell).returncode
        code = code or held
    print(said)
    print(f"what was written is in {run_dir}")
    sys.exit(code)


def main():
    if sys.argv[1:2] == ["_fake"]:
        return fake(sys.argv[2:])
    if sys.argv[1:2] == ["_wait"]:
        return fake_wait(sys.argv[2])
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    sub.add_parser("plan")
    sub.add_parser("selftest")
    r = sub.add_parser("run")
    r.add_argument("--tab")
    r.add_argument("--character")
    r.add_argument("--league", default="Standard")
    r.add_argument("--mock", action="store_true", help="the same run in the mock world the environment names")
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
        try:
            read(a.journal, a.driver, a.uncertainty, table=a.table)
        except OSError as e:
            sys.exit(f"*** {e.filename or a.journal} cannot be opened: {e.strerror}")
    else:
        run(a)


if __name__ == "__main__":
    main()
