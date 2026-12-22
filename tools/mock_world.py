#!/usr/bin/env python3
"""mock_world.py: a mock world's environment, and the mock's scripted login.

    python3 -I tools/mock_world.py run WORLD -- COMMAND...
        COMMAND in the mock world whose directory is WORLD: its
        environment is the caller's without a variable the definition
        clears, whatever left it, and with the world's own. Its streams
        and its exit are the command's
    lines=$(python3 -I tools/mock_world.py env WORLD) || exit 1; eval "$lines"
        the same for a shell that needs the variables itself. Never
        `eval` of the command in place: a failed one is an empty answer,
        and the shell goes on in the world it was in
    python3 -I tools/mock_world.py login ACQ [--user NAME]
        `ACQ auth`, approved at the mock with no browser, in the
        environment as it stands; its output and its exit are this
        command's
    python3 -I tools/mock_world.py leftovers
        the variables set here that would redirect a live run, a name a
        line: the live drivers refuse one, and clear nothing for it

Each runs or prints nothing where the definition cannot be read whole.
The definition is `mock-world.txt`, beside this file, read here and by the
tests' harness; nothing else lists it (`tools/arch-check.sh`, check 19). A
Python tool imports this module and starts its programs with `env(world)`.
`tools/mock_world_test.py` holds what is promised here.
"""
import collections
import os
import queue
import re
import shlex
import signal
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
    if not cleared or not pairs or len(cleared) + len(pairs) != len(lines):
        raise ValueError(f"{DEFINITION}: a line is neither PREFIX* nor NAME=value, or it clears or sets nothing")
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
    """`env` as lines a POSIX shell evaluates in place. A name that is no
    identifier is refused: no shell can unset it, and in a line it would
    be read as a command."""
    gone = sorted(set(os.environ) - set(cleared()))
    for name in gone:
        if not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", name, re.ASCII):
            raise ValueError(f"the variable {name!r} is set, and no shell can unset a name like it; "
                             "`run` starts a command without it")
    lines = [f"unset {' '.join(gone)}"] if gone else []
    return lines + [f"export {k}={shlex.quote(v)}" for k, v in values(world).items()]


# ---- the scripted login --------------------------------------------------------

Login = collections.namedtuple("Login", "code out err why")


def loopback(url):
    """Whether a URL's own destination is this machine, whatever its query names."""
    try:
        parts = urllib.parse.urlsplit(url)
    except ValueError:
        return False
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


def approve(url, within):
    """Ask `url` and read the answer whole, all of it `within` seconds:
    why that failed, or nothing. In a thread, since a socket's own timeout
    starts again at each byte."""
    said = queue.Queue()

    def ask():
        try:
            opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), LoopbackOnly)
            opener.open(url, timeout=max(0.1, within)).read()
            said.put("")
        except Exception as e:  # any fault here is the login's to report
            said.put(str(e) or repr(e))

    threading.Thread(target=ask, daemon=True).start()
    try:
        return said.get(timeout=max(0.0, within))
    except queue.Empty:
        return "the mock's answer was not whole by the deadline"


def login(acq, env, user=None, deadline=60.0):
    """Log a mock account in through the program `acq`: the mock approves
    any username, and a request goes to this machine alone. One deadline
    covers the wait for the URL, the approval whole and the login's
    finish; a thread reads the output, so half a line or none ends the
    same way. `acq` has ended on every way out, an exception's too.
    Returns the exit code, both streams, and `why` it failed:
    empty where `acq` ended by itself after an approval."""
    with tempfile.TemporaryFile() as errs:
        p = subprocess.Popen([acq, "auth", "--no-browser", "--json"], env=env, stdin=subprocess.DEVNULL,
                             stdout=subprocess.PIPE, stderr=errs, encoding="utf-8", errors="replace")
        try:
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
                why = approve(url, end - time.monotonic())
                if not why:
                    try:
                        p.wait(timeout=max(0.0, end - time.monotonic()))
                    except subprocess.TimeoutExpired:
                        why = "acq auth still ran at the deadline"
                why = why and f"the login did not finish ({why}); killed"
            if ended:
                try:
                    p.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    pass
        finally:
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


def stopped(signum, _frame):
    raise SystemExit(128 + signum)


def main(args):
    # a shell reads these lines, on Windows too, where Python would end them with a carriage return
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    try:
        if args[:1] == ["env"] and len(args) == 2 and args[1]:
            print("\n".join(shell(args[1])))
        elif args[:1] == ["run"] and len(args) > 3 and args[1] and args[2] == "--":
            world = env(args[1])
            if hasattr(signal, "SIGPIPE"):
                signal.signal(signal.SIGPIPE, signal.SIG_DFL)  # Python's own setting, which the command would inherit
            os.execvpe(args[3], args[3:], world)
        elif args == ["leftovers"]:
            for name in leftovers():
                print(name)
        elif args[:1] == ["login"] and (len(args) == 2 or len(args) == 4 and args[2] == "--user"):
            for name in ("SIGINT", "SIGTERM", "SIGHUP"):  # each ends the `acq` it started, then this
                if hasattr(signal, name):
                    signal.signal(getattr(signal, name), stopped)
            done = login(args[1], dict(os.environ), args[3] if len(args) == 4 else None)
            sys.stdout.write(done.out)
            sys.stderr.write(done.err + (f"mock_world: {done.why}\n" if done.why else ""))
            return done.code or (1 if done.why else 0)
        else:
            sys.exit(__doc__)
    except (OSError, ValueError) as e:
        sys.exit(f"mock_world: {e}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
