#!/usr/bin/env python3
"""mock_world_test.py: what `tools/mock_world.py` promises, and the tools
that start programs through it, each against a program written here that
says what environment it was given. No daemon and no build; a few seconds,
most of them deadlines waited out at the same time.

    python3 -I tools/mock_world_test.py        # `tools/arch-check.sh` runs it (check 19)
"""
import concurrent.futures
import http.server
import importlib.util
import json
import os
import shutil
import signal
import stat
import subprocess
import sys
import tempfile
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
SEAT = os.path.join(HERE, "..", ".claude", "skills", "seat")
sys.path.insert(0, HERE)
import mock_world  # noqa: E402

# A program's own knob, one no program has yet, and the allocator's.
LEFT = {"ACQ_JOURNAL": "0", "ACQ_MOCK_DEGRADED_HEAD": "1", "ACQ_ZZ_NOT_YET": "it's", "MIMALLOC_ZZ": "1"}
KEPT = {"ZZ_KEPT": "1"}
# The test's own bound on a command, above every deadline a case gives one
# and below the time a fake `acq` waits.
BOUND = 20
fails = []


def check(cond, what):
    print(f"mock_world_test: {'ok' if cond else 'FAIL'}: {what}")
    if not cond:
        fails.append(what)


def load(folder, name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(folder, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def program(path, body):
    with open(path, "w", encoding="utf-8") as f:
        f.write(f"#!{sys.executable} -I\nimport json, os, sys\n{body}")
    os.chmod(path, os.stat(path).st_mode | stat.S_IXUSR)
    return path


def start(command, **more):
    """A command of a group of its own, which all it starts is in."""
    return subprocess.Popen(command, env={**os.environ, **more}, start_new_session=True,
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)


def kill(p):
    """End whatever is left of a command's group, itself gone or not."""
    try:
        os.killpg(p.pid, signal.SIGKILL)
    except (ProcessLookupError, PermissionError):  # none left; macOS says the second of a group that has only ended ones
        pass


def finish(p, release=None):
    """A command's exit and both streams, waited for no longer than
    BOUND: past it, all it started is killed and the mock's held answer let
    go, and the exit is a killed one's, which no case takes as right."""
    try:
        out, err = p.communicate(timeout=BOUND)
    except subprocess.TimeoutExpired:
        kill(p)
        if release:
            release.set()
        out, err = p.communicate()
        return -signal.SIGKILL, out, err + f"mock_world_test: still ran after {BOUND} s\n"
    return p.returncode, out, err


def in_the_world(got, world):
    """What is wrong with a program's environment, or nothing: a leftover
    in it, a value of the world's that is not the world's, or the rest of
    the caller's environment gone."""
    left = [k for k in LEFT if k in got]
    wrong = [k for k, v in mock_world.values(world).items() if got.get(k) != v]
    return left + wrong + [k for k in KEPT if k not in got]


def the_environment(work):
    world = os.path.join(work, "a world")
    check(not in_the_world(mock_world.env(world), world) and mock_world.env(world, ACQ_NO_SPAWN="1")["ACQ_NO_SPAWN"] == "1",
          "a leftover reaches no program given a mock world's environment, and the world's own do")
    code, out, _ = finish(start(["bash", "-c", 'set -e; lines=$("$1" -I "$2" env "$3"); eval "$lines"; "$1" -I -c '
                           '"import json, os; print(json.dumps(dict(os.environ)))"', "bash", sys.executable,
                           os.path.join(HERE, "mock_world.py"), world]))
    check(code == 0 and not in_the_world(json.loads(out), world),
          "a leftover reaches no program of a shell that evaluated its lines, a space in the world's path or not")
    # `run`: the command in the world, its own exit, and a name no shell can clear dropped like any other.
    odd = "ACQ_X; echo unexpected"
    tells = program(os.path.join(work, "tells"), "print(json.dumps([sys.argv[1:], dict(os.environ)]))\nsys.exit(7)\n")
    tool = [sys.executable, "-I", os.path.join(HERE, "mock_world.py")]
    code, out, _ = finish(start([*tool, "run", world, "--", tells, "--", "a b"], **{odd: "1"}))
    args, got = json.loads(out or "[[], {}]")
    check(code == 7 and args == ["--", "a b"] and not in_the_world(got, world) and odd not in got,
          "a command run in a world has its environment alone, its own arguments and its own exit")
    code, out, err = finish(start([*tool, "env", world], **{odd: "1"}))
    check(code != 0 and not out and odd in err and "Traceback" not in err,
          "a name no shell can clear gives a shell no lines, and is named")
    # A definition that is not there, and every way one can be cut: at the end of a line, each a valid one, and inside the last.
    with open(mock_world.DEFINITION, encoding="utf-8") as f:
        whole = f.read()
    rows = whole.splitlines(keepends=True)
    cuts = [("missing", None), ("empty", ""), ("cut inside its last line", whole.rstrip()[:-1]),
            ("cut in its middle", "".join(row for row in rows if not row.startswith("ACQ_NO_KEYRING"))),
            ("that goes on after its end", whole + "ACQ_ZZ=1\n")]
    cuts += [(f"cut after `{row.partition('=')[0].strip()}`", "".join(rows[:n])) for n, row in enumerate(rows[:-1], 1) if row[0] != "#"]
    # Whole and outside the grammar: those the tests' harness is given too (`crates/acquisition-client/tests/contract.rs`).
    cuts += [(f"that reads `{' '.join(text.split(chr(10)))}`", text + "\n") for text in (
        "ACQ_*\nEND 1", "ACQ_A=b\nEND 1", "END 0", "ACQ_*\nACQ_A=b\nACQ_B=c*\nEND 3", "ACQ_*\nACQ_A=b\nACQ_B\nEND 3",
        "ACQ_*\nACQ_A=b\n*\nEND 3", "ACQ_*\nACQ_A=b\n=c\nEND 3", "ACQ_*\nACQ_A=b c\nEND 2")]
    for n, (what, text) in enumerate(cuts):
        broken = os.path.join(work, f"broken{n}")
        os.mkdir(broken)
        alone = shutil.copy(tool[-1], broken)
        if text is not None:
            with open(os.path.join(broken, "mock-world.txt"), "w", encoding="utf-8") as f:
                f.write(text)
        started = os.path.join(broken, "started")
        told = [finish(start([*tool[:-1], alone, *more])) for more in (["run", world, "--", "touch", started], ["env", world], ["leftovers"])]
        check(all(code != 0 and not out and "mock-world.txt" in err and "Traceback" not in err for code, out, err in told) and not os.path.exists(started),
              f"a definition {what} runs nothing and gives a shell no lines")
    # The live drivers': what they refuse is every name the definition clears, but the ones a live run has.
    live = {**LEFT, "ACQ_CODESIGN_IDENTITY": "x", "ACQ_CLONES": "x", "ACQ_ZZ_EMPTY": "", "HOME": "x"}
    check(mock_world.leftovers(live) == sorted([*LEFT, "ACQ_ZZ_EMPTY"]),
          "a leftover is any name the definition clears, one set to nothing too, but what a live run has")


def the_tools(work):
    """Each tool that starts a program itself, given one that tells."""
    world = os.path.join(work, "bar")
    os.mkdir(world)
    bar = load(HERE, "window-bar")
    tells = program(os.path.join(work, "tells"), "print('http://127.0.0.1:1/', flush=True)\nprint(json.dumps(dict(os.environ)))\n")
    proc, _ = bar.start_program(tells, world, [])
    got = json.loads(proc.stdout.read())  # never `communicate`, which reads past what the first line's read took in
    bar.end_program(proc)
    check(not in_the_world(got, world), "a leftover reaches no window the bar starts")

    world = os.path.join(work, "seat")
    os.makedirs(os.path.join(world, "bin"))
    with open(os.path.join(world, "world.json"), "w", encoding="utf-8") as f:
        json.dump({"daemon": False}, f)
    program(os.path.join(world, "bin", "acq-mcp"),
            "for line in sys.stdin:\n    n = json.loads(line).get('id')\n"
            "    n and print(json.dumps({'jsonrpc': '2.0', 'id': n, 'result': {'env': dict(os.environ)}}), flush=True)\n")
    cli, mcp = load(SEAT, "seat"), load(SEAT, "seat-mcp")
    cli.place(world, os.path.join(world, "bin"))
    got = cli.env()
    check(not in_the_world(got, world) and got["ACQ_NO_SPAWN"] == "1" and cli.STORE == got["ACQ_STORE_DIR"],
          "a leftover reaches no command of a seat's CLI door")
    mcp.place(world, os.path.join(world, "bin"))
    os.mkdir(os.path.join(world, "work"))
    with open(os.path.join(world, "work", "host.json"), "w", encoding="utf-8") as f:
        json.dump({"mcpServers": {"a": {"command": mcp.EXE, "env": {"ACQ_PROVIDER": "ggg", "ACQ_SAID": "1"}}}}, f)
    proc, _, first, _ = mcp.server("host.json", timeout=20)
    mcp.finish(proc)
    got = json.loads(first)["result"]["env"]
    check(not in_the_world(got, world) and got["ACQ_NO_SPAWN"] == "1" and got["ACQ_SAID"] == "1",
          "a leftover reaches no server of a seat's MCP door, and a host's configuration moves no world")


# ---- the login -----------------------------------------------------------------

ACQ = """
import time
mode, url = os.environ["ZZ_MODE"], os.environ["ZZ_URL"]
with open(os.environ["ZZ_PID"] + ".new", "w") as f:
    f.write(f"{os.getpid()} {os.getppid()}")
os.rename(os.environ["ZZ_PID"] + ".new", os.environ["ZZ_PID"])
if mode == "ends":
    sys.exit("no daemon")
if mode == "closes":
    os.close(1)
    time.sleep(30)
print(json.dumps({"authorize_url": url}), flush=True)
if mode == "waits":
    time.sleep(30)
print(json.dumps({"username": "u"}))
"""
# A tool that logs in through the seat's door, to be killed while it waits.
CALLER = """
import importlib.util
spec = importlib.util.spec_from_file_location("seat", sys.argv[1])
door = importlib.util.module_from_spec(spec)
spec.loader.exec_module(door)
door.place(sys.argv[2], os.path.join(sys.argv[2], "bin"))
door.LOGIN_DEADLINE = 3.0
door.login("u")
"""


def until(ready, seconds=20):
    """Whether `ready` came to hold."""
    end = time.monotonic() + seconds
    while not ready() and time.monotonic() < end:
        time.sleep(0.02)
    return ready()


def alive(pid):
    """Whether a process still runs. One that has ended and that nothing has
    reaped, as in a container whose first process reaps nothing, does not:
    Linux says so in `/proc`. Elsewhere (macOS) the signal alone is asked,
    and the system's own first process reaps an orphan at once."""
    if os.path.exists("/proc/self/stat"):
        try:
            with open(f"/proc/{pid}/stat", encoding="utf-8", errors="replace") as f:
                return f.read().rpartition(")")[2].split()[0] not in ("Z", "X")
        except (FileNotFoundError, ProcessLookupError):
            return False
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    return True


class Mock(http.server.BaseHTTPRequestHandler):
    """The mock's page: `/<case>/authorize`, whose requests are the case's own."""

    def do_GET(self):
        case = self.server.cases[self.path.split("/")[1]]
        case.asked.append(self.path.removeprefix(f"/{case.name}"))
        if "slow=1" in self.path:  # a redirect whose body comes a byte at a time until the case lets it end
            try:
                self.send_response(302)
                self.send_header("Location", f"/{case.name}/next")
                self.end_headers()
                while not case.release.wait(0.05):
                    self.wfile.write(b"x")
            except OSError:
                pass
            return
        self.send_response(302 if "off=1" in self.path else 200)
        if "off=1" in self.path:
            self.send_header("Location", "https://elsewhere.invalid/")
        self.send_header("Content-Length", "0")
        self.end_headers()

    def log_message(self, *_):
        pass


class Case:
    """One login: its acq, what the mock was asked, and whether it left anything."""

    def __init__(self, mock, work, acq):
        self.name = f"case{len(mock.cases)}"
        mock.cases[self.name] = self
        self.asked, self.release, self.acq, self.p = [], threading.Event(), acq, None
        self.pid_file = os.path.join(work, self.name + ".pid")
        self.here = f"http://127.0.0.1:{mock.server_port}/{self.name}/authorize?state=s"

    def pids(self):
        """The acq's process and its login's, once acq has said."""
        if not os.path.exists(self.pid_file):
            return []
        with open(self.pid_file, encoding="utf-8") as f:
            return [int(pid) for pid in f.read().split()]

    def gone(self, seconds=0.0):
        """Whether the acq and its login have ended; one that has not is ended here."""
        until(lambda: not any(map(alive, self.pids())), seconds)
        left = [p for p in self.pids() if alive(p)]
        if left:
            kill(self.p)
        return bool(self.pids()) and not left

    def start(self, command, mode, url):
        self.p = start(command, ZZ_MODE=mode, ZZ_URL=url, ZZ_PID=self.pid_file)
        return self.p

    def command(self, *more):
        return [sys.executable, "-I", os.path.join(HERE, "mock_world.py"), "login", self.acq, *more]

    def login(self, mode, url, *more):
        """The command's exit, both streams, and how long it took."""
        began = time.monotonic()
        return *finish(self.start(self.command(*more), mode, url), self.release), time.monotonic() - began


def approved(c):
    code, out, err, _ = c.login("ok", c.here, "--user", "Alice#1234")
    check(code == 0 and not err and out.count("\n") == 2 and '"username"' in out and c.asked == ["/approve?state=s&user=Alice%231234"],
          "a login is approved at the mock for the user it names, with acq's output and exit")


def ends_first(c):
    code, _, err, _ = c.login("ends", c.here)
    check(code == 1 and "ended without printing" in err and "no daemon" in err and c.gone(),
          "a login whose acq ends first says so, with acq's own words and exit")


def never_finishes(c):
    code, _, err, took = c.login("waits", c.here, "--within", "2")
    check(code == 124 and "had not ended within 2 s" in err and took < 5 and c.gone(),
          f"a login that never finishes is ended at its deadline ({took:.1f} s)")


def closes_its_output(c):
    code, _, err, took = c.login("closes", c.here, "--within", "0.5")
    check(code == 124 and "no authorize_url within 0.5 s" in err and took < 3 and c.gone(),
          f"an acq that closes its output and lingers is ended at the deadline ({took:.1f} s)")


def off_this_machine(c):
    code, _, err, _ = c.login("waits", "https://www.pathofexile.com/oauth/authorize?redirect_uri=" + c.here)
    check(code == 124 and "not on this machine" in err and not c.asked and c.gone(), "an authorize URL off this machine is asked nothing")


def redirected_off(c):
    code, _, err, _ = c.login("waits", c.here + "&off=1")
    check(code == 124 and "redirected off this machine" in err and len(c.asked) == 1 and c.gone(), "a redirect off this machine is not followed")


def trickles(c):
    code, _, err, took = c.login("waits", c.here + "&slow=1", "--within", "2")
    c.release.set()
    time.sleep(0.5)  # a request still held would now follow the redirect
    check(code == 124 and "no whole answer from the mock within 2 s" in err and took < 5 and c.gone() and len(c.asked) == 1,
          f"a mock that answers a byte at a time ends at the deadline, and no request follows the login's end ({took:.1f} s)")


def no_url(c):
    code, _, err, _ = c.login("waits", "http://[127.0.0.1/authorize?state=s")
    check(code == 124 and "not on this machine" in err and c.gone(), "a login whose authorize URL is no URL is ended, and says so")


def no_deadline(c):
    code, _, err, _ = c.login("ok", c.here, "--within", "nan")
    check(code == 1 and "--within" in err and "Traceback" not in err and not c.pids(), "a deadline that is no time starts nothing")


def signalled(sig, what, mode, more, reached):
    def case(c):
        p = c.start(c.command(), mode, c.here + more)
        until(lambda: reached(c))
        p.send_signal(sig)
        code, _, err = finish(p, c.release)
        check(code == 128 + sig and f"before {sig.name}" in err and c.gone(),
              f"a login ended by {sig.name} while it waits for {what} leaves no acq behind")
    return case


def caller_ended(sig, caller, world):
    """A tool that waits for its login is ended alone; the login ends by its own deadline."""
    def case(c):
        p = c.start([caller, os.path.join(SEAT, "seat.py"), world], "waits", c.here + "&slow=1")
        until(lambda: c.asked)
        p.send_signal(sig)
        code, _, _ = finish(p, c.release)
        check(code not in (0, -signal.SIGKILL) and len(c.asked) == 1 and c.gone(10),
              f"a seat's door ended by {sig.name} during its login leaves nothing after the deadline")
    return case


def the_login(work):
    world = os.path.join(work, "login")
    os.makedirs(os.path.join(world, "bin"))
    with open(os.path.join(world, "world.json"), "w", encoding="utf-8") as f:
        json.dump({"daemon": True}, f)
    acq = program(os.path.join(world, "bin", "acq"), ACQ)
    caller = program(os.path.join(work, "caller"), CALLER)
    mock = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Mock)
    mock.cases = {}
    threading.Thread(target=mock.serve_forever, daemon=True).start()
    if os.path.exists("/proc/self/stat"):
        unreaped = subprocess.Popen(["true"])
        check(until(lambda: not alive(unreaped.pid)), "a process that has ended and is not reaped is an ended one")
        unreaped.wait()
    closes_its_output(Case(mock, work, acq))  # alone: half a second is short on a busy machine
    cases = [approved, ends_first, never_finishes, off_this_machine, redirected_off, trickles, no_url, no_deadline]
    for sig in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
        cases += [signalled(sig, "the URL", "closes", "", Case.pids),
                  signalled(sig, "the approval", "waits", "&slow=1", lambda c: c.asked),
                  signalled(sig, "acq's end", "waits", "", lambda c: c.asked)]
    cases += [caller_ended(sig, caller, world) for sig in (signal.SIGTERM, signal.SIGINT)]
    with concurrent.futures.ThreadPoolExecutor(len(cases)) as pool:
        for ran in [pool.submit(case, Case(mock, work, acq)) for case in cases]:
            ran.result()
    for case in mock.cases.values():
        case.release.set()
    mock.shutdown()


if __name__ == "__main__":
    for name in [k for k in os.environ if k.startswith("ACQ_")]:
        del os.environ[name]
    os.environ.update(LEFT, **KEPT)
    with tempfile.TemporaryDirectory(prefix="mock-world-") as scratch:
        the_environment(scratch)
        the_tools(scratch)
        the_login(scratch)
    sys.exit(f"mock_world_test: {len(fails)} failed" if fails else 0)
