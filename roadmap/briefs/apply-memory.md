# apply-memory — a finished job's outcome leaves memory once its row is written

## Goal
Through one large refresh the daemon keeps every landed tab's body in
memory until the whole apply ends, and the allocator never gives that
memory back (#461). After this step a finished job's outcome stays in
memory only while its row is not written whole, and every reader of a
finished job's outcome, its tree running or gone, gets it the one way
a finished job of a departed tree already gets it: from the table. One
apply of 3,000 tabs then peaks near what the same sends cost as small
trees. Closes #461.

## Inputs
- #461 (`gh issue view 461`); `audits/simpler-daemon-2026-12/README.md`,
  "Memory through a large apply": the four runs, their commands, the
  samples under its `memory/`, and `memory-run.py` beside it.
- Daemon: `daemon/entry.rs` (`Entry`, `Entry::row`, `Daemon::end`),
  `daemon/dispatch.rs` (`conclude`, `maybe_finish_parent`,
  `evict_tree`), `daemon/queue.rs` (its head; `persist`,
  `restore_jobs`, `stored_result`), `daemon/server.rs`
  (`Request::Result`), `daemon/login.rs` (`wait_job_terminal`),
  `daemon/tests/harness.rs` (`held`, `wait_terminal`). Store:
  `jobs.rs` (`upsert`, `get`, `load_open`).
- Rulings: C6 (retired, its rule at `queue.rs`'s head: the queue
  persists; a failed queue write is sticky, and after one nothing
  leaves memory); C23 (retired, at `parents.rs`'s head: a parent's
  tally of its children); C144 (no success the daemon did not earn: a
  failure after the send keeps the fetched body as its payload); C47 (a
  row this daemon cannot read is refused by name, never "no job");
  C165 (a result carries the job's times); C134 (a broken internal
  invariant ends the process, its job marked); C158 (a daemon scenario
  crosses the frontend boundary only); C185 (a measurement runs alone
  on the machine); C153 (a finding joins an existing surface first);
  C154 (a retired test names its holder).
- CI: as `TEMPLATE.md` says, read first.

## Decisions
1. **What leaves, and when.** The whole outcome of a finished job,
   never its body alone: a success's payload and a failure's kept body
   (C144) are one rule with no second reader to keep in step. It leaves
   in `Daemon::end`, under `shared`, just after `persist`, when the
   row's write landed, the outcome serialized (not `Entry::row`'s
   `Value::Null` fallback), and no queue write has failed this lifetime
   (`queue_failed()`, the guard `evict_tree` reads). Otherwise it stays,
   and memory answers for it. What stays of a finished job is its
   `JobInfo` and its cancel flag: all the tally, the dispatcher, cancel,
   the list and the events read. `Entry`'s `Option<Outcome>` becomes a
   type saying which: none yet, held in memory, or on disk.
2. **One reader.** One `Daemon` function answers a finished job's
   outcome and times. Under `shared` it finds the job open (its state),
   held (a clone) or on disk or absent; then, the lock released, it
   reads the table through `stored_result`, whose refusals stand.
   `Request::Result`, `wait_job_terminal` and the harness's `held` call
   it; no other code reads an entry's outcome, and the accessor leaves
   `Entry`'s face. The two `queue.rs` readers the issue names read an
   entry built from a row, not memory: `stored_result` is this
   function's table half, and the restore's readability check stays.
3. **Where the read runs.** As the departed tree's does now: on the
   request's task, outside `shared`, under the table's own lock, one row
   by its key. Never under `shared`.
4. **No write over a stored outcome.** `upsert` replaces the whole row,
   so a write of an entry whose outcome is on disk would erase it.
   Nothing of a job changes after its end, and no path writes a finished
   entry again (Find first shows each): `persist` of such an entry
   writes nothing and reports landed, behind a `debug_assert!`.
5. **The restore.** A finished child loaded with its open parent
   (`load_open`) keeps no outcome once judged readable: it was read from
   its row, so it is on disk by construction.
6. **The tests.** The new property is a door scenario (C158) in
   `parents.rs`, beside the apply's fan-out. The failed write and the
   restore join existing tests (C153).

## Find first
- `git grep -n 'outcome()' -- crates/acquisition-daemon/src`: every
  reader of an entry's outcome, tests included.
- `git grep -n 'persist(' -- crates/acquisition-daemon/src/daemon`:
  every write, each shown to touch only an open entry or `end`'s.
- `git grep -n 'from_row\|stored_result\|stored_outcome' --
  crates/acquisition-daemon/src`: the row readers.
- `git grep -n 'Server::Account\|await_behind_own_holds' --
  crates/acquisition-daemon/src/daemon/tests`: the door's fixtures that
  hold a send until the scenario releases it.
- `git grep -n 'ACQ_MOCK_WINDOW_DIVISOR' --
  crates/acquisition-daemon/src/mockggg.rs` and `git grep -n '"dump"' --
  crates/acquisition-daemon/src/mock-items.json`: what the run script
  rests on still stands.

## The measurement
- **Tolerance, named before the first run:** the 3,000 run's peak is
  at most the same session's control peak plus 10,000 kB. One kept copy
  of each body's text alone is 3,000 times the 13,384 bytes the audit's
  `memory/3000.json` gives, about 39,000 kB, so any kept body fails it,
  while up to about 3 kB a finished job passes.
- **Runs:** ask the session that launched you for the machine first
  (C185); nothing else builds or runs until the last run ends. Then
  `cargo build --workspace --release` and the audit's four commands,
  one after another, each world a new folder under your scratch.
- **Where:** `audits/apply-memory-2026-12/memory/<children>.tsv` and
  `.json`, as the audit names them (the world's `joined.tsv` and
  `report.json`, the scratch path in `world` dropped), and a README
  there: the commands, the commit built, and the table in the issue's
  columns beside the issue's figures.

## Done when
- `Daemon::end` lets a finished job's outcome go under decision 1's
  three conditions alone, and the Find first's first command, run on
  the commit, shows no reader of an entry's outcome but the one reader.
- `Request::Result`, the login's wait on its profile job and the
  harness's `held` answer through that reader.
- In `parents.rs`, through the door: an apply of two stash children,
  the second's send held at the server; while the apply runs, the
  first child's `Result` is its success with the tab's body, and it
  equals that child's `Result` after the apply ends.
- `a_job_concluded_after_a_failed_queue_write_stays_in_memory`
  (`queue.rs`) also reads the job's result through the request handler,
  whole; `restore_drops_probes_and_finishes_a_parent_whose_children_are_done`
  also reads a restored finished child's result.
- The four runs' samples, README and table are committed as above; the
  3,000 run's peak is within the tolerance; the commit message carries
  the table.
- The commit names, per test removed, what now holds its property.
- The gate is green on the step's tree.

## Not in scope
- The parsed body's factor of eight, and giving memory back to the
  system after an apply: #461's two leftovers.
- A parent's held result while its children run (`deferred`): a deep
  tab's body stays until its substashes end.
- The restore's read: `load_open` returns an open tree's finished
  children with their outcomes in one vector (`jobs.rs`), a peak at
  start; the report says whether it wants an issue.
- The table read on a blocking thread, or a narrower read than `get`.
- The scans over every job in `conclude` and `maybe_finish_parent`.
- A smaller daemon by giving up what it holds: declined in
  `decisions/daemon.md`, "Not doing".

## Rules
`TEMPLATE.md`. Also: every `acq` you run is in a mock world under your
scratch (the run script makes its own); the measurement only as above;
do not push and do not close an issue.

## Report
`TEMPLATE.md`.
