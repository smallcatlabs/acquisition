# lanes-design — The sending rules as lanes, one spacing and one ladder

The design the owner's review of 2026-12-08 reached, revised for step
0's findings and ruling 10. What `decisions/daemon.md`'s "Not doing"
keeps, it keeps.

## Goal

One function says when a send may start: the latest of its lane's
count, the spacing and the closures in force. A job is running only
as its send starts. No stop needs an undo or a person.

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
  5. A 5xx, Cloudflare's too, joins its lane's run, and the halt
     for an unreachable origin goes: "yes, the first".
  6. A closure file that cannot be read is logged and read as empty,
     with no offline reset: "the first".
  7. "i agree to retire the tripwire." The send ceiling stays, in
     memory; a live run's driver stops at the first 429 or block.
  8. No verb ends a closure: "let's go with none".
  9. Safety is bounded and corrects itself, in place of "never":
     each named event costs a stated number of requests and none
     repeats without bound: "yes, go ahead".
  10. 2026-12-09, after N62's run: a window a report shows full is
     full until one period after that report, in place of the
     padding: "i agree with the middle rule". No fallback is
     built; `tools/bucket-probe.py` asks GGG again.
  11. 2026-12-09, #507: the file holds a closure's trial alone, in
     place of every send and each lane's run: "yes, take the smaller
     form".
- Held: invariants 4 and 5; C24, C26, C32, C128, C130, C205, C169;
  `Verdict::of` (what a block is).
- Evidence: N2, N4, N48, N62. Each event's cost (ruling 9) and each
  constant's reason: `audits/lanes-2026-12/README.md`.
- Issues: #373, #346, #207, #66, #504.
- CI: `gh run list --branch main --workflow "Gate (Linux)" --limit
  1`, and `Gate (Windows)`.

## The rules

1. **A lane** is one policy counter (C18's key). A send starts on
   it only when none of its is unanswered and the last job's outcome
   row is written. For each window it holds the
   last report's count, when that report came, and the sends since:
   each started after that report's request (a send unanswered when
   it started is left out: only two routes learning they share a lane
   meet it, the one over this design accepts, C219). A window at its limit by that sum is full until one
   period and 100 ms after the report came; then only unanswered
   sends count. A send ending with no usable report stays in the sum
   and moves that time to its end. A report from a request older than
   the held one's is dropped. A route sends on a lane of its own
   until a report names its policy; routes not yet known to share a
   counter may overlap. A lane no report has reached waits 60 s after
   a GET or POST that brought none, a declared policyless route
   aside.
2. **The opening step.** A route's first send in a lifetime is one
   HEAD on its lane, unless the route table flags it. A report
   teaches the lane and opens the route, a 429's too: rule 4 closes
   the lane, and the job's GET is its trial. After a block or
   a 401 the route stays unopened. Any other answer, or none, opens
   it.
3. **The spacing.** No two sends start within 200 ms.
4. **The ladder.** A closure has a scope (one lane, or every lane),
   an end and a rung; a lane's names the routes then on it. A send
   needs every closure over its route open. Its first length is the
   answer's `Retry-After` or its report's restriction, the longer,
   zero where neither is usable, plus 60 s. When it ends one send
   goes, the trial, and nothing else of its scope until that is
   answered. Only the trial's answer changes a
   closure. The same answer, for a run any of its kinds but none,
   closes it again for the longer of its own first length and twice
   the last, capped at one hour. The answer the table names ends it.
   Any other, or none, closes it again at its rung. At the cap, its
   work no longer keeps the daemon up (C3).

   One file holds the closures, each saying whether its trial is
   out, and nothing else: a lane's run is in memory and starts at
   none in each lifetime. The check of closures, a trial written out,
   the row written running and the send's start are one step no
   answer enters, the file first; a send that is no trial writes no
   file. An answer's changes to the closures, its trial no longer out
   among them, are one write, synced before the job's row that
   follows and before any later send. An end is wall-clock time, at
   most the cap from now.

   | Answer | Scope | Ended by |
   | --- | --- | --- |
   | a block (C129) | every lane | any answer of GGG's own |
   | a 429 of GGG's, or a report of a restriction | its lane | a 2xx reporting none |
   | five in a row: a 5xx, a 4xx of GGG's but 401 and 429, or no answer | its lane | a 2xx |

   A job's fate is apart: a block's fails and is never sent again, a
   429's is sent again where C26 says, and each of a run fails. A
   run counts its lane's sends, a HEAD's too; another answer of GGG's
   own ends it, and a block does not.
5. **Running at the wire.** A lane waits, takes its waiting job of
   the highest priority and reads the account's token; the job's row
   is written running, then its send starts. A cancel before that
   write ends the job cancelled. A stop or a closure leaves it
   waiting, its place and its re-sends unspent.

   **A crash is an answer of nothing.** At a start, a row found
   running fails and is never sent again, and a closure whose trial
   the file holds out stands again at its rung, from then. Nothing
   else is counted.
6. **The token at send.** A token with no more life than a send's
   deadline is refreshed first, its job waiting. A 401 clears the token it was sent
   with, never a newer one, and fails its job (C87).
   A rejected refresh is C24's.
7. **A body stands.** A 2xx whose rate-limit headers cannot be used
   keeps its body; the send stays counted and the log says so (C131).

## Decisions

- **A 403 of GGG's own joins a lane's run**, against C190: a route
  refused for a scope would answer every job.
- **One rule for a crash**, in place of a hold, the restore's second
  send and C134's marker.
- **No answer keeps a trial's rung**: a dead network is asked once a
  minute a lane.

What goes, each by C154's line: the gate
(C21), the probe as a job (C20), the patches for a send with no
report (C19), the block's mark, the halts and the tripwire (C129),
the stale bearer's second send (C87), the keyed waiters (#373), the
reset verb, the padding and its history of own hits.

## Find first

- `python3 -I tools/bothy.py show C<n>` for C3, C19 to C22, C25,
  C26, C87, C129, C131, C190: the sentences a step amends.

## The steps after it

Each its own brief, its registry lines and the invariants' new words
before its code:

1. Rule 4, rulings 2 and 5 to 7, invariant 3's pins, the live-run
   skill and its driver.
2. Rules 1 to 3 and 7. Invariant 1's "one send-lifetime global gate"
   becomes one send in flight per lane and the spacing.
3. Rules 5 and 6.

A live run follows step 2.

## Done when

- `lanes-0.md` is complete, or each step its record names as held is
  left unbuilt.
- The gate is green on the step's tree.

## Not in scope

- Sessions, the keyring, logins (#447) and the dead grant's mark.
- The header grammar; the mock's windows (#505).
- A table of declared limits.
- Where a closure of every lane is filed (#457).
- A job that sends nothing: its states stand.
- A lane's run or its sends kept on file (#507): not until something
  restarts the daemon by itself, its idle exit is much shorter than
  an hour, or a frontend sends failed work again by itself.

## Rules

`TEMPLATE.md`. Its cold review (C176):
`roadmap/reviews/lanes-design-brief-9bf4734c.md`.

## Report

`TEMPLATE.md`.
