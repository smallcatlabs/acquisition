# apply-memory — a finished job's outcome leaves memory once its row is written

## Goal
Through one large refresh the daemon keeps every landed tab's body in
memory until the whole apply ends, and the allocator never gives that
memory back (#461). After this step a finished job's outcome stays in
memory only while its row is not written whole, and every reader of a
finished job's outcome, its tree running or gone, gets it the one way
a finished job of a departed tree already gets it: from the table.
Closes #461.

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
  tally); C144 (no success the daemon did not earn: a failure after
  the send keeps the fetched body); C47 (a row this daemon cannot read
  is refused by name, never "no job"); C165 (a result carries the
  job's times); C134 (a broken internal invariant ends the process);
  C158 (a daemon scenario crosses the frontend boundary only); C185 (a
  measurement runs alone); C153 and C154 (a finding joins an existing
  surface; a retired test names its holder).
- CI: as `TEMPLATE.md` says, read first.

## Decisions
1. **What leaves, and when.** The whole outcome of a finished job,
   never its body alone: a success's payload and a failure's kept body
   are one rule. It leaves in `Daemon::end`, under `shared`, just after
   `persist`, when the row's write landed and no queue write has failed
   this lifetime (`queue_failed()`, the guard `evict_tree` reads).
   Otherwise it stays, and memory answers for it. What stays of a
   finished job is its `JobInfo` and its cancel flag. `Entry`'s
   `Option<Outcome>` becomes a private type saying which: none yet,
   held in memory, or on disk.
2. **An outcome that does not serialize is a failed write.** `Entry::row`
   writes `Value::Null` for one today, and `persist` calls that landed.
   It becomes a failed queue write before `upsert`, on the sticky path,
   so nothing leaves and the tree is not evicted.
3. **One reader.** One `Daemon` function answers a finished job's
   outcome and times. Under `shared` it finds the job open, held (a
   clone), on disk, or not in memory; the lock released, it reads the
   table through `stored_result`, on the request's task and never under
   `shared`, as a departed tree's is read now. A job memory knows as finished whose
   row gives no outcome (a missing row, a SQL `NULL`) is refused as a
   row this daemon cannot read (C47), never `unknown_job`; an open job
   and an unknown id answer as today. `Request::Result`,
   `wait_job_terminal` and the harness's `held` call it, and no other
   code reads an entry's outcome.
4. **No write over a stored outcome, and no second end.** `upsert`
   replaces the whole row, so writing an entry whose outcome is on disk
   would erase it. Ending an ended job, or writing one, changes nothing:
   the first outcome and its row stand, and the log says so as an
   error. It is no panic: a queue row is the next lifetime's input, and
   no row may end the process (C47). The report lists each `.persist(`
   and `end` caller.
5. **The restore.** A finished child loaded with its open parent
   (`load_open`) keeps no outcome once judged readable: it is on disk
   by construction.
6. **The tests.** The new property is a door scenario (C158) in
   `parents.rs`; `hold_rows_server`'s `Server::own` shows a first stash
   reply that is a real body and a second GET held until released.
   `evict.rs`'s `an_evicted_tree_answers_from_the_table_as_memory_did`
   compares a child's whole `Result` before and after eviction: that
   comparison moves to the scenario, and its eviction and status checks
   stay.

## Find first
- `git grep -n 'outcome' -- crates/acquisition-daemon/src/daemon`:
  every reader of an entry's outcome, `Entry::row`'s field read and the
  tests included.
- `git grep -nF '.persist(' -- crates/acquisition-daemon/src` and
  `git grep -nF '.upsert(' -- crates`: every write and its entry.
- `git grep -n 'from_row\|stored_result\|stored_outcome' --
  crates/acquisition-daemon/src`: the row readers.
- `git grep -n 'hold_rows_server\|Server::own' --
  crates/acquisition-daemon/src`: the fixture decision 6 names.

## The measurement
- **Tolerance, named before the first run:** the 3,000 run's
  `vm_hwm_kb` (the kernel's high-water mark, in `report.json`) is at
  most the same session's control's plus 10,000 kB. One kept copy of
  each child's body text alone would cost 3,000 times
  `child_stash_bytes` (`jq .child_stash_bytes
  audits/simpler-daemon-2026-12/memory/3000.json`), several times that.
- **Runs:** ask the session that launched you for the machine first
  (C185); nothing else builds or runs until the last run ends. Then
  `cargo build --workspace --release` and the audit's four commands,
  one after another, each world a new folder under your scratch. A run
  counts only if its report shows the children and applies asked for
  and `every_child_succeeded` true.
- **Where:** `audits/apply-memory-2026-12/memory/`, the four files
  named as the audit names its own (the control is
  `1000-as-100-applies`), the scratch path in `world` dropped, and a
  README: the commands, the commit built, and a table in the issue's
  columns (sampled RSS, as the issue's) with `vm_hwm_kb` beside it and
  the issue's figures.

## Done when
- A finished job's outcome leaves memory under decision 1's conditions
  alone; the outcome's type is private to `entry.rs`, and the commit
  message names each function that reads it.
- An outcome that does not serialize fails the write, pinned in
  `queue.rs` beside the failed-write tests.
- In `parents.rs`, through the door: an apply of two stash children,
  the second's send held; while the apply runs the first child's
  `Result` is its success with the tab's body, and it equals that
  child's `Result` after the apply ends.
- `a_job_concluded_after_a_failed_queue_write_stays_in_memory` also
  reads the job's result through the request handler, whole. In
  `restore_drops_probes_and_finishes_a_parent_whose_children_are_done`
  the still-running parent gains a finished child with a payload of
  its own, whose result is read before that parent's open child is
  cancelled; the restore's code visibly drops the decoded outcome.
- A job known finished whose row gives no outcome is refused by
  decision 3's kind, pinned.
- The four runs' samples, README and table are committed; the 3,000
  run is within the tolerance; the commit message carries the table.
- Each test removed names what holds its property (C154).
- The gate is green on the step's tree.

## Not in scope
- Any change to the protocol or to the jobs table's schema: "on disk"
  is a resident entry's state alone.
- The parsed body's factor of eight, and giving memory back to the
  system after an apply: #461's two leftovers.
- A parent's held result while its children run (`deferred`).
- `load_open` returning an open tree's finished children with their
  outcomes in one vector, a peak at start; the report says whether it
  wants an issue.

## Rules
`TEMPLATE.md`. Also: every `acq` you run is in a mock world under your
scratch (the run script makes its own); the measurement only as above;
do not push and do not close an issue.

## Report
`TEMPLATE.md`.
