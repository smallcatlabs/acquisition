#!/usr/bin/env python3
"""mock_world.py: a mock world's environment, and the mock's scripted login.

    eval "$(python3 -I tools/mock_world.py env WORLD)"
        this shell in the mock world whose directory is WORLD: every
        variable the definition clears is unset, whatever left it, and
        the world's own are exported
    python3 -I tools/mock_world.py login ACQ [--user NAME]
        `ACQ auth`, approved at the mock with no browser, in the
        environment as it stands; its output and its exit are this
        command's
    python3 -I tools/mock_world.py leftovers
        the variables set here that would redirect a live run, a name a
        line: the live drivers refuse one, and clear nothing for it

The definition is `mock-world.txt`, beside this file, read here and by the
tests' harness; nothing else lists it (`tools/arch-check.sh`, check 19). A
Python tool imports this module and starts its programs with `env(world)`.
`tools/mock_world_test.py` holds what is promised here.
"""
import collections
import http.client
import os
import queue
import re
import shlex
import subprocess
import sys
import tempfile
import threading
import time
import urllib.parse
import urllib.request

DEFINITION = os.path.join(os.path.dirname(os.path.abspath(__file__)), "mock-world.txt")
# Under a cleared prefix and no redirection of a run: the daemon's signing
# identity, and what the gate and the tests read.
LIVE_KEEPS = ("ACQ_CODESIGN_IDENTITY", "ACQ_CLONES", "ACQ_TEST_BROWSER")


def definition():
    """The prefixes cleared, and the (name, value) pairs set, as written."""
    with open(DEFINITION, encoding="utf-8") as f:
        lines = [line.strip() for line in f]
    lines = [line for line in lines if line and not line.startswith("#")]
    cleared = tuple(line[:-1] for line in lines if line.endswith("*") and "=" not in line)
    pairs = [tuple(line.split("=", 1)) for line in lines if "=" in line]
    if not cleared or len(cleared) + len(pairs) != len(lines):
        raise ValueError(f"{DEFINITION}: a line is neither PREFIX* nor NAME=value, or no prefix is cleared")
    return cleared, pairs


def values(world):
    """The variables that name the mock world at the directory `world`."""
    world, at = os.path.abspath(world), "{world}/"
    return {name: os.path.join(world, value[len(at):]) if value.startswith(at) else value
            for name, value in definition()[1]}


def cleared(environ=None):
    """`environ` (the caller's own) without a variable the definition clears."""
    prefixes = definition()[0]
    return {k: v for k, v in (os.environ if environ is None else environ).items() if not k.startswith(prefixes)}


def env(world, **more):
    """The whole environment of a program of the mock world at `world`:
    the caller's, cleared, then the world's, then `more`."""
    return {**cleared(), **values(world), **more}


def leftovers(environ=None):
    """The variables a live run must not inherit: all the definition would
    clear but the ones a live run is meant to have."""
    environ = os.environ if environ is None else environ
    return sorted(set(environ) - set(cleared(environ)) - set(LIVE_KEEPS))


def shell(world):
    """`env` as lines a POSIX shell evaluates in place."""
    gone = sorted(set(os.environ) - set(cleared()))
    lines = [f"unset {' '.join(gone)}"] if gone else []
    return lines + [f"export {k}={shlex.quote(v)}" for k, v in values(world).items()]


# ---- the scripted login --------------------------------------------------------

Login = collections.namedtuple("Login", "code out err why")


def loopback(url):
    """Whether a URL's own destination is this machine, whatever its query names."""
    parts = urllib.parse.urlsplit(url)
    return parts.scheme == "http" and parts.hostname in ("127.0.0.1", "localhost", "::1")


class LoopbackOnly(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        if not loopback(newurl):
            raise OSError("redirected off this machine; nothing was sent there")
        return super().redirect_request(req, fp, code, msg, headers, newurl)


def approve_url(printed, user=None):
    """The mock's approve URL from a line `acq auth --no-browser --json`
    printed, or None unless the line names one on this machine."""
    found = re.search(r'"authorize_url"\s*:\s*"([^"]+)"', printed)
    if not found or not loopback(found.group(1)):
        return None
    return found.group(1).replace("/authorize?", "/approve?") + (f"&user={urllib.parse.quote(user)}" if user else "")


def login(acq, env, user=None, deadline=60.0):
    """Log a mock account in through the program `acq`: the mock approves
    any username, and a request goes to this machine alone. One deadline
    covers the wait for the URL and, after the approval, the login's
    finish; a thread reads the output, so half a line or none ends the
    same way. Returns the exit code, both streams, and `why` it failed:
    empty where `acq` ended by itself after an approval."""
    with tempfile.TemporaryFile() as errs:
        p = subprocess.Popen([acq, "auth", "--no-browser", "--json"], env=env, stdin=subprocess.DEVNULL,
                             stdout=subprocess.PIPE, stderr=errs, encoding="utf-8", errors="replace")
        lines = queue.Queue()

        def pump():
            for line in p.stdout:
                lines.put(line)
            lines.put(None)

        threading.Thread(target=pump, daemon=True).start()
        end = time.monotonic() + deadline
        url, out, why, ended = None, "", "", False
        while url is None and not why:
            try:
                line = lines.get(timeout=max(0.0, end - time.monotonic()))
            except queue.Empty:
                why = f"no authorize_url within {deadline:g} s; killed"
                break
            if line is None:
                ended, why = True, "acq auth ended without printing an authorize_url"
                break
            out += line
            if "authorize_url" in line:
                url = approve_url(line, user)
                why = "" if url else "the authorize_url is not on this machine, so it is no mock's; killed"
        if url:
            try:
                opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), LoopbackOnly)
                opener.open(url, timeout=max(0.1, min(30.0, end - time.monotonic()))).read()
                p.wait(timeout=max(0.0, end - time.monotonic()))
            except (OSError, http.client.HTTPException, subprocess.TimeoutExpired) as e:
                why = f"the login did not finish ({e}); killed"
        if ended:
            try:
                p.wait(timeout=5)
            except subprocess.TimeoutExpired:
                pass
        if p.poll() is None:
            p.kill()
            p.wait()
        while not ended:  # the rest of stdout, which the pump ends with None once the process has exited
            try:
                line = lines.get(timeout=5)
            except queue.Empty:
                break
            if line is None:
                break
            out += line
        errs.seek(0)
        return Login(p.returncode, out, errs.read().decode("utf-8", "replace"), why)


def main(args):
    # a shell reads these lines, on Windows too, where Python would end them with a carriage return
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    if args[:1] == ["env"] and len(args) == 2 and args[1]:
        print("\n".join(shell(args[1])))
    elif args == ["leftovers"]:
        for name in leftovers():
            print(name)
    elif args[:1] == ["login"] and (len(args) == 2 or len(args) == 4 and args[2] == "--user"):
        done = login(args[1], dict(os.environ), args[3] if len(args) == 4 else None)
        sys.stdout.write(done.out)
        sys.stderr.write(done.err + (f"mock_world: {done.why}\n" if done.why else ""))
        return done.code or (1 if done.why else 0)
    else:
        sys.exit(__doc__)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
