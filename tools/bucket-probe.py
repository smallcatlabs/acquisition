#!/usr/bin/env python3
"""bucket-probe: ask GGG how long it counts a hit, and read any send journal for the answer.

    tools/bucket-probe.py plan                                  the schedule; sends nothing
    tools/bucket-probe.py run --tab <id> --character <name>     the live run: the owner's, from a terminal
    tools/bucket-probe.py read <sends.jsonl> [--driver <driver.tsv>]
    tools/bucket-probe.py selftest                              the schedule and the reader against simulated servers

When to run it: before a change to how the limiter paces, and after a sign
that GGG's counting changed (a game update or a league launch, a 429 the
limiter did not predict, a policy whose windows changed). `read` needs no
run: it reads the journal of any ordinary use, and says less the fewer
requests fell near a window's edge.

The question (ground truth N62, N13). A window of period P is counted in
buckets of b seconds. A hit that arrives inside a bucket is counted
  floor     from the bucket's start: until that start + P (N62, what real traffic shows)
  sliding   for exactly P after it arrived
  up        to the bucket's end and P more (the reading N13's margin is for)
Three requests tell them apart on one window: the first early in a bucket,
the second just after that bucket's start + P, the third just after the
first + P and before the bucket's end + P. Each answer reports the count
after its own request: 1 then 2 under floor, 2 then 2 under sliding, 2 then
3 under up.

`run` is a live run under `.claude/skills/live-run/SKILL.md`. It sends
nothing itself: it starts `acqd` under the rails (the tripwire and a send
ceiling) and runs ordinary `acq` verbs at chosen instants of the UTC clock,
so every request is the daemon's, through its choke point, in its journal.
It ends at once if a first report counts a hit this run did not send. No
request can take a window past its limit under any reading: `selftest`
holds every window's fullest count, under each reading, to the limits
below, and `plan` prints them (2 of 2 at the tightest, and that only if
GGG counts a hit longest). If GGG changes a limit, change POLICIES first
and run `selftest`.

`--tab` is a plain stash tab's id as `acq tabs` lists it and `--character`
a character's name as `acq characters` lists it, both in `--league`. They
go to `acq` and nowhere else. What `read` prints holds policy names, times
within the run and counts: no path, no account, no header value but the
rate-limit family's.
"""
import argparse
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

# Each policy's windows as (limit, period in seconds), as GGG reported them in 2026 (N7, N39, N40).
POLICIES = {
    "stash": [(15, 10), (30, 300)],
    "stash-list": [(10, 15), (30, 60)],
    "character": [(5, 10), (30, 300)],
    "character-list": [(2, 10), (5, 300)],
    "league": [(5, 10), (10, 60)],
}
PROBED = ["character-list", "stash-list", "character", "stash"]  # routes whose first use sends a HEAD (league's does not)


def bucket_of(window_index):
    """The bucket GGG named for the four data policies (N12): 5 s for a first window, a minute after."""
    return 5 if window_index == 0 else 60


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


def alive(reading, b, period, a, t):
    if reading == "sliding":
        return t - a < period
    if reading == "floor":
        return t < math.floor(a / b) * b + period
    return t < math.ceil(a / b) * b + period


# ---------------------------------------------------------------- read

def parse_journal(path):
    rows = []
    for line in open(path, encoding="utf-8"):
        try:
            j = json.loads(line)
        except ValueError:
            continue
        if "method" not in j:
            continue
        ts = datetime.datetime.strptime(j["ts"], "%Y-%m-%dT%H:%M:%S.%fZ").replace(tzinfo=datetime.timezone.utc).timestamp()
        rate = j.get("rate") or {}
        counts, periods, limits = [], [], []
        for rule in (rate.get("x-rate-limit-rules") or "").split(","):
            rule = rule.strip().lower()
            state, limit = rate.get(f"x-rate-limit-{rule}-state"), rate.get(f"x-rate-limit-{rule}")
            if state and limit:
                counts += [int(w.split(":")[0]) for w in state.split(",")]
                periods += [int(w.split(":")[1]) for w in limit.split(",")]
                limits += [int(w.split(":")[0]) for w in limit.split(",")]
        rows.append({"ts": ts, "method": j["method"], "status": j.get("status"), "route": j.get("route"),
                     "policy": rate.get("x-rate-limit-policy"), "counts": counts, "periods": periods, "limits": limits})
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


def read(journal, driver=None, uncertainty=0.35, out=sys.stdout):
    """Prints the reading; returns {(policy, window index): [names of the readings that explain every report]}."""
    rows = parse_journal(journal)
    spans = parse_driver(driver) if driver else {}
    route_policy = {r["route"]: r["policy"] for r in rows if r["policy"]}
    by = {}
    for r in rows:
        policy = r["policy"] or route_policy.get(r["route"])  # an answer with no headers still arrived on its route's policy
        if not policy:
            continue
        # A request arrived after its verb started and before its line was written; without a driver's
        # record, within `uncertainty` before the line.
        lo = r["ts"] - uncertainty
        for started, ended in spans.get(policy.replace("-request-limit", ""), []):
            if started <= r["ts"] <= ended + 0.5:
                lo = started
        by.setdefault(policy, []).append(dict(r, lo=min(lo, r["ts"])))
    if not by:
        print("no report in this journal", file=out)
        return {}
    minute = math.floor(min(r["ts"] for rs in by.values() for r in rs) / 60) * 60
    print("times are seconds after the UTC minute the journal begins in; a count is beside the least and the most\n"
          "each reading allows from this journal's own requests. LOW refutes a reading (no other client can\n"
          "cause it); high means a hit this journal does not hold, or a reading that lets hits go too soon.\n", file=out)
    fits = {}
    for policy in sorted(by):
        rs = sorted(by[policy], key=lambda r: r["ts"])
        shape = next((r for r in rs if r["counts"]), None)
        if not shape:
            continue
        for w, period in enumerate(shape["periods"]):
            buckets = [5] if w == 0 else [60, 5]
            readings = [("floor", b) for b in buckets] + [("sliding", 0)] + [("up", b) for b in buckets]
            names = [f"{r} {b}" if b else r for r, b in readings]
            print(f"{policy}, window {shape['limits'][w]} per {period} s", file=out)
            print("     time  method  status  count   " + "  ".join(f"{n:>10}" for n in names), file=out)
            tally = {n: [0, 0, 0] for n in names}
            for k, r in enumerate(rs):
                if w >= len(r["counts"]):
                    continue
                cells = []
                for (reading, b), name in zip(readings, names):
                    least = most = 0 if r["method"] == "HEAD" else 1
                    for q in rs[:k]:
                        if q["method"] == "HEAD":
                            continue
                        corners = [alive(reading, b, period, x, y) for x in (q["lo"], q["ts"]) for y in (r["lo"], r["ts"]) if x <= y]
                        corners = corners or [alive(reading, b, period, q["lo"], r["ts"])]
                        least += all(corners)
                        most += any(corners)
                    c = r["counts"][w]
                    verdict = "LOW" if c < least else "high" if c > most else "ok"
                    tally[name][("ok", "LOW", "high").index(verdict)] += 1
                    cells.append(f"{(str(least) if least == most else f'{least}-{most}') + ' ' + verdict:>10}")
                print(f"  {r['ts'] - minute:7.1f}  {r['method']:>6}  {r['status']!s:>6}  {r['counts'][w]:>5}   " + "  ".join(cells), file=out)
            for name in names:
                ok, low, high = tally[name]
                word = "REFUTED" if low else "explains every report" if not high else "needs hits this journal does not hold"
                print(f"  {name:>10}: {ok} explained, {low} below, {high} above: {word}", file=out)
            fits[(policy, w)] = [n for n in names if tally[n][1] == 0 and tally[n][2] == 0]
            print(file=out)
    return fits


# ---------------------------------------------------------------- selftest

def simulate(reading, rng, path, driver):
    """Writes the journal and the driver's record a run would leave against a server of one reading."""
    hits = {p: [] for p in POLICIES}
    lines, spans = [], ["# minute\t0\n", "phase\tlabel\ttarget\tstarted\tended\texit\n"]
    opened = set()
    worst = {}

    def answer(label, method, arrive, ts):
        counts = []
        for w, (limit, period) in enumerate(POLICIES[label]):
            n = sum(alive(reading, bucket_of(w), period, a, arrive) for a in hits[label]) + (method != "HEAD")
            counts.append(n)
            worst[(label, w)] = max(worst.get((label, w), 0), n)
        if method != "HEAD":
            hits[label].append(arrive)
        stamp = datetime.datetime.fromtimestamp(ts, datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.%f")[:-3] + "Z"
        lines.append(json.dumps({"ts": stamp, "method": method, "route": label, "status": 200, "rate": {
            "x-rate-limit-policy": f"{label}-request-limit", "x-rate-limit-rules": "Account",
            "x-rate-limit-account": ",".join(f"{m}:{p}:60" for m, p in POLICIES[label]),
            "x-rate-limit-account-state": ",".join(f"{c}:{p}:0" for c, (_, p) in zip(counts, POLICIES[label]))}}))

    for at, phase, label in schedule():
        t = at + rng.uniform(0.0, 0.03)  # the verb's start
        started = t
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
    """{(label, window index): the most hits any reading puts in that window}, over simulated runs."""
    rng, most = random.Random(1), {}
    with tempfile.TemporaryDirectory() as d:
        for reading in ("floor", "sliding", "up"):
            for _ in range(50):
                for key, n in simulate(reading, rng, f"{d}/j", f"{d}/d").items():
                    most[key] = max(most.get(key, 0), n)
    return most


def selftest():
    rng = random.Random(20261208)
    failures = []
    null = open(os.devnull, "w")
    with tempfile.TemporaryDirectory() as d:
        for reading in ("floor", "sliding", "up"):
            for trial in range(200):
                worst = simulate(reading, rng, f"{d}/j", f"{d}/d")
                for (label, w), n in worst.items():
                    if n > POLICIES[label][w][0]:
                        failures.append(f"{reading}: {label} window {w} held {n} hits, over its limit {POLICIES[label][w][0]}")
                fits = read(f"{d}/j", f"{d}/d", out=null)
                for (policy, w), names in fits.items():
                    label = policy.replace("-request-limit", "")
                    truth = "sliding" if reading == "sliding" else f"{reading} {bucket_of(w)}"
                    three = {f"floor {bucket_of(w)}", "sliding", f"up {bucket_of(w)}"}
                    got = three & set(names)
                    if truth not in names:
                        failures.append(f"{reading}: {policy} window {w}: the true reading does not explain its own reports")
                    elif (label, w) == ("character-list", 0):
                        # two requests only: they tell `up` from the other two, and no more
                        if (f"up {bucket_of(w)}" in got) != (reading == "up"):
                            failures.append(f"{reading}: {policy} window {w}: `up` is not told apart")
                    elif got != {truth}:
                        failures.append(f"{reading}: {policy} window {w}: {sorted(got)} all explain the run, trial {trial}")
                if len(fits) != sum(len(v) for v in POLICIES.values()):
                    failures.append(f"{reading}: {len(fits)} windows read, not every one")
    for f in sorted(set(failures))[:20]:
        print(f"FAIL {f}")
    if failures:
        sys.exit(1)
    print(f"selftest: 600 simulated runs; every window names its server's reading and no window passes its limit "
          f"({len(schedule())} GETs, ceiling {CEILING})")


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
    try:
        out = subprocess.run([str(ACQ), "daemon", "status", "--json"], env=env, capture_output=True, text=True, timeout=20)
        return json.loads(out.stdout or "{}")
    except (OSError, ValueError, subprocess.TimeoutExpired):
        return {}


def run(a):
    selftest()  # a schedule that could pass a limit, or a reader that misnames a server, sends nothing
    ev = schedule()
    if not (a.tab and a.character):
        stop("name a stash tab and a character: --tab <id> --character <name>")
    if not (ACQ.exists() and ACQD.exists()):
        stop("no target/debug/acq and acqd: cargo build --workspace first")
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

    stamp = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d-bucket-probe-%H%M%S")
    run_dir = ROOT / "runs" / (("mock/" if a.mock else "") + stamp)
    run_dir.mkdir(parents=True)
    journal = pathlib.Path(a.attach) if a.attach else run_dir / "sends.jsonl"
    first_line = len(parse_journal(journal)) if a.attach else 0
    log = open(run_dir / "driver.tsv", "w", encoding="utf-8")
    errs = open(run_dir / "acq-stderr.txt", "w", encoding="utf-8")

    if a.attach:
        if not status(env).get("pid"):
            stop("--attach: no daemon is up in this world")
    else:
        if status(env).get("pid"):
            stop("a daemon is up: `acq daemon stop` until it says it is not running")
        denv = dict(env, ACQ_TRIPWIRE="1", ACQ_MAX_SENDS=str(CEILING), ACQ_IDLE_SHUTDOWN="900", ACQ_JOURNAL=str(journal))
        subprocess.Popen([str(ACQD)], env=denv, stdout=open(run_dir / "acqd.txt", "w"), stderr=subprocess.STDOUT)
        for _ in range(100):
            if status(env).get("pid"):
                break
            time.sleep(0.1)
        else:
            stop(f"the daemon did not come up; see {run_dir}/acqd.txt")

    def finish(code, words):
        if not a.attach:
            subprocess.run([str(ACQ), "daemon", "stop"], env=env, capture_output=True)
        log.close()
        errs.close()
        print(words)
        print(f"what was written is in {run_dir}")
        sys.exit(code)

    signal.signal(signal.SIGINT, lambda *_: finish(130, "\n*** stopped; nothing more is sent."))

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

    checked = False
    for at, phase, label in ev:
        while time.time() < minute + at:
            reap()
            time.sleep(min(0.02, max(0.0, minute + at - time.time())))
        if phase != "A" and not checked:
            # Before anything is timed: each policy's first report counts this run's hits alone.
            reap(block=True)
            checked = True
            seen = set()
            for r in parse_journal(journal)[first_line:]:
                if r["policy"] and r["policy"] not in seen:
                    seen.add(r["policy"])
                    if any(c > (0 if r["method"] == "HEAD" else 1) for c in r["counts"]):
                        finish(1, f"*** {r['policy']}'s first report counts {r['counts']}: something else has used this "
                                  f"account within its window.\n*** Nothing more is sent. Find it, wait six minutes, run again.")
            print("each policy's first report counts this run's requests alone; the timed requests follow.")
        started = time.time()
        running.append((subprocess.Popen([str(ACQ)] + verb(label, a), env=env, stdout=subprocess.DEVNULL, stderr=errs),
                        phase, label, at, started))
        print(f"  {clock(started)}  {phase}  {label}")
    reap(block=True)
    log.flush()

    rows = parse_journal(journal)[first_line:]
    by = {}
    for r in rows:
        by[r["method"]] = by.get(r["method"], 0) + 1
    bad = sum(1 for r in rows if not (isinstance(r["status"], int) and 200 <= r["status"] < 300))
    with open(run_dir / "reading.txt", "w", encoding="utf-8") as f:
        fits = read(journal, run_dir / "driver.tsv", out=f)
    print()
    print((run_dir / "reading.txt").read_text(encoding="utf-8"))
    for (policy, w), names in sorted(fits.items()):
        print(f"{policy} window {w}: {', '.join(names) if names else 'no reading explains it alone'}")
    finish(0, f"sends: {' '.join(f'{n} {m}' for m, n in sorted(by.items()))}; answers that were not 2xx: {bad}")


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
    d.add_argument("--uncertainty", type=float, default=0.35, help="without --driver: seconds a request arrived before its line")
    a = p.parse_args()
    if a.cmd == "plan":
        for at, phase, label in schedule():
            print(f"  M+{int(at // 60)}:{at % 60:04.1f}   {phase}   {label}")
        most = fullest()
        for label, windows in POLICIES.items():
            print(f"  {label}: at most " + ", ".join(f"{most[(label, w)]} of {m} per {p} s" for w, (m, p) in enumerate(windows)))
        print(f"{len(schedule())} GETs over {int(schedule()[-1][0] - schedule()[0][0])} s, and a HEAD on four routes' "
              f"first use; the ceiling is {CEILING} sends")
    elif a.cmd == "selftest":
        selftest()
    elif a.cmd == "read":
        read(a.journal, a.driver, a.uncertainty)
    else:
        run(a)


if __name__ == "__main__":
    main()
