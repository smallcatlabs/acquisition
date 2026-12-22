#!/usr/bin/env python3
"""mock_world_test.py: what `tools/mock_world.py` promises, and the tools
that start programs through it, each against a program written here that
says what environment it was given. No daemon and no build; under a second.

    python3 -I tools/mock_world_test.py        # `tools/arch-check.sh` runs it (check 19)
"""
import importlib.util
import json
import os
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


if __name__ == "__main__":
    for name in [k for k in os.environ if k.startswith("ACQ_")]:
        del os.environ[name]
    os.environ.update(LEFT, **KEPT)
    with tempfile.TemporaryDirectory(prefix="mock-world-") as scratch:
        the_environment(scratch)
        the_tools(scratch)
    sys.exit(f"mock_world_test: {len(fails)} failed" if fails else 0)
