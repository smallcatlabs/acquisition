# lanes-design — The sending rules as lanes, one spacing and one ladder

The design the owner's review of 2026-12-08 reached, revised on
2026-12-09 for what step 0 found (`audits/lanes-2026-12/`: the checked
model in `tla/`, the search and the journals' replay in `rust/`) and
for his ruling on pacing after N62's run. What `decisions/daemon.md`'s
"Not doing" keeps, it keeps.

## Goal

One function says when a send may start: the latest of its lane's
count, the spacing and the closures in force. A job that sends is
running only as its send starts. Nothing else stops, parks or turns
back a send, so no stop needs an undo or a person.

## Inputs

- Ruled by the owner, 2026-12-08, his words:
  1. "A report replaces the lane's count, up or down, and the lane
     adds every send it has dispatched since the request that
     produced that report." Invariant 2 stands as written.
  2. Invariant 3's amendment, "accepted": no person clears a block.
     Its lengths: "starting the progressive backoff at retry-after,
     and then doubling several times before exiting, with a floor of
     retry-after + a constant like 60s".
  3. "The HEAD becomes the lane's private opening step." "A failed
     HEAD does not close the lane. It opens anyway, and the first GET
     teaches it." Routes that take no free HEAD "are a flag in the
     route table".
  4. "yes, a 200 ms spacing", in place of the cap of two.
  5. A 5xx, Cloudflare's too, joins its lane's run of failed answers,
     and the halt for an unreachable origin goes: "yes, the first".
  6. A closure file that cannot be read is logged and read as empty:
     no start is refused and no offline reset exists: "the first".
  7. "i agree to retire the tripwire." The send ceiling stays, in
     memory; a live run's driver stops at the first 429 or block in
     its journal.
  8. No verb ends a closure: "let's go with none".
  9. The safety property is bounded and corrects itself, in place of
     "never": each named event (a crash, a restart, an unreadable
     file, a counter not yet known as shared, another client) costs
     a stated number of requests, the next answer corrects the
     daemon, and none repeats without bound: "yes, go ahead". No
     hold follows a crash; no lane state is on disk.
  10. 2026-12-09, after the run that showed GGG never counts a hit
     for longer than its window's period (N62): a window a report
     shows full is full until one period after that report, in place
     of the padding by a bucket and a second. Put to him as "when GGG
     reports a window full, wait one period from that report", beside
     today's padding and an arithmetic of buckets that needs the
     clock to agree with GGG's: "i agree with the middle rule". No
     fall back to the padding is built: a 429 is in the journal, and
     `tools/bucket-probe.py` asks GGG again (the live-run skill).
- Held: invariants 4 and 5; C24 (a rejected grant is dead); C26
  (which 429 is sent again); C32 (declared route knowledge); C128,
  C130, C205, C169; `Verdict::of` (what a block is).
- Evidence: `grep -n -i 'tripwire\|429' RUN-LEDGER.md`; N2, N4, N48;
  N62 and its row, `grep -n 'bucket probe' RUN-LEDGER.md`.
- Issues: #373, #346, #207, #66, #504.
- CI: `gh run list --branch main --workflow "Gate (Linux)" --limit
  1`, and the same for `Gate (Windows)`.

## The rules

1. **A lane** is one policy counter: an account's where every rule of
   the policy is the account's, shared otherwise (`policy_state_key`,
   C18's key). A send starts on a lane only when none of the lane's is
   unanswered and the last job it sent has its outcome row written.
   For each window the lane holds the last report's count, the time
   that report came, and the sends started since: every send started
   after that report's request, and any not yet answered when that
   request started. A window at its limit by that sum is full until
   one period and 100 ms after the report came, and after that only
   the sends still unanswered count. A send that ends with no usable
   report stays in the sum and moves that time to its own end. A
   report from a request that started before the held report's is
   dropped. The lane keeps no history of its own hits, no bucket size
   and no clock but its own (N62: no hit is counted for longer than
   its period, and every hit a report counts had arrived when the
   report came). A route sends on a lane of its own until a report
   names its policy, then on that policy's lane; routes not yet known
   to share a counter may overlap. A lane no report has reached waits
   60 s after a GET or a POST that brought none, a declared
   policyless route aside.
2. **The opening step.** A route's first send in a lifetime is one
   HEAD on its lane, unless the route table flags it (profile,
   league, the token endpoint). A report teaches the lane and opens
   the route, a 429's too: rule 4 closes the lane, and the waiting
   job's GET is its trial. After a block (rule 4) or a 401 (rule 6)
   the route stays unopened. Any other answer, or none, opens it. The
   HEAD is marked before it starts, as a trial is (rule 4).
3. **The spacing.** No two sends start within 200 ms of each other,
   whatever their method or route.
4. **The ladder.** A closure has a scope (one lane, or every lane),
   an end and a rung. A lane's closure names the routes on the lane
   as it is written, and a route's send needs every closure that
   names it, and every closure of every lane, open. Its first length is the answer's `Retry-After`,
   zero where none is usable, plus 60 s. When it ends one send goes,
   the trial, and nothing else of its scope until that is answered.
   Only the trial's answer changes a closure. The same answer closes
   it again for the longer of that answer's own first length and
   twice the last, the doubling capped at one hour. The answer the
   table names ends it. Any other, or none, closes it again at its
   rung. At the cap, the work it holds no longer keeps the daemon
   up (C3, the idle exit), and the next lifetime sends the trial.

   One file holds the closures, each lane's run of failed answers
   and a mark for each trial or opening HEAD about to start. A change
   to it is on disk and synced, the file and its directory, before
   the job's row that follows it and before any later send starts.
   The check of the closures, the row written running and the send's
   start are one step, which no closure's arrival divides. An end is
   a time of the wall clock, and one further off than the cap is read
   as the cap from now.

   | Answer | Scope | Ended by |
   | --- | --- | --- |
   | a block (C129's verdict) | every lane | any answer of GGG's own |
   | a 429 of GGG's | its lane | a 2xx |
   | five in a row: a 5xx, a 4xx of GGG's but 401 and 429, or no answer | its lane | a 2xx |

   A job's fate is apart: a block's fails and is never sent again
   (invariant 3), a 429's is sent again where C26 says, and each of
   a run fails.
5. **Running at the wire.** For a job that sends, a lane waits, takes
   its waiting job of the highest priority and reads the account's
   token; the job's row is written running, then its send starts. A
   cancel before that write ends the job cancelled. A stop or a
   closure leaves it waiting, its place and its re-sends unspent
   (C25, with nothing to undo).

   **A crash is an answer of nothing.** What was on the wire at a
   crash is on disk: a row written running, or a mark. At the next
   start a row found running fails as interrupted and is never sent
   again, on every route; each such row and each mark is a send that
   brought no answer, which joins its lane's run; and a marked
   trial's closure stands again at its rung, from that start.
6. **The token at send.** A token with no more life left than a
   send's deadline is refreshed before the send. A 401 clears the
   token it was sent with, never a newer one, and fails its job (C87,
   without the second send). A rejected refresh is C24's.
7. **A body stands.** A 2xx whose rate-limit headers cannot be used
   keeps its body; the send stays counted and the log says so
   (C131, on every route).

## Decisions

- **A 403 of GGG's own joins a lane's run**, against C190: a route
  refused for a scope would answer every job.
- **One rule for a crash**, in place of a hold after an unclean
  start (ruling 9), of the restore that sent an interrupted job again
  (a block's job went twice) and of a marker for a fault in the
  opening step (C134): a HEAD or a trial that breaks the daemon is
  five sends and then one a rung, each restart.
- **No answer on a trial keeps its rung** and does not double: a
  network that is down is asked once a minute a lane, and a crash is
  the same answer. The cost is the closing answer nobody read, below.
- **A closure names its routes** (C190's key, kept): a route that
  takes no HEAD is held by its closure in the next lifetime, and a
  route moving to its policy's lane leaves no closure behind.
- **The margin is 100 ms**: 1 ms is needed, against a window that
  counts a hit at the instant its period ends; the rest is the
  distance between a hit's arrival and its report's.
- **No fall back to the padding after a 429 nobody predicted**
  (ruling 10). The search priced it: one hit over a lane a lifetime
  with it, against one before each such 429 without.

## What each event costs (ruling 9)

Step 0's counts, each with its command in the record. None repeats
without a new event of its kind.

| Event | Cost |
| --- | --- |
| another client on the account; a route not yet known to share its counter | one hit over each time |
| a restart, on a route with no HEAD or after a HEAD that failed | the lifetime's first GET is blind to the last lifetime's hits: one over |
| a closing answer no lifetime read (a crash, a deadline), a trial's too | one send on each lane it would have closed, until one is answered |
| a closure file that cannot be read (ruling 6) | one send a lane with waiting work |
| a crash with a send on the wire | its job fails, one a lane, and is not sent again |
| a clock set forward while the daemon is down | its closures end early by the jump |
| GGG keeping a hit longer than its period (N62 no longer true) | one hit over before each 429, a few in two hours on stash, until the probe is run and the rule changed |

Needed, each shown by the sequence that breaks without it: one send
unanswered a lane; the 60 s wait of a lane no report has reached;
the single trial, and that its answer alone changes a closure; every
closure over a send; the closure on disk; the mark before a trial;
the check, the row and the send as one step. Guarding no limit: the
spacing (ruling 4's courtesy to the origin).

What goes, each by C154's line (the retirement rule): the gate
(C21), the probe as a job (C20), the patches for a send with no
report (C19), the block's mark, the halts and the tripwire (C129),
the stale bearer's second send (C87), the keyed waiters (#373), the
reset verb, and the padding with what it reads: the history of own
hits, the table of bucket sizes, the one-second buffer
(`next_safe_send`, `window_frees_at`), and #504's fault with them.

## Step 0: the model, before any step

`lanes-0.md`: the rules as a checked model and as Rust functions
under a search. A finding that breaks a rule changes this brief
first, and no step is built on a rule whose question it left
unanswered. Checked so far: rule 1's count and pacing under the
server N62 describes and under a sliding window (the search); the
file's order, the mark, the routes in a closure and the clock's
clamp, with one crash and with two (the model). Not yet checked: the
crash as an answer of nothing, the run on disk and the HEAD's mark,
which the model's next round takes.

## Find first

- `python3 -I tools/bothy.py show C<n>` for C3, C19 to C22, C25,
  C26, C87, C129, C131, C190: the sentences a step amends.
- `git grep -nE 'NO_PROBE_ROUTES|TOKEN_ROUTE|policy_state_key' -- crates`:
  flags and key.

## The steps after it

Each its own brief, its registry lines and the invariants' new words
(his) committed before its code:

1. Rule 4, rulings 2 and 5 to 7, invariant 3's pins, the live-run
   skill and its driver.
2. Rules 1 to 3 and 7. Invariant 1's "one send-lifetime global gate"
   becomes one send in flight per lane and the spacing.
3. Rules 5 and 6.

A live run (the live-run skill) follows step 2.

## Done when

- `lanes-0.md` is complete, or each step its record names as held is
  left unbuilt.
- The gate is green on the step's tree.

## Not in scope

- Sessions, the keyring, logins (#447) and the dead grant's mark.
- The header grammar.
- The mock's windows, which slide (rule 1 is safe on both).
- A table of declared limits.
- Where a closure of every lane is filed (#457).
- A job that sends nothing: its states stand.

## Rules

`TEMPLATE.md`. Its one cold review (C176, the count of reviews):
`roadmap/reviews/lanes-design-brief-9bf4734c.md`.

## Report

`TEMPLATE.md`.
