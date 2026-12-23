# Testing notes

How this project checks its own work: what the tests are for, the
shapes of check that read as coverage and are not, and the one contract
surface on the GGG side. The experiments and narratives behind these
are history: the register walk at `7aee76ee`, and this file's longer
form at `b6197a82`.

## Purpose

The tests, constraints and abstractions here serve two things:
hardening the current implementation, and pinning behaviour so that
the daemon's internals can be rewritten, in place or by a fresh build
judged by the same suite, without losing the ability to catch
rate-limit violations and performance degradation. When they block or
impede that service we break or change them.

The central tension is that "simple but generic" and "catches real
regressions" pull against each other at the level of a single
assertion. Too tight breaks on every legitimate refactor until someone
loosens it into meaninglessness; too loose is a check that reads as
coverage and cannot fail. Where the right tightness is obvious the
invariant is probably not pinning anything interesting; where it is
genuinely hard is where the contract lives. The method that finds the
line is empirical: walk the bug register and ask of each entry what
invariant over observable output would catch it.

## Looks like coverage, isn't

Each a shape met more than once; the question behind them, *what else
here reads as a check but cannot fail?*, is the most useful one this
project has, and matters more as goal-seeking agents build against the
suite.

- **A stop condition that cannot fail.** "One HEAD per route" is a
  tautology when nothing restarts.
- **A checker that drops the evidence it exists to find.** Timestamps
  compared as strings.
- **Two clocks in one test.** A journal stamped with real time under a
  virtual-time assertion; the mock on real time and the daemon on a
  manual clock, so the mock's windows never expire and "one job fails
  after three 429s" is the mismatch, not a property. One `Clock` with
  two faces drives limiter, token expiry, journal and the mock; tests
  speak the daemon's clock. What stays on real time is deliberate: the
  mock's `sleep` job and the watchdog's poll.
- **A measurement where the thing cannot be seen.** A `wait_ms`
  measured where the wait is not.
- **A rule over inputs that never carry the case.** A 401 rule over
  journals none of which carries a 401 pins nothing: one that carries a
  401 can show the product re-sending the rejected bearer (C87), and
  sequential scenarios are blind to sends that overlap, so the pin sits
  at the server, where dispatch order is visible.
- **The rails verify behaviour, not which code.** A soak can run a
  binary predating the fix it was restarted for, every rail correct and
  blind to it. Provenance is its own category (C84).
- **A clean run proves less than it feels like it does.** The
  sleep-frozen expiry clock is a fault no clean run shows: reading the
  code finds it, and a live run confirms it only where the fix is
  missing.
- **A fix that is resolved only while a rail is armed.** With the
  live run's rails off, the shipped default, the product could still
  re-send a dead grant per flight (C24).
- **Read the sites before deciding what to do with them.** "Sixteen
  sequence-literal assertions" can be seven redundant literals and nine
  counts already the right shape, which asks for a cross-check, not a
  conversion.
- **Commit the check, then break the code.** A chained `cd` that fails
  silently into a `git checkout` discards an uncommitted invariant.

## The journal is the contract surface

The send journal records what the product emits, one line per send on
the daemon's clock, never a token or a body; its fields are listed once,
on `Rails::journal_line` (`crates/acquisition-daemon/src/rails.rs`).
Every harness daemon journals;
`assert_journal_matches_wire` holds the journal equal to what the test
server received, so the journal's own failure is caught by the recorder
and the recorder's coupling by the journal.

Invariants derived from the register, not from the code. The oracles
are in `crates/acquisition-daemon/src/daemon/tests/harness.rs`, and
every journaling harness daemon ends through one teardown
(`finish_with`): the contract oracle (`assert_wire_contract`) and the
pacing replay (`assert_paced`), and against the counting mock never over
the limit (`assert_never_over_the_limit`); where a scripted server
records, `finish_harness_wire` adds the wire comparison
(`assert_journal_matches_wire`). Two tests meet
the rails' ceiling by recording a forged answer, never a forged send.
The rest are scenario pins:

| Invariant | Source | Pins |
| --- | --- | --- |
| journal send methods == wire, in order, header as line 0 | R4 | the oracle itself |
| per `(pid, route)` a send is `HEAD` exactly when its route is unopened: not `oauth-token` or the two routes the daemon sends no HEAD, `profile` and `league`, and no `HEAD` of it answered but by a block or a 401 | N16/N24, C223 | a route's opening |
| `counted == (method != HEAD)` | N24 | the product's accounting |
| no send starts where the daemon's own limiter and ladder, replaying the journal's events (each send's `start`, its `heard`, its end at `ts`) in instant order (in one millisecond: ends, the start, then reports; an instant is the test clock's wall less the lid closes before it), refuse it at that instant: its lane as it stood then with one out, within 200 ms of the start before it, before its count's wait ends (a period and `REPORT_MARGIN` from the headers that reported a full window), or under a closure (`assert_paced`); that no send waited longer than its rules asked is each scenario's to pin, by its literal waits (`journal_waits`, the wire tables, the pacing table) | N19, C219, C190, C216, C222 | the safety floor, on every journal |
| after a 401 the account's next send is `POST oauth-token` (sequential, over the journal); no HEAD or GET reads the rejected bearer once its 401 has landed (concurrent, at the server) | N34, C87 | refresh on rejection |
| after a laptop sleep past expiry, no 401, a refresh reaches the wire, all sends within 60 virtual s | R8 | wall-clock expiry |
| a restored session with an unexpired access token sends no `POST oauth-token` in ordinary reuse (a 401 or `auth check` refreshes sooner) until it has no more life than a send's deadline, and one there | C135 | the access token kept beside the refresh token |
| no send answered 429; every reported window state `hits ≤ max` with no restriction active (`assert_never_over_the_limit`) | N4/N25 | never over the limit; real only against a counting mock (`MockPolicy`), in the mock teardown's tests |

Each has been broken deliberately and seen to fail. A pre-emptive hold
appears as `wait_ms` on exactly the send that was held and as ETA on
every job behind it; a column of zeros with one large value is the
expected shape.

## Three kinds of "cannot"

About half the register's entries have a journal invariant. The rest:

1. **Not on the wire**: reporting, persistence, config, job identity,
   the reason a job was refused. A rewrite may change all of it.
2. **Absence**: a line-based oracle cannot see a send that never
   completes; the answer is the send's deadline on the daemon's clock
   (C161), whose expiry the wire table forces: a send cut before its
   answer is a line with no status, one cut during its body a line with
   its status.
3. **Vacuous offline**: *never over the limit* and *same-name policies
   share counters* are real only live or against a mock that keeps
   counters; a scripted server echoes whatever the script names, so
   asserting them there would pin the script. `mockggg.rs` keeps
   counters on the test's `Clock`, so the N6 stress asserts them; the
   scripted-server tests stay kind 3 by nature. Kind 3 is the list of
   things a goal-seeking builder could get wrong without the suite
   noticing; the live runs are the un-gameable half and stay human-run.

## The suite's shape

The suite is read by contract surface, each with its oracle and its
corpus:

- **The GGG side.** The oracle is the journal ("The journal is the
  contract surface" above), the corpus the scripted-server scenarios;
  the daemon's harness also drives internals beside them ("What a
  rewrite keeps").
- **Facts and plans.** The oracles are the store's public API, the C35
  annotation tests, the migrations, the C38 envelope and the committed
  JSON schemas. A test naming the store's SQL internals is mechanism
  (C48, the schema is internal).
- **The search.** The oracle is the answer: query text in, answer JSON
  out, over items entered through the store's ingest, with the
  metamorphic properties and the trade oracle over captured searches.
  A question asked of a written world is a row (C239): `case` and its
  `why` in a file of `crates/acquisition-search/tests/cases/`, over a
  world of `crates/acquisition-client/tests/worlds/`. Adding one
  compiles nothing. The words a row has are in `tests/cases.rs`'s
  module doc, a world's in the harness's `world.rs`; every count is
  worked by hand from the world, and nothing writes a row from a run.
  To run the rows:
  `cargo nextest run -p acquisition-search every_row_is_answered`.
- **The doors.** The oracle is the CLI's golden transcript and the
  MCP's field-for-field comparison over one facts table ("The
  journey"), beside the protocol's wire fixtures and the fixture
  worlds.

The store's and the plan's unit tests live in `crates/<crate>/unit/tests/`,
each declared from `src/` by `#[cfg(test)]` and a `#[path]`, outside
the `src/` the contract revision and the search's build name digest,
so a test edit rebuilds only its crate's test unit; a new
test module follows its neighbours there.

Every process test takes the one harness (C122),
`crates/acquisition-client/tests/harness/mod.rs`, which the CLI's and
the MCP's `tests/harness/mod.rs` bind to their binary. The CLI's
goldens are under `crates/acquisition-cli/tests/goldens/`, and
`tools/docs-check.sh` refuses a golden no test names. A test that sets
the process environment (one that calls `session(`) is a binary of its
own.

## The journey

One first session, from login to `daemon stop`, is held at both doors
over the mock's real-shaped items (C123): the CLI's
`crates/acquisition-cli/tests/journey.rs` records it as one golden
transcript, `goldens/journey/a_first_session.txt`, and the MCP's
`crates/acquisition-mcp/tests/journey.rs` drives the same steps through
the tools, each field compared. Both read one table of facts,
`crates/acquisition-client/tests/harness/journey.rs`: the requests per
plan, the tabs and items, each query's total, the price, the shop's
page, the journal's GETs per route. The CLI's golden holds the wording;
the table holds the numbers both doors must see, so a change to the
mock's items is one edit there and one regeneration.

Each test starts its own daemon with the journal on its own command,
and after the stop checks the journal by field through the shared
reader (`assert_journal_holds`): the header and one pid across every
send, a send a HEAD exactly when its route is unopened (C223), `counted`
exactly on non-HEAD sends, no 429 and no window over
its maximum, and the GETs per route exactly what the plans named.

The user-agent is no journal field; the mock holds it instead. It
answers 400 to any request the daemon sends (an API GET or HEAD, a
token POST) that does not carry the registration's user-agent, written
out in `mockggg.rs`'s one `answer`, so every test that faces the mock,
the journey included, fails on a change to either side (invariant 4).
On the client harness's process tests the mock reads the wire; on the
door's scenarios it reads the prepared request in-process (C161, the
mock's in-process face), so there the check holds what the choke point
prepares, not what reqwest sends. The wire half is the production
transport's real-wiring tests': the spec's table of the four sends
(`c161_each_send_is_prepared_by_the_choke_point_and_reaches_the_wire_as_prepared`)
holds that the user-agent the choke point prepares reaches the wire
through the production transport. A retry
through a Cloudflare block is out of the journey's reach: the mock
never serves a block, and a rule over inputs that never carry the case
pins nothing.

## What a rewrite keeps

- Component unit tests (the limiter's are its spec) survive with the
  component and vanish with it.
- The journal invariants and the laptop-sleep scenario need only a driving
  surface of about five calls: construct a daemon with a base URL, a
  clock and a credential store; submit a job; await it terminal; read
  the journal. `wait_ms` is a requirement on any design.
- Harness tests that reach into internals pin this implementation's
  concurrency mechanics; they die with a rewrite and should. The
  harness leaves `daemon/tests/` the day a fresh build of the daemon
  starts, not before.
