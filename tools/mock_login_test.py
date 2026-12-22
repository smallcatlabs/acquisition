#!/usr/bin/env python3
"""mock_login_test.py: what the `login` command of `tools/mock_world.py`
promises, against an `acq` and a mock written here. No daemon and no
build; about three seconds, most of them deadlines waited out at the same
time.

    python3 -I tools/mock_login_test.py        # `.github/workflows/breakers.yml` runs it; by hand before a push that changes the login

One case a behaviour. One signal at one wait stands for the others: the
login has one handler for every signal and one loop for every wait.
"""
import concurrent.futures
import http.server
import os
import signal
import stat
import subprocess
import sys
import tempfile
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))

# The test's own bound on a command, above every deadline a case gives one
# and below the time a fake `acq` waits.
BOUND = 20
fails = []


def check(cond, what):
    print(f"mock_login_test: {'ok' if cond else 'FAIL'}: {what}")
    if not cond:
        fails.append(what)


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
        return -signal.SIGKILL, out, err + f"mock_login_test: still ran after {BOUND} s\n"
    return p.returncode, out, err


ACQ = """
import time
mode, url = os.environ["ZZ_MODE"], os.environ["ZZ_URL"]
with open(os.environ["ZZ_PID"], "w") as f:
    f.write(str(os.getpid()))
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

    def gone(self):
        """Whether acq, which said its number, has ended: the login has
        reaped it, so nothing has that number. One that has not is ended
        here."""
        with open(self.pid_file, encoding="utf-8") as f:
            pid = int(f.read())
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            return True
        kill(self.p)
        return False

    def start(self, mode, url, *more):
        self.p = start([sys.executable, "-I", os.path.join(HERE, "mock_world.py"), "login", self.acq, *more],
                       ZZ_MODE=mode, ZZ_URL=url, ZZ_PID=self.pid_file)
        return self.p

    def login(self, mode, url, *more):
        """The command's exit, both streams, and how long it took."""
        began = time.monotonic()
        return *finish(self.start(mode, url, *more), self.release), time.monotonic() - began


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
    check(code == 1 and "--within" in err and "Traceback" not in err and not os.path.exists(c.pid_file), "a deadline that is no time starts nothing")


def signalled(c):
    p = c.start("waits", c.here + "&slow=1")
    end = time.monotonic() + BOUND
    while not c.asked and time.monotonic() < end:
        time.sleep(0.02)
    p.send_signal(signal.SIGTERM)
    code, _, err = finish(p, c.release)
    check(code == 128 + signal.SIGTERM and "before SIGTERM" in err and c.gone(),
          "a login ended by a signal while it waits for the approval says so and leaves no acq behind")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="mock-login-test-") as work:
        acq = program(os.path.join(work, "acq"), ACQ)
        mock = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Mock)
        mock.cases = {}
        threading.Thread(target=mock.serve_forever, daemon=True).start()
        closes_its_output(Case(mock, work, acq))  # alone: half a second is short on a busy machine
        cases = [approved, ends_first, never_finishes, off_this_machine, redirected_off, trickles, no_url, no_deadline, signalled]
        with concurrent.futures.ThreadPoolExecutor(len(cases)) as pool:
            for ran in [pool.submit(case, Case(mock, work, acq)) for case in cases]:
                ran.result()
        for case in mock.cases.values():
            case.release.set()
        mock.shutdown()
    sys.exit(f"mock_login_test: {len(fails)} failed" if fails else 0)
