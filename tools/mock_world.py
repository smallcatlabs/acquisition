#!/usr/bin/env python3
"""mock_world.py: a mock world's environment, and the mock's scripted login.

    python3 -I tools/mock_world.py run SCRATCH -- COMMAND...
        COMMAND in the mock world made under the directory SCRATCH (its
        store is SCRATCH/store, its logs SCRATCH/logs): its environment
        is the caller's without a variable the definition clears,
        whatever left it, and with the world's own. Its streams and its
        exit are the command's. The mock-session skill writes `in_world`
        for it, a shell function of the session's own
    lines=$(python3 -I tools/mock_world.py env SCRATCH) || exit 1; eval "$lines"
        the same for a shell that needs the variables itself. Never
        `eval` of the command in place: a failed one is an empty answer,
        and the shell goes on in the world it was in
    python3 -I tools/mock_world.py login ACQ [--user NAME] [--within SECONDS]
        `ACQ auth`, approved at the mock with no browser, in the
        environment as it stands, all of it in SECONDS (60). Its output
        and its exit are this command's; 124 is a login this command
        ended, and stderr's last line says why
    python3 -I tools/mock_world.py approve URL
        the login's own child: ask URL and whatever it redirects to, on
        this machine alone
    python3 -I tools/mock_world.py leftovers
        the variables set here that would redirect a live run, a name a
        line: the live drivers refuse one, and clear nothing for it

`run`, `env` and `leftovers` run or print nothing where the definition
cannot be read. `login` and `approve` do not read it: they act in the
environment they are given.
The definition is `mock-world.json`, beside this file, read here and by the
tests' harness; nothing else lists it (`tools/arch-check.sh`, check 19).
`clear` is the prefixes: every variable the caller's environment holds
under one is cleared, whatever it is. Then `set` is assigned as written,
and `under_scratch` names the paths under the scratch directory. What one
use needs beyond these (no daemon, an idle time) is that use's, set over
them. A Python tool imports this module, starts its programs with
`env(scratch)` and logs in through `ask_login`, which runs the command
above. `tools/mock_world_test.py` holds what is promised here of the world,
and `tools/mock_login_test.py` of the login.
"""
import json
import os
import re
import shlex
import signal
import subprocess
import sys
import tempfile
import time
import urllib.parse
import urllib.request

DEFINITION = os.path.join(os.path.dirname(os.path.abspath(__file__)), "mock-world.json")
# Under a cleared prefix and no redirection of a run: the daemon's signing
# identity, and what the gate and the tests read.
LIVE_KEEPS = ("ACQ_CODESIGN_IDENTITY", "ACQ_CLONES", "ACQ_TEST_BROWSER")


def definition():
    """The prefixes cleared, the values set, and the paths under the scratch
    directory. Refused where the file is not JSON or lacks a key."""
    try:
        with open(DEFINITION, encoding="utf-8") as f:
            read = json.load(f)
        return tuple(read["clear"]), read["set"], read["under_scratch"]
    except (ValueError, KeyError) as e:
        raise ValueError(f"{DEFINITION}: {e!r}; restore it") from e


def values(scratch):
    """The variables that name the mock world under the directory `scratch`."""
    _, plain, under = definition()
    scratch = os.path.abspath(scratch)
    return {**plain, **{name: os.path.join(scratch, path) for name, path in under.items()}}


def cleared(environ=None):
    """`environ` (the caller's own) without a variable the definition clears."""
    prefixes = definition()[0]
    return {k: v for k, v in (os.environ if environ is None else environ).items() if not k.startswith(prefixes)}


def env(scratch, **more):
    """The whole environment of a program of the mock world under `scratch`:
    the caller's, cleared, then the world's, then `more`."""
    return {**cleared(), **values(scratch), **more}


def leftovers(environ=None):
    """The variables a live run must not inherit: all the definition would
    clear but the ones a live run is meant to have."""
    environ = os.environ if environ is None else environ
    return sorted(set(environ) - set(cleared(environ)) - set(LIVE_KEEPS))


def shell(scratch):
    """`env` as lines a POSIX shell evaluates in place. A name that is no
    identifier is refused: no shell can unset it, and in a line it would
    be read as a command."""
    gone = sorted(set(os.environ) - set(cleared()))
    for name in gone:
        if not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", name, re.ASCII):
            raise ValueError(f"the variable {name!r} is set, and no shell can unset a name like it; "
                             "`run` starts a command without it")
    lines = [f"unset {' '.join(gone)}"] if gone else []
    return lines + [f"export {k}={shlex.quote(v)}" for k, v in values(scratch).items()]


# ---- the scripted login --------------------------------------------------------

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


def approve(url):
    """Ask `url` and read the answer whole. Unbounded: the login that
    started this command kills it."""
    if not loopback(url):
        raise ValueError(f"{url} is not on this machine; nothing was sent")
    try:
        urllib.request.build_opener(urllib.request.ProxyHandler({}), LoopbackOnly).open(url).read()
    except Exception as e:  # any fault here is the login's to report, in a line
        raise OSError(str(e) or repr(e)) from e


def _login(acq, user, within):
    """The `login` command: this process's exit code. It is run and never
    called: it takes over the process's signals, which only record
    themselves, so every way out passes one place.

    One clock and one loop. `acq` and then the approval are child
    processes writing to files, so nothing here can block on either; the
    loop reads the files until the login is done, a signal has come or
    `within` seconds are over. Both children have ended before this
    returns, so no request follows it. What `acq` starts, the world's
    daemon, is the world's.

    A caller that is killed outright leaves this running to its own
    deadline, and nothing outlives that. Killed outright itself, it leaves
    `acq` to the daemon's own bound on a login, and the approval to the
    mock's answer."""
    if not 0 < within < float("inf"):
        raise ValueError("--within takes a number of seconds above 0")
    end, signals, children = time.monotonic() + within, [], []
    for name in ("SIGINT", "SIGTERM", "SIGHUP"):
        if hasattr(signal, name):
            signal.signal(getattr(signal, name), lambda signum, _frame: signals.append(signum))

    with tempfile.TemporaryDirectory(prefix="mock-login-", ignore_cleanup_errors=True) as streams:  # on Windows a daemon `acq` started may hold one open
        def start(name, *command):
            with open(os.path.join(streams, name + ".out"), "wb") as out, open(os.path.join(streams, name + ".err"), "wb") as err:
                children.append(subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=out, stderr=err))
            return children[-1]

        def said(name):
            with open(os.path.join(streams, name), encoding="utf-8", errors="replace") as f:
                return f.read()

        def cut_short(ready):
            """Wait for `ready`: nothing, or what came first."""
            while not signals:
                if ready():
                    return ""
                left = end - time.monotonic()
                if left <= 0:
                    return f"within {within:g} s"
                time.sleep(min(0.02, left))
            return f"before {signal.Signals(signals[0]).name}"

        def url_line():
            """The whole line that names the URL, once there is one."""
            whole = said("acq.out").rpartition("\n")[0]
            return next((line for line in whole.split("\n") if "authorize_url" in line), "")

        def work():
            """Log in: nothing, or why that failed."""
            run = start("acq", acq, "auth", "--no-browser", "--json")
            cut = cut_short(lambda: url_line() or run.poll() is not None)
            if cut:
                return f"no authorize_url {cut}"
            if not url_line():  # read again: `acq` may have printed it and ended since
                return "acq auth ended without printing an authorize_url"
            url = approve_url(url_line(), user)
            if not url:
                return "the authorize_url is not on this machine, so it is no mock's"
            asks = start("approve", sys.executable, "-I", os.path.abspath(__file__), "approve", url)
            cut = cut_short(lambda: asks.poll() is not None)
            if cut:
                return f"the login did not finish: no whole answer from the mock {cut}"
            if asks.returncode:
                return f"the login did not finish: {said('approve.err').strip().removeprefix('mock_world: ')}"
            cut = cut_short(lambda: run.poll() is not None)
            return cut and f"the login did not finish: acq auth had not ended {cut}"

        killed = False
        try:
            why = work()
        finally:
            for child in children:
                if child.poll() is None:
                    killed = killed or child is children[0]
                    child.kill()
                    child.wait()
        sys.stdout.write(said("acq.out"))
        sys.stderr.write(said("acq.err") + (f"mock_world: {why}{'; acq auth was killed' if killed else ''}\n" if why else ""))
    if signals:
        return 128 + signals[0]
    return 124 if killed else children[0].returncode or (1 if why else 0)


def ask_login(acq, environ, user=None, within=60.0):
    """Run the `login` command for a Python tool: its exit code and both
    streams. Not `subprocess.run`, which kills its child outright when a
    signal's exception interrupts it, and the command could then end
    nothing; left alone, it ends by its own deadline."""
    command = [sys.executable, "-I", os.path.abspath(__file__), "login", acq, "--within", str(within)]
    child = subprocess.Popen(command + (["--user", user] if user else []), env=environ, stdin=subprocess.DEVNULL,
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE, encoding="utf-8", errors="replace")
    out, err = child.communicate()
    return child.returncode, out, err


def main(args):
    # a shell reads these lines, on Windows too, where Python would end them with a carriage return
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    try:
        if args[:1] == ["env"] and len(args) == 2 and args[1]:
            print("\n".join(shell(args[1])))
        elif args[:1] == ["run"] and len(args) > 3 and args[1] and args[2] == "--":
            environ = env(args[1])
            if hasattr(signal, "SIGPIPE"):
                signal.signal(signal.SIGPIPE, signal.SIG_DFL)  # Python's own setting, which the command would inherit
            if os.name == "nt":  # exec there returns to the shell with the command still running
                return subprocess.call(args[3:], env=environ)
            os.execvpe(args[3], args[3:], environ)
        elif args == ["leftovers"]:
            for name in leftovers():
                print(name)
        elif args[:1] == ["approve"] and len(args) == 2:
            approve(args[1])
        elif args[:1] == ["login"] and len(args) % 2 == 0 and set(args[2::2]) <= {"--user", "--within"}:
            more = dict(zip(args[2::2], args[3::2]))
            return _login(args[1], more.get("--user"), float(more.get("--within", 60)))
        else:
            sys.exit(__doc__)
    except (OSError, ValueError) as e:
        sys.exit(f"mock_world: {e}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
