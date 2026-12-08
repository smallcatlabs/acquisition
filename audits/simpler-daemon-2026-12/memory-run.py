#!/usr/bin/env python3
"""One memory run of audits/simpler-daemon-2026-12 (roadmap/briefs/simpler-daemon-0.md).

    memory-run.py <children> <world dir> [<applies>] [<hold>]

In a fresh mock world of its own (the mock-session skill: `ACQ_PROVIDER=mock`,
`ACQ_NO_KEYRING=1`, the store and the logs under the world), from
`target/release/acq` and its sibling `acqd`:

1. logs in without a browser, and reads the daemon's pid from
   `acq daemon status --json`;
2. samples the daemon's `/proc/<pid>/status` four times a second (VmRSS,
   RssAnon, RssFile, VmHWM) into `<world>/samples.tsv`;
3. after ten idle seconds, submits by hand (`acq submit apply --detach`)
   the children as `<applies>` applies of equal size, one after another
   with no wait between them (1 unless given): each child is the same
   shallow stash of the mock fixture's tab `dump`;
4. waits until the send journal holds a landed GET for every child, then
   until every apply is terminal, then 75 seconds more; given `<hold>`
   seconds (0 unless given), it first waits until the daemon's log says
   every apply ended, read from the file and never asked of the daemon,
   then `<hold>` seconds more, before its first `acq status`;
5. writes `<world>/joined.tsv`, one line a second: the seconds since the
   first submit, the resident memory in kB, the anonymous part, the
   children landed by then (journal lines `GET /stash/Standard/dump` with
   status 200 stamped at or before the sample) and their bodies' bytes
   (that count times one child's `stash`, as `json.dumps` writes it
   compact), and prints the readings the record asks for;
6. stops the daemon.

`ACQ_MOCK_WINDOW_DIVISOR=300` shortens the mock's windows to their
one-second floor. Nothing here reaches GGG, the owner's store or his keyring.
"""

import json
import os
import subprocess
import sys
import threading
import time
from datetime import datetime, timezone

ROOT = subprocess.run(
    ["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True
).stdout.strip()
ACQ = os.path.join(ROOT, "target/release/acq")
ACQD = os.path.join(ROOT, "target/release/acqd")
TAB = "dump"


def main():
    children, world = int(sys.argv[1]), os.path.abspath(sys.argv[2])
    applies = int(sys.argv[3]) if len(sys.argv) > 3 else 1
    hold = float(sys.argv[4]) if len(sys.argv) > 4 else 0
    assert children % applies == 0, "the applies are of equal size"
    os.makedirs(world)  # a fresh world: an existing one is refused here
    env = {
        k: v
        for k, v in os.environ.items()
        if k not in ("ACQ_GGG", "ACQ_TRIPWIRE", "ACQ_MAX_SENDS", "ACQ_IDLE_SHUTDOWN", "ACQ_JOURNAL")
    }
    env.update(
        ACQ_PROVIDER="mock",
        ACQ_NO_KEYRING="1",
        ACQ_STORE_DIR=os.path.join(world, "store"),
        ACQ_LOG_DIR=os.path.join(world, "logs"),
        ACQ_MOCK_WINDOW_DIVISOR="300",
    )

    def acq(*args, check=True):
        done = subprocess.run((ACQ,) + args, env=env, capture_output=True, text=True)
        if check and done.returncode != 0:
            sys.exit(f"acq {' '.join(args)[:80]}: {done.stdout[-400:]}{done.stderr[-400:]}")
        return done.stdout

    # the scripted login of the mock-session skill
    auth_json = os.path.join(world, "auth.json")
    with open(auth_json, "w") as out:
        login = subprocess.Popen([ACQ, "auth", "--no-browser", "--json"], env=env, stdout=out, stderr=subprocess.DEVNULL)
    url = None
    for _ in range(100):
        text = open(auth_json).read()
        if '"authorize_url"' in text:
            url = json.loads(text.splitlines()[0])["authorize_url"]
            break
        time.sleep(0.1)
    assert url, "the login printed no authorize_url"
    subprocess.run(["curl", "-sL", "-o", "/dev/null", url.replace("/authorize?", "/approve?")], check=True)
    login.wait(timeout=60)

    status = json.loads(acq("daemon", "status", "--json"))
    pid, journal = status["pid"], status["rails"]["journal"] if "journal" in status.get("rails", {}) else None
    journal = journal or find_journal(env["ACQ_LOG_DIR"])
    assert os.path.realpath(f"/proc/{pid}/exe") == os.path.realpath(ACQD), "the daemon is the release sibling"
    assert status["provider"] == "mock"

    stop = threading.Event()
    sampler = threading.Thread(target=sample, args=(pid, os.path.join(world, "samples.tsv"), stop))
    sampler.start()
    time.sleep(10)

    params = json.dumps(
        {"jobs": [{"kind": "stash", "params": {"id": TAB}}] * (children // applies)}, separators=(",", ":")
    )
    submitted = time.time()
    parents = [json.loads(acq("submit", "apply", "--params", params, "--detach", "--json"))["job_id"] for _ in range(applies)]
    after_submit = time.time()

    # every child's GET landed, by the journal; then every apply terminal
    quiet_since, seen = time.time(), 0
    while True:
        time.sleep(1)
        got = len(landed_times(journal))
        if got != seen:
            quiet_since, seen = time.time(), got
        if got >= children:
            break
        if time.time() - quiet_since > 600:
            break  # ten minutes with no send landed: the run is judged below
    if hold:
        log = os.path.join(os.path.dirname(journal), "daemon.log")
        ends = [tuple(f"job {p} -> {s}\n" for s in ("done", "failed", "cancelled")) for p in parents]
        for _ in range(2400):
            text = open(log).read()
            if all(any(end in text for end in each) for each in ends):
                break
            time.sleep(0.25)
        end_seen = time.time()
        time.sleep(hold)
    first_status = time.time()
    states = {}
    for _ in range(120):
        states = {p: brief(json.loads(acq("status", str(p), "--json"))) for p in parents}
        if all(s["state"] in ("done", "failed", "cancelled") for s in states.values()):
            break
        time.sleep(1)
    time.sleep(75)
    stop.set()
    sampler.join()

    results = [json.loads(acq("result", str(p), "--json", check=False) or "{}") for p in parents]
    first_child = results[0]["payload"]["child_jobs"][0]
    child = json.loads(acq("result", str(first_child), "--json"))
    body = len(json.dumps(child["payload"]["stash"], separators=(",", ":")).encode())
    succeeded = sum(1 for r in results if r.get("outcome") == "success")
    final = json.loads(acq("daemon", "status", "--json"))
    acq("daemon", "stop", check=False)

    landed = landed_times(journal)
    finished = max(s["finished_at"] or 0 for s in states.values())
    rows = join(os.path.join(world, "samples.tsv"), landed, body, submitted)
    with open(os.path.join(world, "joined.tsv"), "w") as out:
        out.write("seconds\trss_kb\tanon_kb\tlanded\tlanded_bytes\thwm_kb\n")
        for row in rows:
            out.write("\t".join(str(c) for c in row) + "\n")

    def at(moment):  # the last sample at or before a moment
        before = [r for r in rows if r[0] <= moment - submitted]
        return before[-1] if before else rows[0]

    first_landed = min(landed) if landed else None
    idle = at(submitted - 1)
    none_landed = [r for r in rows if after_submit - submitted <= r[0] and r[3] == 0]
    peak = max(rows, key=lambda r: r[1])
    report = {
        "children": children,
        "applies": applies,
        "children_landed_200": len(landed),
        "applies_succeeded": succeeded,
        "every_child_succeeded": len(landed) == children and succeeded == applies,
        "child_stash_bytes": body,
        "idle_rss_kb": idle[1],
        "submitted_none_landed_rss_kb": none_landed[-1][1] if none_landed else None,
        "seconds_submit_took": round(after_submit - submitted, 2),
        "seconds_to_first_landed": round(first_landed - submitted, 2) if first_landed else None,
        "peak_rss_kb": peak[1],
        "peak_at_seconds": peak[0],
        "peak_landed": peak[3],
        "parent_finished_at_seconds": round(finished - submitted, 0),
        "at_parent_end_rss_kb": at(finished + 1)[1],
        "a_minute_after_rss_kb": at(finished + 61)[1],
        "last_sample_rss_kb": rows[-1][1],
        "vm_hwm_kb": rows[-1][5] if len(rows[-1]) > 5 else None,
        "daemon_status_after": {k: final.get(k) for k in ("jobs_running", "jobs_waiting", "in_flight", "max_in_flight")},
        "world": world,
    }
    if hold:
        report["status_held_seconds"] = hold
        report["parent_end_seen_in_log_at_seconds"] = round(end_seen - submitted, 2)
        report["first_status_at_seconds"] = round(first_status - submitted, 2)
    with open(os.path.join(world, "report.json"), "w") as out:
        json.dump(report, out, indent=1)
    print(json.dumps(report, indent=1))


def find_journal(log_dir):
    for folder, _, names in os.walk(log_dir):
        if "sends.jsonl" in names:
            return os.path.join(folder, "sends.jsonl")
    sys.exit("no send journal under the log directory")


def brief(job):
    return {"state": job["state"], "finished_at": job.get("finished_at")}


def sample(pid, path, stop):
    with open(path, "w") as out:
        while not stop.is_set():
            try:
                fields = dict(
                    line.split(":", 1) for line in open(f"/proc/{pid}/status").read().splitlines() if ":" in line
                )
            except OSError:
                break
            kb = [fields[k].split()[0] for k in ("VmRSS", "RssAnon", "RssFile", "VmHWM")]
            out.write(f"{time.time():.3f}\t" + "\t".join(kb) + "\n")
            out.flush()
            stop.wait(0.25)


def landed_times(journal):
    times = []
    try:
        lines = open(journal).read().splitlines()
    except OSError:
        return times
    for line in lines:
        try:
            send = json.loads(line)
        except ValueError:
            continue
        if send.get("method") == "GET" and send.get("path") == f"/stash/Standard/{TAB}" and send.get("status") == 200:
            stamp = datetime.strptime(send["ts"], "%Y-%m-%dT%H:%M:%S.%fZ").replace(tzinfo=timezone.utc)
            times.append(stamp.timestamp())
    return sorted(times)


def join(samples, landed, body, submitted):
    """One row a second: the first sample of each second since the submit."""
    rows, seen, at = [], set(), 0
    for line in open(samples).read().splitlines():
        stamp, rss, anon, _file, hwm = line.split("\t")
        stamp = float(stamp)
        second = int(stamp - submitted) if stamp >= submitted else -int(submitted - stamp) - 1
        if second in seen:
            continue
        seen.add(second)
        while at < len(landed) and landed[at] <= stamp:
            at += 1
        rows.append((second, int(rss), int(anon), at, at * body, int(hwm)))
    return rows


if __name__ == "__main__":
    main()
