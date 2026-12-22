#!/usr/bin/env python3
"""mock_world.py: a mock world's environment.

    eval "$(python3 -I tools/mock_world.py env WORLD)"
        this shell in the mock world whose directory is WORLD: every
        variable the definition clears is unset, whatever left it, and
        the world's own are exported

The definition is `mock-world.txt`, beside this file, read here and by the
tests' harness; nothing else lists it (`tools/arch-check.sh`, check 19). A
Python tool imports this module and starts its programs with `env(world)`.
`tools/mock_world_test.py` holds what is promised here.
"""
import os
import shlex
import sys

DEFINITION = os.path.join(os.path.dirname(os.path.abspath(__file__)), "mock-world.txt")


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


def shell(world):
    """`env` as lines a POSIX shell evaluates in place."""
    gone = sorted(set(os.environ) - set(cleared()))
    lines = [f"unset {' '.join(gone)}"] if gone else []
    return lines + [f"export {k}={shlex.quote(v)}" for k, v in values(world).items()]


def main(args):
    # a shell reads these lines, on Windows too, where Python would end them with a carriage return
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    if args[:1] == ["env"] and len(args) == 2 and args[1]:
        print("\n".join(shell(args[1])))
    else:
        sys.exit(__doc__)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
