# The world of the seat before alpha.2, and its start

The seat skill's page door, for a seat with a login: an empty world, a
daemon the window starts at Sign in, nobody signed in. The runner is a
session started from the Claude desktop app, whose browser pane must
reach the window's loopback address, so the world is made on the
computer that app runs on, from a checkout of this tree there.

## Make it

From the repository's root, never while the gate runs:

```sh
cargo build --release -p acquisition-cli -p acquisition-daemon -p acquisition-desktop
W=~/seat-worlds/first-run-2026-12/page-opus-3
mkdir -p $W/bin
cp target/release/acq target/release/acqd target/release/acq-desktop $W/bin/
python3 -I .claude/skills/seat/seat.py $W $W/bin setup --daemon
cp audits/first-run-2026-12/seat-2/BRIEF.md audits/first-run-2026-12/seat-2/PROMPT.md $W/
python3 -I tools/mock_world.py run $W -- $W/bin/acq-desktop --help > $W/HELP.txt
nohup python3 -I tools/mock_world.py run $W -- env ACQ_IDLE_SHUTDOWN=86400 \
  $W/bin/acq-desktop --no-window > $W/window.out 2> $W/window.err &
echo $! > $W/window.pid
head -1 $W/window.out    # the window's address: the world is ready when this prints one
```

## Start the runner

In the Claude desktop app's **Code** tab, a new **local** session, Opus,
its folder `$W`, no worktree, typed there and not over Remote Control;
never a chat or a Cowork task with the folder shared into it. Its first
message is the text of `$W/PROMPT.md`. It writes `$W/REPORT.md`.

The first run in these papers (`REPORT-1.md`, a world of `446b2f051`)
was started in a chat and stopped at T1. The app gives a chat's browser
pane public hosts only: it blocked the sign-in page's redirect to the
daemon's callback each time, by the app's own log ("Blocked redirect to
private host on public-hosts-only context"). The same programs signed
in as `NewExile` by the same clicks in headless Chrome, so the stop is
no fault of the tool's. Its other findings stand to be judged.

## After

```sh
cp $W/REPORT.md audits/first-run-2026-12/seat-2/REPORT.md
kill $(cat $W/window.pid)
python3 -I .claude/skills/seat/seat.py $W $W/bin teardown    # stops the world's daemon, removes its store
```

The report copied here is the run's record; the
session that takes it reads it against the tree, writes the fate table
and the ledger row, retires the brief, and notes the run on #477.
