---
name: mock-session
description: Work against the mock daemon in an isolated session — store (its socket derives from it), keyring — with a scripted login. Use before running acq for anything that is not a live run.
---

# Mock session

Everything here talks to the daemon's built-in mock provider; nothing
reaches GGG. Isolation exists so a session never shares a world, its socket, or
the persisted job queue with the owner's real daemon or with another
session — a world is one daemon's (its lock refuses a second, C83), and
its socket is derived from it, so two worlds are two rendezvous and
nothing has to be named by hand.

## Set up

Build before the session, as before any daemon; see
[why build order matters](../session-close/SKILL.md#why-build-order-matters).

```sh
cargo build --workspace && ./target/debug/acq --version       # builds acq and its sibling acqd (C82)
python3 -I tools/mock_world.py run <scratch> -- ./target/debug/acq daemon status   # "daemon is not running" in a fresh world (status never spawns, C10)
```

Every command of the session starts so, with the same `<scratch>`: a
directory of the session's own, never the tree's shared
`target/dev-world`. `run` starts the command in the mock world there and
in no other: no `ACQ_*` or `MIMALLOC_*` of the caller's reaches it,
whatever left it, and the mock provider, no keyring, and the world's
store and logs are named (`tools/mock-world.json`, which says all of it).
Where the definition cannot be read it runs nothing. The examples below
write `in_world` for it:

```sh
in_world() { python3 -I tools/mock_world.py run <scratch> -- "$@"; }   # an agent whose calls each start a new shell writes it in each
```

A knob of one command's own goes after the `--`, by `env`: `in_world env
ACQ_NO_SPAWN=1 ./target/debug/acq accounts`. Typed before `in_world` it
is cleared with the rest, and nothing says so. A script that needs the
variables in its own shell takes the lines first and stops without them:
`lines=$(python3 -I tools/mock_world.py env <scratch>) || exit 1; eval
"$lines"` (`tools/release-smoke.sh` does, and needs Python 3 for it). `tools/arch-check.sh` refuses a tool or a skill that
lists the variables by hand.

## Read work: a seeded world, no daemon

For a read (a search, a tab list, prices, a page), skip the login: one
command writes an owner-shaped world (three accounts, two realms, three
leagues, prices, a saved search, a hostile tab name, and an old sync
policy, which nothing reads) through the store's own ingest, and prints the directory it wrote.

```sh
cargo run -q -p acquisition-verbs --example seeded-world -- <scratch>/store
in_world env ACQ_NO_SPAWN=1 ./target/debug/acq accounts   # no daemon: any contact is an error. Alice#1234, Bob#9, Carol#77; name one with --account
```

It is for reads: a mock login over it orphans its prices and policy,
and an apply runs over the mock's own world. Its rows are
`crates/acquisition-client/tests/worlds/seeded.world`.

## Log in without a browser

```sh
in_world python3 -I tools/mock_world.py login ./target/debug/acq   # --user NAME for a second account
```

It runs `acq auth`, approves its URL at the mock and exits as `acq`
does. Any username is accepted; policies count per username, so two
accounts are one login apart.

## Open the desktop window

`in_world ./target/debug/acq-desktop --no-window &` serves this world's window on loopback and prints its address, which a browser opens; `kill %1` (or Ctrl-C in the foreground) stops it.

## Rehearse a rung

`tools/tracer-rung.sh --mock` runs the identical flow the live run
uses, exact ceilings included, in a scratch world of its own under
`runs/mock/`. It takes the shell as a live run does: it drops a leftover
`ACQ_GGG`, `ACQ_PROVIDER`, `ACQ_MAX_SENDS` or `ACQ_IDLE_SHUTDOWN`, lets
`ACQ_CODESIGN_IDENTITY`, `ACQ_CLONES` and `ACQ_TEST_BROWSER` stand, and
refuses any other `ACQ_*` or `MIMALLOC_*` by name, so never start it
through `run`. The driver logs a mock account in itself and asks for the
league whole, or for the request's words after `--` (`-- tabs maps
--pages`). After
touching it, run `tools/tracer-rung-breakers.sh` too: it stages what a
run must leave behind (every send accounted for, a failed apply's
words kept), some seconds of mock daemons that no gate stage runs.

## Tear down

`in_world ./target/debug/acq daemon stop`. Mock access tokens live 60 s, so a daemon left up
exercises silent refresh; it idles out on its own after an hour with no
connections and no live jobs (C3), so stop it when the session ends.
