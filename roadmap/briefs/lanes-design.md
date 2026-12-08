# lanes-design — The sending rules as lanes, one spacing and one ladder

The design the owner's review of 2026-12-08 reached. Nothing is built
from it: step 0 models it, and each later step takes its own brief.
What `decisions/daemon.md`'s "Not doing" keeps, it keeps.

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
- Held: invariants 4 and 5; the padding arithmetic (`next_safe_send`,
  `window_frees_at`; N11 to N13, the timing buckets); C24 (a rejected
  grant is dead); C26 (which 429 is sent again); C32 (declared route
  knowledge); C128, C130, C205, C169; `Verdict::of` (what a block is).
- Evidence: `grep -n -i 'tripwire\|429' RUN-LEDGER.md`; N2 (the one
  block, HEADs by volume); N4 (the cap's basis, a hypothesis); N48
  (Cloudflare's `Retry-After`).
- Issues changed: #373, #346, #207, #66.
- CI: `gh run list --branch main --workflow "Gate (Linux)" --limit
  1`, and the same for `Gate (Windows)`.

## The rules

1. **A lane** is one policy counter: an account's where every rule of
   the policy is the account's, shared otherwise (`policy_state_key`,
   C18's key). One send is in flight per lane. Its count is the last
   report plus every send started after that report's request: a send
   is counted as it starts and stays counted until a usable report
   replaces the count, and with none it is dated at its exchange's
   end. A report from a request that started before the held report's
   is dropped. A route sends on a lane of its own until a report names
   its policy, then on that policy's lane; routes not yet known to
   share a counter may overlap. A lane no report has reached waits
   60 s after a GET or a POST that brought none, a declared
   policyless route aside.
2. **The opening step.** A route's first send in a lifetime is one
   HEAD on its lane, unless the route table flags it (profile,
   league, the token endpoint). A report teaches the lane and opens
   the route, a 429's too: rule 4 closes the lane, and the waiting
   job's GET is its trial. After a block (rule 4) or a 401 (rule 6)
   the route stays unopened. Any other answer, or none, opens it.
3. **The spacing.** No two sends start within 200 ms of each other,
   whatever their method or route.
4. **The ladder.** A closure has a scope (one lane, or every lane),
   an end and a rung. Its first length is the answer's `Retry-After`,
   zero where none is usable, plus 60 s. When it ends one send goes,
   the trial, and nothing else of its scope until that is answered.
   Only the trial's answer changes a closure. The same answer closes
   it again for the longer of that answer's own first length and
   twice the last, the doubling capped at one hour. The answer the
   table names ends it. Any other, or none, closes it again at its
   rung. A send needs every closure over it open. A closure is kept
   on disk. At the cap, the work it holds no longer keeps the daemon
   up (C3, the idle exit), and the next lifetime sends the trial.

   | Answer | Scope | Ended by |
   | --- | --- | --- |
   | a block (C129's verdict) | every lane | any answer of GGG's own |
   | a 429 of GGG's | its lane | a 2xx |
   | five in a row: a 5xx, or a 4xx of GGG's but 401 and 429 | its lane | a 2xx |

   A job's fate is apart: a block's fails and is never sent again
   (invariant 3), a 429's is sent again where C26 says, and each of
   a run fails.
5. **Running at the wire.** For a job that sends, a lane waits, takes
   its waiting job of the highest priority and reads the account's
   token; the job's row is written running, then its send starts. A
   cancel before that write ends the job cancelled. A stop or a
   closure leaves it waiting, its place and its re-sends unspent
   (C25, with nothing to undo). A crash after the write is the
   restore's interrupted job, as now.
6. **The token at send.** A token with no more life left than a
   send's deadline is refreshed before the send. A 401 clears the
   token it was sent with, never a newer one, and fails its job (C87,
   without the second send). A rejected refresh is C24's.
7. **A body stands.** A 2xx whose rate-limit headers cannot be used
   keeps its body; the send stays counted and the log says so
   (C131, on every route).

## Decisions

- **No verb ends a closure**: the owner's to rule. One that ended
  every closure would clear a block a second after it landed.
  Recommended: none. The other answer: one for a lane's alone.
- **A 403 of GGG's own joins a lane's run**, against C190: a route
  refused for a scope would answer every job.
- **A fault in the opening step**: the next lifetime fails the job
  that waited on it and closes its lane at the first rung, so a HEAD
  that breaks the daemon goes once a rung (C134's marker).
- **Step 1 keys a lane's closure by its route** (C190's key); step 2
  moves it to the lane.

What goes, each by C154's line (the retirement rule): the gate
(C21), the probe as a job (C20), the patches for a send with no
report (C19), the block's mark, the halts and the tripwire (C129),
the stale bearer's second send (C87), the keyed waiters (#373).

## Step 0: the model, before any step

`lanes-0.md`: the rules as a checked model and as Rust functions
under a search, journals replayed, what goes counted. A finding that
breaks a rule changes this brief first, and no step is built on a
rule whose question it left unanswered.

## Find first

- `python3 -I tools/bothy.py show C<n>` for C3, C19 to C22, C25,
  C26, C87, C129, C131, C190: the sentences a step amends.
- `git grep -nE 'NO_PROBE_ROUTES|TOKEN_ROUTE|policy_state_key' -- crates`:
  the flags and the lane's key.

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
- The padding arithmetic and the header grammar.
- A table of declared limits; any lane state kept on disk.
- Where a closure of every lane is filed (#457).
- A job that sends nothing: its states stand.

## Rules

`TEMPLATE.md`. Its one cold review (C176, the count of reviews):
`roadmap/reviews/lanes-design-brief-9bf4734c.md`.

## Report

`TEMPLATE.md`.
