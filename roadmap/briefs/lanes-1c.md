# lanes-1c — A live run's driver stops by the journal

Builds #524: the driver half of ruling 7 of `lanes-design.md`, its
rule ruled in #523 ("add the field"); C218 (the driver's stop).

## Goal

A live run ends at the first 429 or block its daemons journal, and
starts no daemon after it. Each driver starts, watches and stops its
daemons through one set of functions that holds the rule, so a driver
cannot start one unwatched. The live-run skill stops forbidding a
run, and says how a stop reads.

## Inputs

- #524 and #523; `gh issue view 512 --comments` (the stale
  sentences); the review of this brief,
  `roadmap/reviews/lanes-1c-brief-21754882c.md`.
- Held: invariant 3; C129 (what a block is); C133 (the one exit: a
  second signal cuts the drain); C216 (the ladder); C84 (the `open`
  header names its daemon); C189 (a live run is the owner's).
- CI at `02b34e3ec`, by `gh run list --branch main --workflow "Gate
  (Linux)" --limit 1` and the same for `Gate (Windows)`: 48427071247
  and 48427070938, both success.

## Decisions

1. **One value writes both fields.** `SendReport::shape` becomes
   `verdict: Option<Verdict>` (`Copy`); `journal_line` writes `shape`
   and `"block"` from it. A test's report builds it with
   `Verdict::of`. `KEYS` in `rails.rs`'s journal test and
   `journal_projection` gain `block`; `heard_of_line` asserts it equal
   to the verdict it rebuilds, and absent where it rebuilds none.
2. **The rule passes named forms; every other line stops.**
   `first_stop <journal> <offset>` in `tools/preflight.sh`, the one
   reader of the rule, prints the first finished line after the offset
   that stops, with its reason. A line passes only as the `open`
   header, or as a send (`method` a string) whose `status` key is
   present and is `null`, a 2xx, or a non-2xx other than 429 with
   `"block": false`. A torn last line waits while the daemon lives;
   once it is gone, a fragment or a journal that cannot be read stops.
3. **One owner for a lifetime: its watcher.**
   - `launch_daemon <max_sends> <outfile>` sets `DAEMON_PID` and is
     never called in `$(...)`: one contract in place of tracer's
     `DAEMON_STARTED` and persist's pid on stdout. It refuses a
     ceiling that is not a positive integer (`ceiling_ok`, which the
     drivers also call on their arguments), refuses while `stop.txt`
     exists or the last lifetime has not ended, takes the journal's
     size, and starts `env … "$ACQD" &` (`env` execs: `$!` is acqd).
     It returns once the `open` header after that offset names `$!`
     and `daemon status` reports that pid; otherwise its watcher
     stops the daemon and the driver fails.
   - The watcher alone signals its daemon, once: SIGTERM, on a stop
     line or on the driver's request. On a stop it writes the line and
     the reason to `stop.txt` and prints them. It keeps scanning until
     a scan made after the pid is gone, and its exit status says
     whether the run stopped.
   - `end_lifetime` joins the watcher, which is how a lifetime ends;
     a stop fails it, naming `stop.txt`. `stop_daemon` is the request
     and `end_lifetime`; persist's `kill -9` is followed by
     `end_lifetime`.
   - `run_watched <max_sends> <outfile> <command...>`: launch, run the
     command to its end (a daemon gone ends its client), stop, then
     fail on a stop whatever the command said, else return the
     command's status. Its status is captured, so `set -e` never skips
     the stop.
4. **First contact is a driver.** `tools/first-contact.sh [--mock]
   <sends> <acq args...>`: the drivers' entry checks (the environment
   unset, a terminal for live, `ceiling_ok`) before the preflight; a
   bundle under `runs/`; `run_watched`; `provenance_matches_journal`;
   and the bundle's path on every exit. `--mock` is a scratch world
   logged in by tracer's scripted login, moved to preflight.sh as
   `mock_login <user>` (the caller owns the lifetime) and called by
   both.
5. **The skill.** First contact is `first-contact.sh`. "The rails"
   becomes the ceiling and the stop, and what every daemon holds now.
   "If something trips" becomes "If a run stops": read `stop.txt` and
   the journal; a 429's or a block's closure waits in the world and
   no verb ends it (C216), while a line the watch could not judge
   made none; the cause goes in the ledger; `acq jobs --all` reads
   the queue offline, and unwanted work left there ends the procedure
   for the owner, since `acq cancel` needs a daemon and a daemon
   restores the queue. The tools' references to the section follow
   its new title.

## Find first

- `python3 -I tools/bothy.py pack --path crates/acquisition-daemon/src/rails.rs crates/acquisition-daemon/src/ratelimit/choke.rs crates/acquisition-daemon/src/daemon/tests/harness.rs crates/acquisition-daemon/src/daemon/tests/dispatch.rs crates/acquisition-daemon/src/daemon/tests/idle.rs`.
- `git grep -n 'SendReport {' -- crates` and
  `git grep -nE '"shape"|journal_projection|journal: vec!' -- crates/acquisition-daemon`:
  every report and every expected line the field changes.
- `git grep -nE 'spawn_daemon|stop_daemon|DAEMON_STARTED|PID[12]|daemon_up|"\$ACQD"|daemon stop|auth --no-browser' -- tools/tracer-rung.sh tools/persist-check.sh`.
- `git grep -n -i -E 'tripwire|trip cause|something trips|360 ?s' -- tools .claude/skills/live-run`.
- `.cargo/mutants.toml`'s `exclude_re` block against each file the
  step edits (check 16 of `tools/arch-check.sh`).

## Done when

- C218's *Pinned:* names `tools/preflight-breakers.sh`.
- `SendReport` names no `shape`; `KEYS` and `journal_projection`
  carry `block`; `heard_of_line` asserts it on every journal the
  harness reads.
- `tools/preflight-breakers.sh` stages and requires, with stand-ins
  for `acqd` (writes its header and lines, records each signal it
  gets) and `acq` (answers `daemon status --json` with that pid):
  - each form that passes, and each that stops: 429, a block, a 403
    whose `block` is absent or `"false"`, a send with no `status` key,
    a line that is not JSON, and two stopping lines in one poll (the
    first named);
  - a torn line while the daemon lives, and after it exits; a stop
    line before the offset; a missing journal; a header naming
    another pid; a ceiling of `ten`;
  - `run_watched` over a command still running when the line lands:
    it fails, prints the line and the reason, and the daemon gets one
    signal though it writes a line while draining;
  - a daemon that writes a stop line and exits, then `launch_daemon`
    at once: refused, its stand-in never started;
  - `first-contact.sh` piped in live mode, and with `ten`: each
    refused before the preflight.
- `first-contact.sh` is executable, and the skill gives its command.
- Each prints nothing:
  `git grep -nE '"\$ACQD"|"\$ACQ" daemon stop|ACQ_TRIPWIRE|tripwire_enabled' -- tools/tracer-rung.sh tools/persist-check.sh tools/first-contact.sh`;
  `git grep -n -i -E 'tripwire|trip cause|something trips|360 ?s|until #524' -- tools .claude/skills/live-run`.
- The commit message names `tools/tracer-rung.sh --mock`,
  `tools/first-contact.sh --mock 3 leagues` and
  `tools/tracer-rung-breakers.sh` passing on the step's tree.
- The gate is green on the step's tree.

## Not in scope

- `bucket-probe.py`'s stop and the verifiers' pass criteria.
- The daemon's answer to a 429 or a block (C216); a journal write that
  fails (the promise covers journaled answers); offline cancel and
  the queue's restore.
- Persist's mock run (#287); what a 401 means (#447); the README's
  retired `ACQ_TRIPWIRE` row; records (`audits/`, `roadmap/`, the
  ledgers, `docs/`).

## Rules

`TEMPLATE.md`, and: a driver runs here in `--mock` alone (C189). The
drivers run on macOS under bash 3.2 and BSD tools, and CI runs the
breakers on Linux: write for both, and run `preflight-breakers.sh` on
the Mac before the push.

## Report

`TEMPLATE.md`.
