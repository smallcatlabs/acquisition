Reviewer: a Fable subagent, of the session's own model family, on the owner's word (#548), not Codex.

# lanes-3a design review: the shape under the three rounds' faults

Read-only review at `fcf5730a6`. No file changed, nothing run but `git`, `grep` and `tools/bothy.py show`. Paths are under `/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-daemon/src/`. Each claim is labelled **read** (from the code), **inferred**, or **guess**.

**Verdict.** The build is sound as it stands: I found no path to a second request for one job, and no new invariant-level fault. The three faults do share one cause, though, and the round-3 fix leaves it in place. One small change inside 3a removes the worst consequence whatever the pick does; the real reframing belongs to 3b.

## 1. The core issues

### The root: a job is bound to a task before its wait, and re-bound to its send after it

Design rule 5 says "a lane waits, takes its waiting job of the highest priority and reads the account's token; the job's row is written running, then its send starts." The build inverts the order. The dispatcher chooses a job at the pick, and the job's task then waits for seconds to minutes. At each try the step re-checks everything the pick decided.

So a Waiting job is in two sets at once (**read**):
- **Candidates:** `queue_order()`, every Waiting job (`daemon.rs:886`).
- **Occupants:** `active_jobs`, the jobs with a task (`daemon.rs:858`).

Every fact chosen at the pick is carried across the wait. Each must then be kept current, re-read or re-checked:

| Fact | Carried at | Re-read or re-checked at |
| --- | --- | --- |
| The choice of job | the pick | `JobTurn::enter`'s order check, `dispatch.rs:125-141` |
| Its lane | the pick, `dispatch.rs:201-206` and `:227` | the turn, `dispatch.rs:126` and `:135` |
| Its token | `kinds.rs:475`, before `api_get` | `SessionBearer::token`, `kinds.rs:152-163` |
| That it has a task | `dispatch.rs:232` | `dispatch.rs:227` |

Rounds 2 and 3 are both this. Round 1 is the same instant seen from the choke point's side.

### Pattern A: the lane's name is the limiter's fact, read by the daemon one lock at a time and compared as strings

- **Where (read).** `ChokePoint::serial_key` (`ratelimit/choke.rs:626-631`) takes and releases the limiter's lock per call and returns an owned `String`. `Daemon::serial_key` (`daemon/routes.rs:117`) wraps it. Its callers compare results from separate acquisitions: the pick (`dispatch.rs:205`, `:227`), the turn (`dispatch.rs:126`, `:135`) and the quote (`daemon/quote.rs:55`, `:77`). `observe` (`choke.rs:784`) renames a lane under the limiter's lock alone.
- **Three derivations (read).** The name is also derived three times: `Limiter::lane_of`, `Limiter::lane` (`ratelimit/limiter.rs:735`) and `ChokePoint::serial_key`.
- **Produced.** Round 2 (a stored key gone stale) and round 3 (two reads in one pick). The round-3 fix (`dispatch.rs:227`) guards the pick by id; it does not make the reads consistent.
- **Still standing (read; consequence inferred).** `JobTurn::enter` has round 3's shape exactly. It reads its own lane at `dispatch.rs:126`, then each job ahead at `:135`, each under its own limiter acquisition. The step then takes the limiter a further time at `choke.rs:678`. A report between those reads makes `ahead` wrong for one try.
  - A lower-priority job can send before a higher one at the moment two routes learn they share a policy.
  - Or a job is turned away once for nothing and re-picked.
  - It is bounded: one send out of order, no duplicate, no limit crossed, because `Limiter::admit` reads the true lane under its own lock. I would not hold 3a for it.
- **Same family, older than 3a (read).** "Who is ahead of me on my rate limit" is written four times with two different groupings.
  - By lane: the pick (first per lane), the turn (anyone ahead on the lane) and the quote.
  - By route: `waiting_etas` (`daemon.rs:941-985`).
  - So where two routes share a policy, a waiting job's ETA leaves out the other route's jobs ahead of it. 3a makes that ETA the job's whole visible wait.

### Pattern B: the Waiting-to-Running write is not the send's licence

- **Where (read).** `begin_in` answers `true` for a job already Running (`dispatch.rs:350-352`, "as at a second send of its own"). `JobTurn::enter` skips everything but `wanted` for a job that is not Waiting (`dispatch.rs:125`).
- **No legitimate caller (inferred from reading every caller; no test run).**
  - Each kind's arm calls `api_get` once (`kinds.rs:504`, `538`, `602`, `636`, `764`).
  - `exchange` re-enters only after a HEAD, with the job still Waiting (`choke.rs:817-828`).
  - The stale-bearer retry precedes any handoff (`kinds.rs:870-873`).
  - A 429 puts the job back to Waiting before any later send.
- **Produced.** This arm is the hole both "two GETs for one job" findings passed through. A second task's turn found the job Running, was told "nothing to write, go", and sent.
- **Still standing.** The hole is open. The only thing between a second task and a second GET is the pick's id check at `dispatch.rs:227`. I looked for another way to get a second task and found none (**read**):
  - The pick is the only spawner (`dispatch.rs:169`), and it extends `active_jobs` under the same lock (`:232`).
  - The 429 window (Waiting at `:294`, registration removed at `:238`) is covered by the id check.
  - So this is one check with nothing behind it, not a live fault.

### Pattern C: the job's facts at the step are read through two seams under two acquisitions of one lock

- **Where (read).** `start` reads the token at `choke.rs:667` through `Bearer::token`, which takes and releases `shared` (`kinds.rs:153`). It then calls `turn.enter()` at `choke.rs:677`, which takes `shared` again (`dispatch.rs:121`).
- **Still standing, older than 3a.** A 401 on another lane or a logout between the two leaves a send carrying a token the daemon already knows is dead. That costs one 401 and one failed job (C87). The window is narrow.
- **Live and new in size with 3a.** `SessionBearer::token` logs "carries the token a refresh installed while it waited" on every call once the session's token differs from the copy taken before the wait (`kinds.rs:156-161`).
  - 3a made the step's loop the job's whole wait, polled at most 1 s apart (`HALT_POLL`, `choke.rs:318`, `:717`).
  - So every task waiting across a refresh writes that line about once a second until it sends (**read**; that the wait used to sit outside this loop is taken from brief decision 4).
- **Accepted by review 3, sized here.** The token is checked for 5 s of life (`REFRESH_MARGIN`, `refresh.rs:20`) before a wait that can now last minutes, and the step's re-read checks no expiry. Each token expiry that falls inside a wait costs one 401 and one job until 3b (**inferred**).

### Round 1 (the log write after the handoff instant)

- **Cause.** `Entered` is an open trait whose value outlives the instant. What stands between the instant and the transport is whatever an implementor in another module does in `begin` or at drop.
- **Now (read).** After `choke.rs:697` come `hand_off`, the two unlocks, `carry`'s session stamp and `transport.send`, with no I/O and no await. I find no remaining fault here.
- **How it is held.** By a doc comment (`choke.rs:104-111`) and one test, not by structure.
- **Cost to note.** The row's write and its event's log line now run under `shared` and the limiter together (`dispatch.rs:355-359`). Every `observe` and every status read waits on them. This is as brief decision 2 chose.

## 2. Reframings

### R1. The row's Waiting-to-Running write is the one licence for a job's request

- **Owner:** the job's row, under `shared`, written in the step.
- **Change:** `JobTurn::enter` turns away a job that is not Waiting, as `SendError::Halted("its request has already left")`.
- **It must not be `Cancelled`.** That would conclude a Running job as cancelled while its real GET is out (`dispatch.rs:637`, then `:331-337`).
- **Deletes:** the already-Running arm of `begin_in` for the turn's path.
- **Effect:** "one request per job" becomes a property of the state machine under one lock. A fault in the pick can then cost a wasted task, never a second send.

### R2. Bind at the step: the dispatcher owns the step for jobs

This is the lane-owned wait the brief put out of scope, in the only form I think removes Pattern A.

- **Why not a loop per lane.** A loop keyed by lane has the rename problem worse: its own identity changes. A loop keyed by route is stable, but two loops then share a lane and need the same cross-route check.
- **The form that works.** One pass, under `shared` then the limiter, both held:
  1. Walk `queue_order()`.
  2. Read each job's lane from the one guard.
  3. Skip a lane with an occupant.
  4. For the first job of each free lane: read its token from `shared.auth`, call `admit` and the ladder, write the row, hand off.
  5. Spawn the task with the started send in hand.
- **Occupants and candidates become disjoint by state.** Occupants are Running jobs carrying a send through to their outcome row. Candidates are Waiting. A double pick is unrepresentable.
- **The pick and the turn's order check become one loop.** They are one rule written twice today.
- **The scheduling key and the lane.** After round 2 they are no longer one fact stored twice. What is held twice is occupancy:
  - the limiter's interval, handoff to answer;
  - the daemon's interval, pick to outcome row. This is the half of design rule 1 that says "the last job's outcome row is written", and only the pick holds it today.
  - Bound at the step, both intervals start at the same instant under both locks, and one contains the other.
- **`Turn`/`Entered` is a symptom.** It exists so a step owned by an async loop in the choke point can reach back for the daemon's lock. Split `start` where it is already synchronous (`choke.rs:676-713`) into a sync `step(route, request, begin)` and the loop over it.
  - A refresh and a login keep the loop with a plain predicate.
  - The dispatcher calls `step` while holding its own lock.
- **Deletes:**
  - `Turn`, `Entered`, `Unrecorded`, the blanket impl, `JobTurn` and `JobEntered`;
  - the Waiting half of `active_jobs` and `InFlight.held`;
  - `Exec::TurnedAway`, and `process`'s halves before the send;
  - `Bearer::token`, `SessionBearer.expected` and its log line;
  - the `retried` loop in `api_get`;
  - the per-task one-second poll under `shared`;
  - `ChokePoint::serial_key` as a locked string read.
- **A HEAD becomes its lane's literally:** a started send with no job bound.
- **Costs I can see (inferred; none built).**
  - `Started<'a>` borrows the choke point, the route and the bearer (`choke.rs:330-338`). It must own them to move into a spawned task.
  - Each kind's arm splits at its `api_get` into a part before the send (render, token) and a part after (parse, record).
  - The 429 re-queue must give its slot back under the same lock that puts it Waiting.
  - Kinds that send nothing keep a pick of their own.
- **What does not move.** The calls that hold invariants 1 to 3 (`admit`, the ladder's admit, `hand_off`, their order and their lock) stay as they are. Only the caller changes.

### R3. The smaller form of R2, if its plan finds a blocker

- Keep a task per job.
- `Entered` yields the token, read under the `shared` guard it already holds. `Bearer` shrinks to `rejected`.
- The step passes its own limiter guard's lane read to the order check.
- This closes Pattern C and the turn's half of Pattern A. It keeps the two sets and adds to the seam.

## 3. What to do now

One recommendation: close 3a with two small edits, and make R2 the shape of 3b.

**Inside 3a, before it closes**
1. **R1.** `JobTurn::enter` refuses a job that is not Waiting, with `Halted`. Pin it at the turn: a second turn for a Running job sends nothing.
2. **Delete the log line at `kinds.rs:156-161`.** It is the one new live fault I found, and 3b deletes `expected` anyway.
3. **Leave the turn's lane reads as they are.** They are bounded and benign, and R2 removes them. Name them in the close so the next review does not find them fresh.

**Into 3b's brief**
- 3b is R2, written plan-first as a core refactor. Rule 6 is the same instant as rule 5: "refreshed first, its job waiting" is the dispatcher skipping a lane whose best job's token is due and asking for the refresh.
- "A 401 clears only the token it was sent with" is already `reject_access_token`'s compare.
- The stale bearer's retry goes with `Bearer::token`.
- Built on the present seam, 3b would add a third callback to the choke point and a refresh wait inside `start`'s loop, both in the code R2 deletes.
- If the plan finds R2 blocked (the owned `Started` or the kinds' split), R3 is the fallback and still closes Pattern C.
- **Ordering:** no live run between 3a's close and 3b, since the token-expiry exposure above is open in that gap.

**Later, as issues**
- ETAs group by route where dispatch groups by lane (`daemon.rs:941`).
- The quote's two lane reads (`quote.rs:55`, `:77`).
- One derivation of a lane's name in place of three.
- The restore's "did it send" is re-derived from the kind's route (`queue.rs`, the `sent` arm). A row left Running by a build from before 3a fails once, at upgrade, in words that say its request had started. That is the safe direction.

## 4. What I did not read or could not verify

- **Nothing was built or run.** No tests, gate or breakers. R1's "no legitimate caller" comes from reading call sites, not from a failing or passing test. The tests that call `execute_inner` directly (`daemon/tests/dispatch.rs:404`, `sessions.rs:559`, `bearer.rs:552`) may lean on the already-Running arm.
- **The test side of the range.** I did not read the test diffs or `ratelimit/tests/spec.rs`.
- **Rulings.** I read C222, C223 and C225, not C25 or C133.
- **Files not read whole.** `limiter.rs` (only `admit`, `hand_off`, `lane`, `head_due`), `ladder.rs`, `rails.rs`, `auth.rs`, `entry.rs`; `cancel` in `queue.rs` only by grep. Whether the ladder's admit can be called and left without a handoff, other than by the ticket's drop, is unverified. R2 leans on it.
- **Lock order.** I checked it on the paths I read (`shared` then the limiter; `record_completed` releases the limiter before `bearer.rejected` takes `shared`). I did not check it exhaustively.
- **A guess:** how often a token expiry falls inside a wait depends on GGG's token lifetime, which I did not look up.
- **A limit of the claim, not a finding:** "the request's leaving" is the handoff to the transport. A cold connection's handshake sits between that and the wire, in the HTTP library.
