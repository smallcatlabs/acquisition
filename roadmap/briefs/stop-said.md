# stop-said — a stopping daemon says so, and `acq daemon stop` says when it did not see the exit

## Goal
Once a stop begins, the daemon refuses new work as "the daemon is
stopping", and `daemon status` says nothing of it. `acq daemon stop`
prints "daemon stopped" and exits 0 even when it never saw the daemon
go. After this step the status carries `stopping` and every surface that
prints the status says it. A stop that was acknowledged but not seen
through says so in the restart path's words and exits 1. Closes #222's
two "work" items (`gh issue view 222 --comments`).

## Inputs
- #222 and its comment of 2026-11-20; `git show 0c4a0829 c526a3c3`.
- C133 (one exit for every cause), C157 (a lifecycle is an event
  table; the idle claim and the swap happen at the ingress, outside
  it), C85 (`daemon_stop` on the plane every version reads), C10 and C84
  (a new contract revision is replaced or reported by identity, never
  read), C144 and C147 (report no success not earned; a failed stop is
  reported), C137 (a deadline is pinned by forcing its expiry, and a
  liveness deadline widens through a knob on the isolation list), C53
  (JSON changes are additive), C146 (a field's words are the same on
  every surface), C116, C122, C153, C11 (failure exits 1).
- Daemon: `server.rs` (`refuse_while_stopping`, `begin_exit`, the
  `DaemonStatus` and `Dashboard` arms), `rails.rs` (`begin_stopping`
  and its doc), `tests/exit.rs`.
- Protocol: `status.rs` (`RailsStatus`; `closed_routes` is the precedent
  for an additive field), `tests/wire.rs`, `build.rs` (any edit to
  `status.rs` moves the contract revision).
- Client: `client.rs` (`Stopped`, `stop_until`, `stop_any_at`,
  `STOPPED_WITHIN`, `parse_within`, `NotReplaced::StillAfterRespawn`'s
  words), `door.rs` (the `Door::Stop` rows already end in
  `Outcome::Stopped(Acknowledged)`).
- CLI: `run.rs` (`DaemonCmd::Stop`), `daemon_cmd.rs` (`rails_text`),
  `cli.rs` (the help), `tests/daemon_stalled.rs` (a fake peer that
  replays a real hello). MCP: `describe.rs` (`DAEMON`).
- CI: as `TEMPLATE.md` says, read first.

## Decisions
1. **The field.** `RailsStatus.stopping: bool`, `#[serde(default)]`,
   always serialized. It is true exactly when a submit would be refused
   as stopping: one daemon predicate (the exit begun, or the idle exit's
   claim taken) read by `refuse_while_stopping` and by one function
   that builds the rails status for the `DaemonStatus` and `Dashboard`
   answers. It reads true from the stop's ingress (or the idle claim)
   until the process ends. After the socket is removed an observer
   finds no daemon and says so as today. `halted` keeps its meaning (a
   halt with a remedy), and the rails' own flag stays the choke point's.
   `begin_stopping`'s doc no longer says the status leaves it out.
2. **The words for item 1.** `daemon status`, on its own line before any
   `HALTED` line: `STOPPING: this daemon has begun to exit; it sends
   nothing new and refuses new work until it is gone, and the next job
   command then starts a new one`. The field's doc and the MCP's
   `describe` entry for a compatible daemon say the same:
   `rails.stopping` true once the daemon has begun to exit; it sends
   nothing new and refuses new work until it is gone; ask again then.
   The `daemon status` help names it.
3. **The stop's outcome.** `stop_any_at` returns what the stop came to
   beside the daemon. No product caller discards it, and no test asserts
   `Gone` from a real daemon (that would assert a wall-clock bound).
4. **The words for item 2.** The clause `acknowledged a stop but did not
   confirm its exit within {N}s, so it may still be running` is made by
   one function in the client crate, which the replace path's words and
   the CLI both call. `acq daemon stop`, unconfirmed: on stderr, `the
   daemon (pid N) <clause>: `acq daemon status` says whether it is`
   (another build's: `{found} <clause>: …`), then the logged-out line
   when sessions ended. Seen gone: the words stand as they are.
5. **Exit code and JSON.** Unconfirmed exits 1 by `AlreadyReported`,
   the convention for a result printed in full that is not a success
   (`git grep -n AlreadyReported -- crates/acquisition-cli/src`; logout
   with a failed keyring clear is the model). `--json` keeps its
   document on stdout and adds `exit_confirmed` (false here, true when
   seen gone); `stopped` stays true, the daemon having acknowledged. The
   help lists `exit_confirmed` and `sessions_ended`, which it omits now.
6. **The bound gets a knob.** Once its expiry fails a command, the stop's
   wait is a liveness deadline (C137): `ACQ_STOP_WITHIN=<s>`, default 20,
   read by `parse_within`, widened to 60 on the client harness's
   isolation list, at 0 forcing the expiry. C137's knob list in
   `decisions/daemon.md` names it in the first commit; the README gains
   its knob row.
7. **The pins.** Daemon: `a_submit_after_the_exit_begins_is_refused_as_stopping`
   (through the door) reads the status false before the stop and true
   after; `c157_a_connection_admitted_after_the_idle_claim_meets_the_exit`
   reads it true in the claim window. No `Life` row: nothing in the
   machine changes. Protocol: the wire sample carries the key, and the
   lenient-read test reads a status without it as false. CLI: the
   `rails_text` unit test holds the line; a test beside the stalled one
   (its binary sets the environment) runs `daemon stop` and `--json`
   against a peer that answers `stopping` and lingers, under
   `ACQ_STOP_WITHIN=0`, and one golden holds the words, stream and exit.
   MCP: `daemon_status.rs` asserts the describe entry names
   `rails.stopping`.

## Find first
- `git grep -n "RailsStatus {" -- crates`: literals the field touches.
- `git grep -n "rails()\.status()\|refuse_while_stopping\|fn claimed" -- crates/acquisition-daemon/src`.
- `git grep -n "stop_any\|STOPPED_WITHIN\|Outcome::Stopped" -- crates`.
- `git grep -n "daemon stopped (pid\|\"stopped\"" -- crates README.md`:
  goldens and readers of the stop's words and JSON.
- `git grep -n "ACQ_HELLO_WITHIN" -- README.md decisions crates/acquisition-client/tests/harness`: where a knob is listed.
- `git grep -n "RailsStatus\|DaemonStatus" -- crates/acquisition-desktop crates/acquisition-window crates/acquisition-cli/src/web`: which pages read the rails.

## Done when
- A status asked after a stop began, or on a connection admitted after
  the idle claim, says `stopping: true`; before either, false.
- `daemon status` prints the `STOPPING` line; the field's doc, the
  help and the MCP entry carry Decision 2's words.
- The two wire fixtures carry `stopping`; a status without the key reads.
- `acq daemon stop` against a lingering peer at `ACQ_STOP_WITHIN=0`
  says "did not confirm its exit" on stderr and exits 1, and `--json`
  says `exit_confirmed: false` and exits 1; one golden holds both. A
  stop seen gone prints as before, with `exit_confirmed: true`.
- The clause has one maker, called by both paths.
- C137, the README's knobs and the isolation list name `ACQ_STOP_WITHIN`;
  `CLI-REFERENCE.md` is regenerated.
- The commit message names the delegated wire field in words.
- The gate is green on the step's tree.

## Not in scope
- The dashboard's paging (#177) and the annotation file's knob.
- `acq web`'s pages: the jobs page gets the field and says nothing
  (`decisions/frontends.md`, Not doing: new work on the pages). The
  desktop window reads no rails status.
- Why the daemon is stopping (stop, idle or signal) as a field.
- The exit's own bound (C133) and an MCP stop (C13: the MCP never stops
  a daemon).

## Rules
`TEMPLATE.md`. Also: every `acq` you run is in a mock world under your
scratch; do not push, and do not file or close an issue: the session
files the closed record of the wire field.

## Report
`TEMPLATE.md`.
