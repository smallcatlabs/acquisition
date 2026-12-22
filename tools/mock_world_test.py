#!/usr/bin/env python3
"""mock_world_test.py: what `tools/mock_world.py` promises, and the tools
that start programs through it, each against a program written here that
says what environment it was given. No daemon and no build; under a second.

    python3 -I tools/mock_world_test.py        # `tools/arch-check.sh` runs it (check 19)
"""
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
    told = subprocess.run(["bash", "-c", 'set -e; lines=$("$1" -I "$2" env "$3"); eval "$lines"; "$1" -I -c '
                           '"import json, os; print(json.dumps(dict(os.environ)))"', "bash", sys.executable,
                           os.path.join(HERE, "mock_world.py"), world], capture_output=True, text=True)
    check(told.returncode == 0 and not in_the_world(json.loads(told.stdout), world),
          "a leftover reaches no program of a shell that evaluated its lines, a space in the world's path or not")
    # `run`: the command in the world, its own exit, and a name no shell can clear dropped like any other.
    odd = "ACQ_X; echo unexpected"
    tells = program(os.path.join(work, "tells"), "print(json.dumps([sys.argv[1:], dict(os.environ)]))\nsys.exit(7)\n")
    tool = [sys.executable, "-I", os.path.join(HERE, "mock_world.py")]
    told = subprocess.run([*tool, "run", world, "--", tells, "--", "a b"], env={**os.environ, odd: "1"}, capture_output=True, text=True)
    args, got = json.loads(told.stdout or "[[], {}]")
    check(told.returncode == 7 and args == ["--", "a b"] and not in_the_world(got, world) and odd not in got,
          "a command run in a world has its environment alone, its own arguments and its own exit")
    told = subprocess.run([*tool, "env", world], env={**os.environ, odd: "1"}, capture_output=True, text=True)
    check(told.returncode != 0 and not told.stdout and odd in told.stderr and "Traceback" not in told.stderr,
          "a name no shell can clear gives a shell no lines, and is named")
    # A definition that is not there, and one cut short after what it clears.
    for what, text in [("missing", None), ("cut short", "ACQ_*\nMIMALLOC_*\n")]:
        broken = os.path.join(work, what)
        os.mkdir(broken)
        alone = shutil.copy(tool[-1], broken)
        if text:
            with open(os.path.join(broken, "mock-world.txt"), "w", encoding="utf-8") as f:
                f.write(text)
        started = os.path.join(broken, "started")
        ran = subprocess.run([*tool[:-1], alone, "run", world, "--", "touch", started], capture_output=True, text=True)
        lines = subprocess.run([*tool[:-1], alone, "env", world], capture_output=True, text=True)
        check(all(x.returncode != 0 and not x.stdout and "mock-world.txt" in x.stderr and "Traceback" not in x.stderr
                  for x in (ran, lines)) and not os.path.exists(started),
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
import urllib.request
mode, url = os.environ["ZZ_MODE"], os.environ["ZZ_URL"]
open(os.environ["ZZ_PID"], "w").write(str(os.getpid()))
if mode == "ends":
    sys.exit("no daemon")
print(json.dumps({"authorize_url": url}), flush=True)
if mode == "waits":
    sys.stdin.close()
    import time
    time.sleep(30)
print(json.dumps({"username": "u"}))
"""


def the_login(work):
    asked = []

    class Mock(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            asked.append(self.path)
            if "slow=1" in self.path:
                self.send_response(200)
                self.send_header("Content-Length", "80")
                self.end_headers()
                try:
                    for _ in range(80):  # eight seconds, never a tenth of one without a byte
                        self.wfile.write(b"x")
                        time.sleep(0.1)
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

    mock = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Mock)
    threading.Thread(target=mock.serve_forever, daemon=True).start()
    acq = program(os.path.join(work, "acq"), ACQ)
    here = f"http://127.0.0.1:{mock.server_port}/authorize?state=s"

    pid_file = os.environ["ZZ_PID"] = os.path.join(work, "acq.pid")

    def gone():
        """Whether the last login's acq has ended; one that has not is ended here."""
        try:
            os.kill(int(open(pid_file).read()), signal.SIGKILL)
        except ProcessLookupError:
            return True
        return False

    def login(mode, url=here, **more):
        asked.clear()
        return mock_world.login(acq, dict(os.environ, ZZ_MODE=mode, ZZ_URL=url), **more)

    done = login("ok", user="Alice#1234")
    check(done.code == 0 and not done.why and '"username"' in done.out and asked == ["/approve?state=s&user=Alice%231234"],
          "a login is approved at the mock for the user it names, and says what acq said")
    done = login("ends")
    check(done.code == 1 and "ended without printing" in done.why and "no daemon" in done.err,
          "a login whose acq ends first says so, with acq's own words")
    done = login("waits", deadline=0.5)
    check("did not finish" in done.why and done.code != 0, "a login that never finishes is ended at its deadline")
    done = login("waits", "https://www.pathofexile.com/oauth/authorize?redirect_uri=http%3A%2F%2F127.0.0.1%3A1%2F")
    check("not on this machine" in done.why and not asked, "an authorize URL off this machine is asked nothing")
    done = login("waits", here + "&off=1")
    check("redirected off this machine" in done.why and len(asked) == 1, "a redirect off this machine is not followed")
    began = time.monotonic()
    done = login("waits", here + "&slow=1", deadline=0.5)
    took = time.monotonic() - began
    check("did not finish" in done.why and took < 3 and gone(),
          f"a mock that answers a byte at a time does not carry a login past its deadline ({took:.1f} s)")
    try:
        why = login("waits", "http://[127.0.0.1/authorize?state=s").why
    except ValueError as e:
        why = f"raised {e!r}"
    check("not on this machine" in why and gone(), "a login whose authorize URL is no URL is ended, and says so")
    for sig in (signal.SIGINT, signal.SIGTERM):
        if os.path.exists(pid_file):
            os.remove(pid_file)
        p = subprocess.Popen([sys.executable, "-I", os.path.join(HERE, "mock_world.py"), "login", acq],
                             env=dict(os.environ, ZZ_MODE="waits", ZZ_URL=here), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        until = time.monotonic() + 10
        while not (os.path.exists(pid_file) and open(pid_file).read()) and time.monotonic() < until:
            time.sleep(0.02)
        p.send_signal(sig)
        code = p.wait(10)
        check(code == 128 + sig and gone(), f"a login ended by {sig.name} leaves no acq behind")
    told = subprocess.run([sys.executable, "-I", os.path.join(HERE, "mock_world.py"), "login", acq, "--user", "u"],
                          env=dict(os.environ, ZZ_MODE="ok", ZZ_URL=here), capture_output=True, text=True)
    failed = subprocess.run([sys.executable, "-I", os.path.join(HERE, "mock_world.py"), "login", acq],
                            env=dict(os.environ, ZZ_MODE="ends", ZZ_URL=here), capture_output=True, text=True)
    check(told.returncode == 0 and told.stdout.count("\n") == 2 and failed.returncode == 1 and "ended without" in failed.stderr,
          "a shell's login has acq's output and exit")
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
