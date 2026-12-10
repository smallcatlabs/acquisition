# lanes-1c — A live run's driver stops by the journal

Builds #524: the driver half of ruling 7 of `lanes-design.md`, its
rule ruled in #523 ("add the field").

## Goal

A live run ends at the first 429 or block its daemons journal, and
starts no daemon after it. Each driver starts, watches and stops its
daemons through one set of functions that holds the rule, so a driver
cannot start one unwatched. The live-run skill stops forbidding a
run, and says how a stop reads.

## Inputs

- #524 and #523; the review of lanes-1b's brief,
  `roadmap/reviews/lanes-1b-brief-267798bd8.md`, findings 2 to 5, 8
  and 10; #512's comment (the skill's and the tools' stale sentences).
- Held: invariant 3; C129 (what a block is); C133 (the one exit,
  which a signal reaches as `daemon stop` does); C216 (the ladder: the
  daemon's own wait after a 429 or a block); C84 (the journal's
  `open` header names its daemon); C189 (a live run is the owner's).
- CI at `02b34e3ec`: Gate (Linux) 48427071247 and Gate (Windows)
  48427070938, both success.

C218 (the driver's stop) is recorded with this brief, in
`decisions/network.md`; its *Pinned:* is this step's.

## Decisions

1. **One value writes both fields.** `SendReport::shape` becomes
   `verdict: Option<Verdict>` (`Verdict` is `Copy`), and
   `journal_line` writes `shape` and `"block"` from it, so no line
   carries one without the other. A test's report builds its verdict
   with `Verdict::of`. `KEYS` in `rails.rs`'s journal test and
   `journal_projection` in `daemon/tests/dispatch.rs` gain `block`;
   `heard_of_line` in `daemon/tests/harness.rs` asserts it equal to
   the verdict it rebuilds, and absent where it rebuilds none.
2. **One rule, read by one function.** `first_stop <journal>
   <offset>` in `tools/preflight.sh` reads the finished lines after
   the offset (a torn last line waits) and prints the first send line
   that stops the run, with its reason: a status of 429; a landed
   non-2xx whose `block` is true or is not a boolean; a finished line
   that is not JSON. A status of null, a 2xx, a landed non-2xx with
   `"block": false` and the `open` header pass. The watcher and the
   lifetime's end both call it, and no other tool reads the rule.
3. **The lifetime is preflight.sh's, and it owns the pid.**
   - `launch_daemon <max_sends> <outfile>` sets `DAEMON_PID` and is
     never called inside `$(...)`, one contract for both drivers in
     place of tracer's `DAEMON_STARTED` and persist's pid on stdout.
     It refuses while `$RUN_DIR/stop.txt` exists or a daemon it
     launched has not ended. It takes the journal's size, then starts
     `env … "$ACQD" &` (`env` execs, so `$!` is acqd's pid). It
     returns once the `open` header after that offset names `$!` and
     `daemon status` reports the same pid. A journal that is missing
     or unreadable, a header that never comes, or a daemon that dies
     first sends the pid SIGTERM and fails the driver.
   - The watcher runs in the background. Each poll it notes whether the
     pid is alive, then calls `first_stop` from the lifetime's
     offset. On a stop it writes the line and the reason to `stop.txt`,
     prints them to stderr and sends the pid SIGTERM (C133's exit).
     It ends after a scan made once the pid was gone, so its last scan
     covers every line the daemon wrote.
   - `end_lifetime` waits for the pid to be gone, failing past
     C133's bound, then for the watcher. It fails, printing
     `stop.txt`, if a stop was made. `stop_daemon` is SIGTERM then
     `end_lifetime`: the signal reaches exactly the pid launched, and
     no socket is asked. Persist's `kill -9` is followed by
     `end_lifetime`.
   - `run_watched <max_sends> <outfile> <command...>` launches the
     daemon, runs the command, stops the daemon and then returns the
     command's status.
4. **First contact is a driver too.**
   `tools/first-contact.sh <sends> <acq args...>`: the preflight
   (live), a bundle at `runs/<date>-first-contact-<time>/`,
   `run_watched` over `"$ACQ" <args>`, `provenance_matches_journal`, and
   the journal's path. It has no `--mock`: the breaker drives
   `run_watched` itself, and tracer's rehearsal drives the launcher
   with a real `acqd`.
5. **The skill.** First contact is `first-contact.sh`, never `acq`
   with a knob. "The rails" becomes the ceiling and the stop, and lists
   what every daemon holds now (closures, the dead grant, the
   deadline, the journal). "If something trips" becomes "If a run
   stops": read `stop.txt` and the journal; the closure that answer
   made waits in the world, and no verb ends it (C216); write the
   cause in the ledger, then run `acq jobs` and `acq cancel` before
   any run. The 360 s rule, `reset-tripwire` and "No live run until
   #524" go, and so do the sentences of #512's comment.

## Find first

- `python3 -I tools/bothy.py pack --path crates/acquisition-daemon/src/rails.rs crates/acquisition-daemon/src/ratelimit/choke.rs crates/acquisition-daemon/src/daemon/tests/harness.rs crates/acquisition-daemon/src/daemon/tests/dispatch.rs`.
- `git grep -n 'SendReport {' -- crates`: every report the field
  changes. `git grep -n '"shape"' -- crates tools`: every line made
  or read by hand.
- `git grep -nE 'spawn_daemon|stop_daemon|DAEMON_STARTED|PID[12]|daemon_up|"\$ACQD"|daemon stop' -- tools/tracer-rung.sh tools/persist-check.sh`:
  each launch and stop, and what its caller keeps.
- `git grep -n -i -E 'tripwire|limiter hold' -- tools .claude/skills/live-run`.
- `.cargo/mutants.toml`'s `exclude_re` block, read against each file
  the step edits (check 16 of `tools/arch-check.sh`).

## Done when

- C218's *Pinned:* names `tools/preflight-breakers.sh`.
- `SendReport` names no `shape`. The journal test's `KEYS` and
  `journal_projection` carry `block`, and `heard_of_line` asserts it on
  every journal the harness reads.
- `tools/preflight-breakers.sh` stages and requires, with a script
  standing in for `acqd` that writes its header and lines and sleeps:
  each answer that stops a run (429, a block, a non-2xx naming no
  `block`, a line that is not JSON) and each that does not (2xx, 401
  with `"block": false`, a status of null, the header); a torn last
  line; a qualifying line before the offset; a missing journal, and a
  header naming another pid; `run_watched` over a command still
  running when the line lands, which fails and prints the line and
  the reason; and `launch_daemon` after a stop, which refuses, and
  its stand-in never starts.
- This prints nothing:
  `git grep -nE '"\$ACQD"|"\$ACQ" daemon stop|ACQ_TRIPWIRE|tripwire_enabled' -- tools/tracer-rung.sh tools/persist-check.sh tools/first-contact.sh`,
  and so does `git grep -n -i -E 'tripwire|limiter hold|until #524' -- tools .claude/skills/live-run`.
- The commit message names `tools/tracer-rung.sh --mock` passing and
  `tools/tracer-rung-breakers.sh` holding, both run on the step's
  tree before the push.
- The gate is green on the step's tree.

## Not in scope

- `tools/bucket-probe.py`: its own stop, on any answer that is not a
  2xx, is stricter and has its own self-test.
- The daemon's answer to a 429 or a block (C216), and a journal
  write that fails: the promise covers journaled answers.
- Persist's mock run (#287), whatever 401s mean (#447), and the
  README's retired `ACQ_TRIPWIRE` row.
- Records (`audits/`, `roadmap/`, the ledgers, `docs/`) stay as
  written.

## Rules

`TEMPLATE.md`, and: a driver runs here in `--mock` alone; live mode
is the owner's (C189). The drivers run on macOS, under bash 3.2 and
BSD tools, and CI runs the breakers on Linux: write for both, and run
`tools/preflight-breakers.sh` on the Mac before the push.

## Report

`TEMPLATE.md`.
