# Give-up 4 — the bounded drain (C133)

Rows: `giveup-4.tsv`. 18 `goes` (233 lines: 64 production, 169 test),
62 `may-stay`. The `goes` rows are the bound and what exists only for
it; nearly everything else the exit is made of is rewritten smaller, so
it is `may-stay`. Read at `main` 7899c2ae.

## 1. Searches

- `git grep -n -e begin_exit -- crates` — the brief's starting point. It
  hits `daemon/life.rs` (a doc line), `daemon/server.rs`,
  `tests/credentials.rs`, `tests/exit.rs`, `tests/harness.rs` and
  `tests/door.rs` (a doc line). It does not hit
  `acquisition-client/src/client.rs`: the client names `EXIT_BOUND` and
  C133, never `begin_exit`.
- `python3 -I tools/bothy.py show C133`, then `git grep -n -w C133 -- crates`
  — the 73 places, each read. Also `show` for C157, C137, C148, C25, C3.
- `git grep -n -e exit_bound -e EXIT_BOUND -e LEAVE_GRACE -e DRAIN_POLL -e EndAtOnce -e end_at_once -e '\.grace' -e 'exit\.bound' -e 'exit\.deadline' -e 'exit\.end' -e 'describe()' -e with_bound -- crates`
  — every reader of the bound, the grace, the deadline and the at-once end.
- `git grep -n -e begin_exit -e request_stop -e 'exit\.begun' -e 'exit\.arm' -e 'exit\.hand' -- crates`
  — every cause and every reader of "the exit has begun".
- `git grep -n -w -e HELD -e drive_drain -e await_a_look -e spawn_life -e recorded_leave -e spawn_drain -e 'drain(' -e exit_daemon -e exit_daemon_on -e await_leave -e BOUND -- crates/acquisition-daemon`
  — the test helpers and their users outside `exit.rs`.
- `git grep -n -e Acknowledged -e STOPPED_WITHIN -e stop_within -e stop_until -- crates`
  — the client's own wait, built on the bound.
- `git grep -n -e 'confirm its exit' -e 'may still be running' -e 'had not left' -e 'second signal' -e 'the bound of' -e 'nothing in flight' -e 'stopping; try again' -- . ':!roadmap' ':!audits' ':!HISTORY.md'`
  — the exit's words, in logs, refusals and tests.
- `git grep -n -i -e 'daemon stop' -e '15 s' -e drain -e SIGTERM -e signal -e stopping -- README.md GLOSSARY.md TESTING-NOTES.md CLI-REFERENCE.md MCP-REFERENCE.md REVIEW-CHECKLIST.md .claude/skills crates/acquisition-cli/src/cli.rs crates/acquisition-mcp/src/describe.rs 'crates/*/tests/goldens' tools .github .githooks .config .cargo`
  and `git grep -n -e '15 seconds' -e 'up to 15' -- crates '*.md'`
  — users' words, skills, tools, CI.
- `git grep -n -i -e drain -e 'in flight' -e EXIT_BOUND -e 'exit bound' -- crates ':!crates/acquisition-daemon'`
  — the other crates.
- `grep -n -o -i -E '[^.]*(15 s|second signal|exit.s drain|the drain|the bound)[^.]*\.' decisions/*.md AGENTS.md`
  — the rulings' sentences.

## 2. Pins

- `decisions/daemon.md:25`, C133's *Pinned:* `exit.rs`.
- `crates/acquisition-daemon/src/daemon/tests/exit.rs:429`
  `exit_cuts_a_stuck_job_at_the_bound`; `:574`
  `the_bound_ends_the_exit_though_every_worker_is_blocked` (the bound's
  thread, "its one pin"); `:1348`
  `c137_the_drain_bound_at_zero_cuts_what_is_in_flight`; `:549`
  `a_second_begin_exit_returns_at_once` (reads `exit.deadline`).
- `decisions/daemon.md:21`, C157's *Pinned:* names
  `c157_the_lifecycle_is_a_table_of_event_scripts` (`tests/exit.rs:1149`)
  and "the `Life` table" (`fn table`, 927-1143; the bound's rows are at
  1052-1056, 1117-1122 and 1133-1141).
- `decisions/daemon.md:20`, C137's *Pinned:* "the daemon's exit tests".
- `decisions/daemon.md:40`, C148's *Pinned:* the `c148_` tests;
  `tests/credentials.rs:332`
  `c148_a_stop_waits_for_a_logout_whose_clear_is_held` and `:801`
  `c148_the_dispatcher_the_idle_verdict_and_the_drain_hold_for_the_restore`
  drive the drain.
- `crates/acquisition-cli/tests/daemon_signal_exit.rs:85` and `:147`,
  through the real binaries (Unix).
- `decisions/shape-baseline.tsv:9` (`C133 52 8`) and `:8` (C157): rows
  `tools/bothy.py check` holds, which "only shrink".
- `crates/acquisition-client/src/client.rs:2387-2484`: the client's stop
  wait forced to expiry; it pins the client's bound, which is computed
  from the daemon's.
- No `tools/arch-check.sh` check, `.cargo/mutants.toml` entry, workflow
  line or hook names the drain or its bound.

## 3. Words a user meets

- `crates/acquisition-cli/src/cli.rs:1007` "The daemon waits up to 15
  seconds for requests already sent to GGG to land and be recorded,
  sending nothing new, and this command waits with it until the daemon is
  gone." Generated into `CLI-REFERENCE.md:905` and `:927`.
- `.claude/skills/live-run/SKILL.md:169` "it drains (sends in flight
  have 15 s to land, then it exits), and a second Ctrl-C exits at once
  (C133)."
- `tools/tracer-rung.sh:144` "After Ctrl-C it drains and leaves within
  18 s;".
- `crates/acquisition-client/src/client.rs:612` "acknowledged a stop but
  did not confirm its exit within {}s, so it may still be running"
  (`STOPPED_WITHIN`, 20 s; `crates/acquisition-cli/tests/harness/mod.rs:410`
  says "20 s" in a doc).
- The daemon log: `daemon.rs:293` "the exit ({why}) had not left {}s past
  its {}s bound: exiting at once, with no checkpoint"; `server.rs:961`
  "exit: the bound of {}s cut {}"; `server.rs:1177` "(left running on
  disk for the next daemon)"; `start.rs:229` "a second signal: exiting
  at once, with no checkpoint".
- Stays: `server.rs:581` "the daemon is stopping; try again in a
  moment"; `server.rs:980` "exit: nothing in flight" (asserted at
  `daemon_signal_exit.rs:122` and `tests/exit.rs:1202`);
  `GLOSSARY.md:103` "parked".
- `README.md`, `MCP-REFERENCE.md`, `TESTING-NOTES.md` and the goldens say
  nothing of the bound.

## 4. Rulings

- C133 (`decisions/daemon.md:25`): "the jobs past admission, the token
  refreshes and a pending login have 15 s of wall-clock time to land and
  be recorded." and "At the bound the drain ends; a second signal, or an
  exit not gone 3 s past the bound, ends the process at once, leaving
  what it cuts running on disk for C6 to replay."
- C137 (`decisions/daemon.md:20`): "a deadline it does not widen (the
  login's browser wait, the idle exit, the exit's drain) is forced by the
  test that pins it; at zero a deadline expires." No knob widens the
  drain; there is none to delete.
- C148 (`decisions/daemon.md:40`): "the exit's drain waits for a save in
  flight to its bound." Its clause "the dispatcher, the idle verdict and
  the exit's drain hold for it" keeps its sense without a bound.
- C157 (`decisions/daemon.md:21`): its text names no bound; its
  *Pinned:* names the `Life` table, and `daemon/life.rs:18-30` applies
  its criterion to the drain's deadline in a doc comment.
- C25 and C3 do not change. `AGENTS.md` has no sentence on the bound.
- Beyond the paper's list (C133, C148): C137 and C157 speak of it.

## 5. What must stay

- The once-only swap, taken before any lock (`Exit::begun`, the first
  three lines of `Exit::arm`, `begin_exit`), and the causes' channel
  (`Exit::hand`, `take_ingress`).
- Refusing while stopping: `refuse_while_stopping` (`server.rs:573`), the
  same check under the insert's lock (`queue.rs:1208`),
  `Rails::begin_stopping` and its flag (`rails.rs:235`, `:569`).
- C25 at an exit: `pick_runnable` picking nothing (`dispatch.rs:63`) and
  the turn-away at the limiter (`dispatch.rs:191`).
- `Daemon::leave` (`server.rs:621-675`): the two checkpoints, the
  socket, the exit; pinned by `acquisition-cli/tests/daemon_stop_checkpoint.rs`.
- The stop's connection held open until the process ends
  (`server.rs:209-216`); the client's `Stopped::Gone` reads it.
- The idle exit whole: `Timer::Idle`, `judge`, `Driver::begin`'s claim,
  `IDLE_REJUDGE`, `IDLE_CAP`, `LifeProbe`, `tests/idle.rs`, the claim
  tests, and `the_idle_verdict_holds_while_a_login_is_pending`
  (`tests/exit.rs:494-509`, no row: it never meets the bound).
- The first signal's path and the exit at once for a signal before the
  daemon is built (`start.rs:117-214`).
- The two `c148_` refusal tests (`tests/credentials.rs:844-905`).
- The client's `Stopped`, `stop_until` and their tests.
- What bounds the one send once the drain's bound is gone: the send's
  own deadline, invariant 1's pin
  `c161_each_send_is_cut_at_its_deadline_and_releases_its_permit`
  (`ratelimit/tests/spec.rs:2895`).

## 6. Undecided, and surprises

- The drain waits for more than sends. `InFlight` (`server.rs:1091`)
  holds six things: jobs past admission of any kind, jobs held before
  their send, token refreshes, login code exchanges, landings (keyring
  and account-index writes, the start's restore and a logout's clear
  among them) and a login between its profile and its registration.
  The paper's "the one send in flight" names part of this. Two daemon
  tests (both `goes`) and both CLI signal tests use a mock `sleep` job,
  which sends nothing, as the thing in flight.
- The bound's own OS thread is the only thing that ends an exit wedged
  behind a held lock or an unanswered keyring prompt (`daemon.rs:232-234`,
  `tests/exit.rs:563`). On Windows no signal is armed
  (`start.rs:135-137`), so there is no second signal either.
- The second signal does not exist only for the bound: it "must stay
  available while the loop checkpoints" (`life.rs:28-30`). So
  `EndAtOnce`, `Exit.end`, `Exit::end_at_once`, `watch`, `end_at_once`
  and the second CLI test are `may-stay`.
- `EXIT_BOUND` is classed `goes` though the client computes its own wait
  from it; `STOPPED_WITHIN` is `may-stay` on another figure. Least sure.
- Whether the lifecycle stays a machine with one timer left is the
  design's. If it does not, `daemon/life.rs` (229 lines), `Driver` and
  its loop (`server.rs:722-1076`) and the table with its two tests
  (`tests/exit.rs:914-1172`) go too; none of that is counted.
- `Sessions.exchanges` (`daemon.rs:565-568`) is a count read by the
  drain alone.
- Whether the stop polls (`DRAIN_POLL`, `Driver.looking`, `look`,
  `drive_drain`, `await_a_look`) or awaits its send rests on give-up 6.
- Left out: tests that reach the exit only through `begin_exit` and
  assert a refusal; struct literals and imports that name a going field
  or const (`daemon.rs:154`, `server.rs:752-756`, `tests/door.rs:591`);
  doc comments that only mention the drain (`login.rs:56`, `:115`,
  `daemon.rs:520`, `start.rs:117-138`).
