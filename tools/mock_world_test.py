#!/usr/bin/env python3
"""mock_world_test.py: what `tools/mock_world.py` promises of a mock
world's environment, and the tools that start programs through it, each
against a program written here that says what environment it was given. No
daemon and no build. The login's own test is `tools/mock_login_test.py`.

    python3 -I tools/mock_world_test.py        # `tools/arch-check.sh` runs it (check 19)
"""
import importlib.util
import json
import os
import shutil
import stat
import subprocess
import sys
import tempfile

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


def ran(command, **more):
    """A command's exit and both streams."""
    p = subprocess.run(command, env={**os.environ, **more}, capture_output=True, text=True, timeout=20)
    return p.returncode, p.stdout, p.stderr


def in_the_world(got, scratch):
    """What is wrong with a program's environment, or nothing: a leftover
    in it, a value of the world's that is not the world's, or the rest of
    the caller's environment gone."""
    left = [k for k in LEFT if k in got]
    wrong = [k for k, v in mock_world.values(scratch).items() if got.get(k) != v]
    return left + wrong + [k for k in KEPT if k not in got]


def the_environment(work):
    scratch = os.path.join(work, "a world")
    check(not in_the_world(mock_world.env(scratch), scratch) and mock_world.env(scratch, ACQ_NO_SPAWN="1")["ACQ_NO_SPAWN"] == "1",
          "a leftover reaches no program given a mock world's environment, and the world's own do")
    code, out, _ = ran(["bash", "-c", 'set -e; lines=$("$1" -I "$2" env "$3"); eval "$lines"; "$1" -I -c '
                       '"import json, os; print(json.dumps(dict(os.environ)))"', "bash", sys.executable,
                       os.path.join(HERE, "mock_world.py"), scratch])
    check(code == 0 and not in_the_world(json.loads(out), scratch),
          "a leftover reaches no program of a shell that evaluated its lines, a space in the world's path or not")
    # `run`: the command in the world, its own exit, and a name no shell can clear dropped like any other.
    odd = "ACQ_X; echo unexpected"
    tells = program(os.path.join(work, "tells"), "print(json.dumps([sys.argv[1:], dict(os.environ)]))\nsys.exit(7)\n")
    tool = [sys.executable, "-I", os.path.join(HERE, "mock_world.py")]
    code, out, _ = ran([*tool, "run", scratch, "--", tells, "--", "a b"], **{odd: "1"})
    args, got = json.loads(out or "[[], {}]")
    check(code == 7 and args == ["--", "a b"] and not in_the_world(got, scratch) and odd not in got,
          "a command run in a world has its environment alone, its own arguments and its own exit")
    code, out, err = ran([*tool, "env", scratch], **{odd: "1"})
    check(code != 0 and not out and odd in err and "Traceback" not in err,
          "a name no shell can clear gives a shell no lines, and is named")
    # What a mock world is, written out, so a wrong edit of the definition is named.
    ours = {"ACQ_PROVIDER": "mock", "ACQ_NO_KEYRING": "1",
            "ACQ_STORE_DIR": os.path.join(scratch, "store"), "ACQ_LOG_DIR": os.path.join(scratch, "logs")}
    given = mock_world.values(scratch)
    wrong = sorted(k for k in {*ours, *given} if ours.get(k) != given.get(k))
    check(not wrong, f"a mock world is the mock provider, no keyring, and its own store and logs{': not so of ' + ', '.join(wrong) if wrong else ''}")
    with open(mock_world.DEFINITION, encoding="utf-8") as f:
        whole = f.read()
    told = []
    for n, text in enumerate((whole.rstrip()[:-1], '{"clear": ["ACQ_"], "set": {}}')):
        broken = os.path.join(work, f"broken{n}")
        os.mkdir(broken)
        alone = shutil.copy(tool[-1], broken)
        with open(os.path.join(broken, "mock-world.json"), "w", encoding="utf-8") as f:
            f.write(text)
        told += [ran([*tool[:-1], alone, *more]) for more in (["run", scratch, "--", "touch", os.path.join(work, "started")], ["env", scratch], ["leftovers"])]
    check(all(code != 0 and not out and "mock-world.json" in err and "Traceback" not in err for code, out, err in told)
          and not os.path.exists(os.path.join(work, "started")),
          "a definition that does not parse, or lacks a key, runs nothing and gives a shell no lines")
    # The live drivers': what they refuse is every name the definition clears, but the ones a live run has.
    live = {**LEFT, "ACQ_CODESIGN_IDENTITY": "x", "ACQ_CLONES": "x", "ACQ_ZZ_EMPTY": "", "HOME": "x"}
    check(mock_world.leftovers(live) == sorted([*LEFT, "ACQ_ZZ_EMPTY"]),
          "a leftover is any name the definition clears, one set to nothing too, but what a live run has")


def the_tools(work):
    """Each tool that starts a program itself, given one that tells."""
    scratch = os.path.join(work, "bar")
    os.mkdir(scratch)
    bar = load(HERE, "window-bar")
    tells = program(os.path.join(work, "tells"), "print('http://127.0.0.1:1/', flush=True)\nprint(json.dumps(dict(os.environ)))\n")
    proc, _ = bar.start_program(tells, scratch, [])
    got = json.loads(proc.stdout.read())  # never `communicate`, which reads past what the first line's read took in
    bar.end_program(proc)
    check(not in_the_world(got, scratch), "a leftover reaches no window the bar starts")

    scratch = os.path.join(work, "seat")
    os.makedirs(os.path.join(scratch, "bin"))
    with open(os.path.join(scratch, "world.json"), "w", encoding="utf-8") as f:
        json.dump({"daemon": False}, f)
    program(os.path.join(scratch, "bin", "acq-mcp"),
            "for line in sys.stdin:\n    n = json.loads(line).get('id')\n"
            "    n and print(json.dumps({'jsonrpc': '2.0', 'id': n, 'result': {'env': dict(os.environ)}}), flush=True)\n")
    cli, mcp = load(SEAT, "seat"), load(SEAT, "seat-mcp")
    cli.place(scratch, os.path.join(scratch, "bin"))
    got = cli.env()
    check(not in_the_world(got, scratch) and got["ACQ_NO_SPAWN"] == "1" and cli.STORE == got["ACQ_STORE_DIR"],
          "a leftover reaches no command of a seat's CLI door")
    mcp.place(scratch, os.path.join(scratch, "bin"))
    os.mkdir(os.path.join(scratch, "work"))
    with open(os.path.join(scratch, "work", "host.json"), "w", encoding="utf-8") as f:
        json.dump({"mcpServers": {"a": {"command": mcp.EXE, "env": {"ACQ_PROVIDER": "ggg", "ACQ_SAID": "1"}}}}, f)
    proc, _, first, _ = mcp.server("host.json", timeout=20)
    mcp.finish(proc)
    got = json.loads(first)["result"]["env"]
    check(not in_the_world(got, scratch) and got["ACQ_NO_SPAWN"] == "1" and got["ACQ_SAID"] == "1",
          "a leftover reaches no server of a seat's MCP door, and a host's configuration moves no world")


if __name__ == "__main__":
    for name in [k for k in os.environ if k.startswith("ACQ_")]:
        del os.environ[name]
    os.environ.update(LEFT, **KEPT)
    with tempfile.TemporaryDirectory(prefix="mock-world-") as scratch:
        the_environment(scratch)
        the_tools(scratch)
    sys.exit(f"mock_world_test: {len(fails)} failed" if fails else 0)
