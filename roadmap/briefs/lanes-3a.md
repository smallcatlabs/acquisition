# lanes-3a — A job is running only as its own send starts, and a crash is an answer of nothing

Builds the first part of #544: rule 5 of `lanes-design.md`. C225
(running at the wire) states it, `Unbuilt`. Step 3 is two builds:
3b is rule 6 (the token at send), briefed from the tree this one
leaves. #546 is built after both, at the seam decision 1 makes.
Threat model: `lanes-2a.md`'s.

## Goal

A job that sends is waiting until its own request is handed to the
transport, so every wait before it (its token, its lane, a closure,
its route's HEAD) is one wait, with one way out and no undo. A row found running at a start fails, so no request GGG may
have answered is sent twice.

## Inputs

- `lanes-design.md`, rule 5 and its "Decisions"; C225; C222 (a
  send's start); C217 (the closures' file); C223 (a route's opening);
  C25 (a halt leaves jobs waiting); C26 (a 429's re-queue); C133 (the
  one exit); C134 (a fault's marker); C6 (the queue persists); C165
  (a job's times); C129 (a block fails its job).
- `audits/lanes-2026-12/README.md`, "What each event costs": the
  rows for a crash with a send on the wire, inside a send's start and
  at every start. Its model spends no job on a crash at a HEAD.
- CI on `01b35618a`: Gate (Windows) 48982782588 `success`; Gate
  (Linux) 48982782671, in progress.

## Decisions

1. **One turn, taken at the step.** The choke point's `Wanted`
   predicate becomes a `Turn`: one method, called at each try of
   `ChokePoint::start` after the token is read, that is given the
   step as a closure. The step is synchronous, so a job's turn runs
   it under the daemon's `shared` lock, which is the order every
   other path takes (`shared`, then the limiter). Under that one
   lock it refuses a job that has ended (a cancel ends a waiting job
   at once) or that a waiting job of its lane outranks; runs the
   step; and where the step handed off the job's own request, writes
   the row running and emits it after the lock. A send that is no
   job's (a login's, a refresh's) takes a turn that only asks whether
   it is still wanted. #546's read is made by this turn's caller.
2. **The order is the file, the handoff, the row, the transport**,
   with no `.await` between the step and the transport, so no answer
   enters. The handoff before the row differs from the design's
   order only in a crash between them, which then costs nothing: the
   row still says waiting.
3. **A HEAD is its lane's, never its job's.** The row is not written
   for a route's opening HEAD: the job is waiting through it, with
   its ETA, and a cancel then ends it at once while the HEAD's answer
   is recorded as any send's. This reverses 2c's decision 5 and is
   what the audit's model checked. A block or a 401 on the HEAD
   fails the job from waiting.
4. **The dispatcher's own wait goes.** `process` neither paces nor
   writes the row for a kind with a route: the step's loop is the
   wait. `ChokePoint::check`, `Entry::park`, `Exec::Parked` and the
   outranked loop go; a halt, an exit or a lost turn returns with the
   job as it was. A kind that never sends (`apply`, `sleep`) is
   written running at its pick, as now, and `whoami` once it holds
   its token, by the same one function the turn calls.
5. **A row that cannot be written starts no send.** The started send
   is dropped as an answer of nothing and the queue's failure is
   sticky, as now (C6). `Entry::revert_start` stays for this alone.
6. **The restore, one arm.** A row found running whose kind has a
   route fails as interrupted, in words that say its request may
   have reached GGG, is never sent again, and that a new plan asks
   for it. The excused route's arm joins it. A cancel asked of it,
   a parent holding a result and a parent mid fan-out keep their
   arms; a kind with no route runs again.
7. **C134's marker stays**, against the design's "what goes". The
   crash rule fails a job whose send had started. The marker fails a
   job that breaks the daemon before its send, which would otherwise
   be picked and break it at every start, with no verb able to reach
   it. Its arm is unchanged.
8. **The registry, in the build's first commit.** C25 and C133 say a
   job before its send is waiting and a cut send's row fails (C225);
   C223 says its job waits through the HEAD; C165's start is the
   job's first own send. C225 loses `Unbuilt` at the close.

## Accepted, not built

- **A crash between a HEAD's block and its job's failure** leaves
  the row waiting, and the job goes again as the closure's trial.
  It costs GGG nothing: the closure is on file first (C217), and
  some send is its trial. #544's line on this is answered here.
- **A drain's cut** (C133) fails its job at the next start.

## Find first

- `python3 -I tools/bothy.py pack --path crates/acquisition-daemon/src/ratelimit/choke.rs crates/acquisition-daemon/src/daemon/dispatch.rs crates/acquisition-daemon/src/daemon/kinds.rs crates/acquisition-daemon/src/daemon/queue.rs crates/acquisition-daemon/src/daemon/entry.rs crates/acquisition-daemon/src/daemon/tests/dispatch.rs crates/acquisition-daemon/src/daemon/tests/rails.rs crates/acquisition-daemon/src/daemon/tests/exit.rs`.
- Retirement: `git grep -nwE 'Wanted|ALWAYS_WANTED|Parked|park|requeue|not_replayed' -- 'crates/*.rs'` and
  `git grep -nE 'choke\.check\(|fn check\(' -- crates/acquisition-daemon/src`.
- A lock taken below the step: `git grep -nE 'shared\.lock|\.cancel_asked|\.cancelled\(' -- crates/acquisition-daemon/src/ratelimit crates/acquisition-daemon/src/ladder.rs crates/acquisition-daemon/src/rails.rs crates/acquisition-daemon/src/news.rs`, and each `Bearer` method's call site in `choke.rs` against the limiter's guard.
- Every caller of a turn: `git grep -nE 'wanted|ALWAYS_WANTED' -- crates/acquisition-daemon/src`.
- Tests that read a job's state before its send:
  `git grep -nE 'Running|"running"|not replayed|re-queued from running' -- crates/acquisition-daemon/src/daemon/tests crates/*/tests`.
- Words: `git grep -niE 'running|replay' -- README.md CLI-REFERENCE.md MCP-REFERENCE.md TESTING-NOTES.md GLOSSARY.md crates/acquisition-cli/src crates/acquisition-mcp/src crates/acquisition-window/src`; goldens the same under `crates/*/tests/goldens`.
- `grep -nE 'dispatch|queue\.rs|choke' .cargo/mutants.toml tools/arch-check-breakers.sh`.

## Done when

- C225 loses `Unbuilt`, pinned by `c225_` tests; the registry reads
  as decision 8 says; the retirement greps print nothing in
  production code but `requeue` at the no-route arm.
- At the door, on a scripted transport, a job a row: through a full
  window, a closure, the spacing and its route's HEAD the job reads
  waiting with an ETA, and running from its GET's handoff; a cancel
  in each of those waits ends it cancelled with no GET, the HEAD's
  answer recorded; a halt and the exit in each leave its row waiting
  on disk, its retries as they were; a job of higher priority
  submitted during the wait is sent first; a 429 re-queues as now.
- A row that cannot be written: the transport sees no request.
- The restore: a running row of each kind with a route, an excused
  route's too, ends failed as interrupted, and its lifetime's
  journal holds no send for it; a running `sleep` runs again; a row
  left waiting by a kill during its HEAD is sent, HEAD first.
- Through `acq`: a kill of the daemon with a GET held, then a start,
  shows the job failed in decision 6's words, by a golden.
- Each regenerated golden's diff is read, and the commit says which
  changed and why.
- The gate is green; `tools/arch-check-breakers.sh` passes.

## Not in scope

- Rule 6, C87 and the stale bearer's retry: 3b.
- C164's second read: #546.
- C134's marker; a lane's sends on file (#507).
- A lane-owned loop in place of a task per picked job: the turn
  gives its properties.
- A job that sends nothing: its states stand.
- A live run: after #546.

## Rules

`TEMPLATE.md`. Run `tools/arch-check-breakers.sh` before the push.

## Report

`TEMPLATE.md`.
