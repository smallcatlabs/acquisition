# lanes-3b — A job's request starts in one place, which reads its token as it starts

Builds the rest of #544: rule 6 of `lanes-design.md`, in the shape
the owner ruled on #550 (bind a job to its send at the step). C226
states it, `Unbuilt`; the reasons are
`roadmap/reviews/lanes-3a-fixes-fcf5730a6.md`.
Threat model: `lanes-2a.md`'s.

## Goal

The dispatcher's pass is the only place a job's request starts. A
waiting job has no task that could send for it, so nothing chosen
before a wait (its lane, its token, its turn) is carried across one.
A token with no more life than a send's deadline is refreshed first,
its job waiting, and a 401 clears only the token it was sent with.

## Inputs

- C226; C225 (running at the wire); C222 (a send's start); C223 (a
  route's opening); C87 (a rejected token is dead); C135 (the access
  token kept); C24 (a rejected refresh); C25 (a halt leaves jobs
  waiting); C26 (a 429's re-queue); C133 (the one exit); C134 (a
  fault's marker); C148 (landings); C160 (timers through the clock).
- `lanes-3a.md` and its close, `git log --grep='^Step: lanes-3a'`.
- CI: `gh run list --branch main --commit 61990cbcb34c37534d4b71564eddf12a7e8b9261`.

## Decisions

1. **`ChokePoint::step`, synchronous.** What `start` does between
   its token read and its `match step`: the halt, `Limiter::admit`,
   the ladder's admission, the caller's `begin`, the handoff, in
   that order under the limiter's lock. It takes the request and the
   token already read and answers go, busy, wait or halted. `start`
   stays for a refresh and a login as the loop over `step`, its turn
   a plain `Fn() -> bool`. Nothing in the step's order changes, but
   one answer: while a closure's trial is out the ladder answers
   that, not a second's wait (`ASK_AGAIN`), and the step answers
   busy, woken by `freed` at the trial's end.
2. **`Started` owns what it borrows**: the choke point by `Arc`
   (`Daemon.choke` becomes one), its route, its token, and is made
   only by `step`. **A pass ends at its first go**: the dispatcher
   drops its locks, calls the transport and polls that send once
   itself, then spawns the task with the polled send and passes
   again. No await, spawn or I/O stands between a handoff and the
   transport's first poll (invariant 1; the spacing allows no second
   go in one pass anyway).
3. **`Daemon::pass` replaces `pick_runnable`.** Under `shared`, then
   one limiter guard for the whole pass: walk `queue_order()`; read
   each job's lane from that guard; skip a lane a job with a task is
   on; for the first waiting job of each other lane:
   - a kind that sends nothing begins and is spawned, as now;
   - a job whose token is absent or has no more than
     `REQUEST_TIMEOUT` of life asks for its account's refresh: a
     task it holds calls `valid_access_token`, unchanged, and wakes
     the dispatcher; a refusal that is no halt fails the job as now;
   - otherwise `step`: go writes the row running (`begin_in`) and
     spawns the job's task holding the `Started`; busy or wait
     skips the lane; a halt ends the pass for jobs that send.
   The lock order stays `shared`, then the limiter. Each job's work
   in the pass runs under `RUNNING_JOB.sync_scope`, so a panic there
   writes C134's marker as one in its task does.
4. **A route's opening HEAD keeps its job.** Where the step hands
   off a HEAD, no row is written and the job stays waiting, with a
   task that carries the HEAD: a block or a 401 on it fails that job
   (C223, C129), any other answer wakes the dispatcher.
5. **The dispatcher waits on three things**: `work`, the choke
   point's `freed`, and the shortest wait a lane answered in the
   pass, slept on the daemon's clock (C160). No task polls.
6. **A kind's arm splits at its send.** The pass renders the URL and
   reads the token (`render_then_authenticate` without its await);
   the task carries the send, classifies, parses and records.
   `api_get` is one call with no loop.
7. **The margin is the deadline.** `REFRESH_MARGIN` goes;
   `valid_access_token` and the pass ask one function whether a
   token outlives `REQUEST_TIMEOUT`. A refresh that grants a token
   with no more life than that fails the job that asked, in words
   that give the life granted and the deadline: no allowance, no
   state, no loop. The mock's token lives 600 s.
8. **What goes**: `Turn`, `Entered`, `Unrecorded`, `JobTurn`,
   `JobEntered`, `ALWAYS` as a trait object; `Exec::TurnedAway` and
   `ApiError::Halted` where no task waits; `Bearer::token`,
   `SessionBearer.expected`, its log line and its exclusion in
   `.cargo/mutants.toml` (with the breaker case that reads it);
   `SendError::StaleBearer` and the retry in `api_get`; `HALT_POLL`
   for a job; the dispatcher's use of `serial_key` (the quote keeps
   `ChokePoint::serial_key` until #549); the id check in the pick.
9. **What stays**: `admit`, the ladder, `hand_off`,
   `record_completed` and their order; the refresh's single flight
   and its landing; `reject_access_token`'s compare, which is the
   401 rule; the restore; C134's marker (`RUNNING_JOB` scopes the
   job's task); the wire and every word a frontend prints.
10. **The registry, in the build's first commit**: C87 loses its
    retry sentence; C135's margin is a send's deadline; C225's
    mechanism names the pass; C226 loses `Unbuilt` at the close.
11. **The fallback.** If a blocker below holds, stop and report
    before building the smaller form (a task per job, its turn
    yielding the token under the lock it holds).

## Find first

- `python3 -I tools/bothy.py pack --path crates/acquisition-daemon/src/ratelimit/choke.rs crates/acquisition-daemon/src/daemon/dispatch.rs crates/acquisition-daemon/src/daemon/kinds.rs crates/acquisition-daemon/src/daemon/refresh.rs crates/acquisition-daemon/src/daemon/tests/dispatch.rs`.
- Blockers, each answered in the report before code: a ticket taken
  and left without a handoff (`ladder.rs`, `Ticket`'s drop); the
  lock order of a refresh's landing against `shared` then the
  limiter (`refresh.rs`, `finish_refresh`); every borrow in
  `Started` and `carry`; what reads the mock's 60 s
  (`git grep -n 'ACCESS_TOKEN_TTL\|expires_in' -- crates`).
- Callers, to read: `git grep -nwE 'Turn|Entered|ALWAYS|StaleBearer|serial_key|pick_runnable|REFRESH_MARGIN|execute_inner|TurnedAway|HALT_POLL|ASK_AGAIN' -- crates/acquisition-daemon/src`
  (`server.rs`'s own `Turn` is another thing and stays).
- Retirement, to print nothing at the close: `git grep -nE 'dyn Turn|trait (Turn|Entered)|JobTurn|JobEntered|Unrecorded|fn token\(|expected:|StaleBearer|TurnedAway|REFRESH_MARGIN|HALT_POLL' -- crates/acquisition-daemon/src`.
- Tests that read a waiting job's task, the log's "turned away" or
  a second GET after a 401:
  `git grep -nE 'turned away|active_jobs|picked_fixture|twice; giving up|carries the token' -- crates`.
- Words: `git grep -niE 'margin|stale|turned away' -- README.md CLI-REFERENCE.md MCP-REFERENCE.md TESTING-NOTES.md GLOSSARY.md crates/acquisition-cli/src crates/acquisition-mcp/src 'crates/*/tests/goldens'`.
- `grep -nE 'kinds|choke|dispatch' .cargo/mutants.toml tools/arch-check-breakers.sh tools/arch-check.sh`.

## Done when

- C226 loses `Unbuilt`, pinned by `c226_` tests; the registry reads
  as decision 10 says; the
  retirement grep prints nothing.
- At the door: a job whose token has 60 s of life or less sends its
  account's refresh before its GET and reads waiting through it; a
  token that expires while its job waits out a full window costs no
  401, the journal `POST` then `GET`; a refresh granting 60 s or
  less fails its job in decision 7's words, one `POST` in the
  journal and no GET.
- Through the dispatcher, a transport whose send is slow to be
  polled: the next lane's send reaches the transport 200 ms after
  the first reached it, not after its journal `start` alone.
- A panic in a job's work in the pass leaves the marker naming it.
- A 401 clears the token it was sent with and fails its job, and a
  token a refresh installed meanwhile stands; the journal holds no
  second GET for that job.
- Every `c225_` test passes with its assertions unchanged, but
  `c225_a_turn_for_a_job_already_running_sends_nothing`, retired
  with its line: a waiting job has no task, held by the pass.
- A pass with a report landing between two of its reads is not
  writable: the lanes are read from one guard, and a test reads the
  pick twice over a renamed lane as 3a's does.
- A waiting job costs no wake: with one job behind a 60 s window,
  and with one behind another lane's held trial, the clock's
  sleepers are at most one and no log line is written till it sends.
- Each regenerated golden's diff is read; the commit says which.
- The gate is green; `tools/arch-check-breakers.sh` passes.

## Not in scope

- C164's second read: #546. ETAs by lane and the quote's reads: #549.
- The refresh's flight, its owner and its landing; C24.
- A lane's sends on file (#507); a live run (after #546).

## Rules

`TEMPLATE.md`; `tools/arch-check-breakers.sh` before the push; a
one-screen note to the launcher before code if a decision here
cannot hold as written.

## Report

`TEMPLATE.md`.
