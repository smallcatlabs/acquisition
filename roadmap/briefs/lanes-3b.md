# lanes-3b — A job's request starts in one place, which reads its token as it starts

Builds the rest of #544: rule 6 of `lanes-design.md`, as the owner
ruled on #550 (bind a job to its send at the step). C226 states it,
`Unbuilt`; why: `roadmap/reviews/lanes-3a-fixes-fcf5730a6.md`.
Threat model: `lanes-2a.md`'s.

## Goal

The dispatcher's pass is the only place a job's request starts. A
waiting job has no task that could send for it, so nothing chosen
before a wait is carried across one. A token with no more life than
a send's deadline is refreshed first, its job waiting.

## Inputs

- C226; C225 (running at the wire); C222 (a send's start); C223 (a
  route's opening); C87 (a rejected token is dead); C135 (the access
  token kept); C24 (a rejected refresh); C25 (a halt); C26 (a 429's
  re-queue); C133 (the one exit); C134 (a fault's marker); C160
  (timers through the clock).
- `lanes-3a.md` and its close, `git log --grep='^Step: lanes-3a'`.
- CI: `gh run list --branch main --commit 61990cbcb34c37534d4b71564eddf12a7e8b9261`.

## Decisions

1. **`ChokePoint::step`, synchronous.** What `start` does between
   its token read and its `match step`, in that order under the
   limiter's lock. It takes the request and the token already read
   and answers go, busy, wait or halted. `start` stays for a refresh
   and a login as the loop over `step`, its turn a plain
   `Fn() -> bool`. One answer changes: while a closure's trial is
   out the ladder says so, not a second's wait (`ASK_AGAIN`), and
   the step answers busy, woken by `freed` at the trial's end.
2. **`Started` owns what it borrows**: the choke point by `Arc`
   (`Daemon.choke` becomes one), its route, its token, and is made
   only by `step`. **A pass ends at its first go**: the dispatcher
   drops its locks, calls the transport and polls that send once
   itself, then spawns the task with the polled send and passes
   again. No await, spawn or I/O stands between a handoff and the
   transport's first poll (invariant 1).
3. **`Daemon::pass` replaces `pick_runnable`.** Under `shared`, then
   one limiter guard for the whole pass: walk `queue_order()`; read
   each job's lane from that guard; skip a lane a job with a task is
   on; for the first waiting job of each other lane:
   - a kind that sends nothing begins and is spawned, as now;
   - a job whose token is absent or due (decision 7) asks for its
     account's refresh: a task it holds calls `valid_access_token`
     and wakes the dispatcher; a refusal that is no halt fails the
     job as now;
   - otherwise `step`: go writes the row running (`begin_in`) and
     spawns the job's task holding the `Started`; busy or wait
     skips the lane; a halt ends the pass for jobs that send.
   Each job's work in the pass runs under
   `RUNNING_JOB.sync_scope`, so a panic there writes C134's marker.
4. **A route's opening HEAD keeps its job.** Where the step hands
   off a HEAD, no row is written and the job stays waiting, with a
   task that carries the HEAD: a block or a 401 on it fails that job
   (C223, C129), any other answer wakes the dispatcher.
5. **The dispatcher waits on three things**: `work`, `freed`, and
   the shortest wait a lane answered, slept on the daemon's clock
   (C160). No task polls.
6. **A kind's arm splits at its send.** The pass renders the URL and
   reads the token; the task carries the send, classifies, parses
   and records. `api_get` is one call with no loop.
7. **The margin is the deadline.** `REFRESH_MARGIN` goes;
   `valid_access_token` and the pass ask one function whether a
   token outlives `REQUEST_TIMEOUT`. A refresh that grants a token
   with no more life than that fails the job that asked, in words
   that give both numbers: no loop. The mock's token lives 600 s.
8. **What goes**: `Turn`, `Entered`, `Unrecorded`, `JobTurn`,
   `JobEntered`, `ALWAYS` as a trait object; `Exec::TurnedAway` and
   `ApiError::Halted` where no task waits; `Bearer::token`,
   `SessionBearer.expected`, its log line and its exclusion in
   `.cargo/mutants.toml` (with the breaker case that reads it);
   `SendError::StaleBearer` and the retry in `api_get`; `HALT_POLL`
   for a job; the id check in the pick. The quote keeps
   `ChokePoint::serial_key` until #549.
9. **What stays**: `admit`, `hand_off`, `record_completed` and
   their order; the refresh's flight and its landing;
   `reject_access_token`'s compare, which is the 401 rule; the
   restore; the wire and every word a frontend prints.
10. **The registry, in the build's first commit**: C87 loses its
    retry sentence; C135's margin is a send's deadline; C225's
    mechanism names the pass; C226 loses `Unbuilt` at the close.
11. **The fallback.** If a blocker below holds, stop and report
    before building anything smaller.

## Find first

- `python3 -I tools/bothy.py pack --path crates/acquisition-daemon/src/ratelimit/choke.rs crates/acquisition-daemon/src/daemon/dispatch.rs crates/acquisition-daemon/src/daemon/kinds.rs crates/acquisition-daemon/src/daemon/refresh.rs crates/acquisition-daemon/src/daemon/tests/dispatch.rs`.
- Blockers, answered before code: a ticket left without a handoff
  (`ladder.rs`, `Ticket`'s drop); a refresh's landing against the
  lock order (`refresh.rs`, `finish_refresh`); every borrow in
  `Started` and `carry`; what reads the mock's 60 s
  (`git grep -n 'ACCESS_TOKEN_TTL\|expires_in' -- crates`).
- Callers, to read: `git grep -nwE 'Turn|Entered|ALWAYS|StaleBearer|serial_key|pick_runnable|REFRESH_MARGIN|execute_inner|TurnedAway|HALT_POLL|ASK_AGAIN' -- crates/acquisition-daemon/src`
  (`server.rs`'s own `Turn` is another thing and stays).
- Retirement, to print nothing at the close: `git grep -nE 'dyn Turn|trait (Turn|Entered)|JobTurn|JobEntered|Unrecorded|fn token\(|expected:|StaleBearer|TurnedAway|REFRESH_MARGIN|HALT_POLL' -- crates/acquisition-daemon/src`.
- Tests to change:
  `git grep -nE 'turned away|active_jobs|picked_fixture|twice; giving up|carries the token' -- crates`.
- Words: `git grep -niE 'margin|stale|turned away' -- '*.md' crates/acquisition-cli/src crates/acquisition-mcp/src 'crates/*/tests/goldens'`.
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
- A waiting job costs no wake: with one job behind a 60 s window,
  and with one behind another lane's held trial, the clock's
  sleepers are at most one and no log line is written till it sends.
- Each regenerated golden's diff is read; the commit says which.
- The gate is green; `tools/arch-check-breakers.sh` passes.

## Not in scope

- C164's second read: #546. ETAs by lane and the quote's reads: #549.
- The refresh's flight and its landing; C24; #507; a live run.

## Rules

`TEMPLATE.md`; `tools/arch-check-breakers.sh` before the push; a
note to the launcher before code if a decision cannot hold.

## Report

`TEMPLATE.md`.
