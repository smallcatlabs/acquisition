# lanes-design — The sending rules as lanes, one spacing and one ladder

The design the owner's review of 2026-12-08 reached. Nothing is built
from it: step 0 models and measures it, and each later step takes its
own brief. What `decisions/daemon.md`'s "Not doing" keeps, it keeps.

## Goal

One function says when a send may start: the latest of its lane's
count, the spacing and the closures in force. A job is running only
once its send has started. Nothing else stops, parks or turns back a
send, so no stop needs an undo, a person or a verb.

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
     and the lifetime halt for an unreachable origin goes: "yes, the
     first".
  6. A closure file that cannot be read is logged and read as empty,
     so no start is refused and no offline reset exists: "the first".
  7. "i agree to retire the tripwire." The send ceiling stays, in
     memory for its lifetime, and a live run's driver stops at the
     first 429 or block its journal shows.
- Held: invariants 4 and 5; the padding arithmetic (`next_safe_send`,
  `window_frees_at`; N11 to N13, the timing buckets); C18's keys (a
  policy, per account); C24 (a rejected grant is dead); C26 (a 429 is
  sent again twice); C32 (declared route knowledge); C128, C130, C205,
  C169; the block's verdict (`Verdict::of`).
- Evidence: `grep -n -i '429\|block\|tripwire' RUN-LEDGER.md`; N2
  (the one block, HEADs by volume); N4 (the cap's basis, a
  hypothesis); N48 (Cloudflare's `Retry-After`).
- Issues it answers or changes: #373, #346, #207, #66.
- CI: each gate's last run on `main` (`gh run list`), at the commit.

## The rules

1. **A lane** is one policy counter of one account. One send is in
   flight per lane. Its count is the last report plus every send
   dispatched since: a send is counted as it starts and stays counted
   until a usable report replaces the count, and with none it is
   dated at its exchange's end. A route sends on a lane of its own
   until a report names its policy, then on that policy's lane; two
   routes found to share a counter may overlap once. A lane no report
   has reached starts a send no sooner than 60 s after a GET or a
   POST that brought none, a declared policyless route aside.
2. **The opening step.** A route's first send in a lifetime is one
   HEAD on its lane, unless the route table flags it (profile,
   league, the token endpoint). A report teaches the lane. A block is
   rule 4's, a 401 rule 6's. Any other answer, or none, opens the
   route as it is.
3. **The spacing.** No two sends start within 200 ms of each other,
   whatever their method or route.
4. **The ladder.** A closure has a scope (one lane, or every lane),
   an end and a rung. Its first length is the answer's `Retry-After`,
   zero where none is usable, plus 60 s. When it ends one send goes,
   the trial, and nothing else of its scope until that is answered.
   The same answer again closes it for the longer of that answer's
   own first length and twice the last, the doubling capped at one
   hour. A closure is kept on disk. At the cap, waiting work no
   longer holds the daemon up (C3, the idle exit), and the next
   lifetime sends the trial.

   | Answer | Scope | Its job | Ended by |
   | --- | --- | --- | --- |
   | a block (C129's verdict) | every lane | fails, never sent again | any answer of GGG's own |
   | a 429 of GGG's | its lane | sent again, twice at most (C26) | a 2xx |
   | five in a row: a 5xx, or a 4xx of GGG's but 401 and 429 | its lane | each fails (C190) | a 2xx |

5. **Running at the wire.** A lane waits, takes its waiting job of
   the highest priority, reads the account's token and marks the job
   running as its send starts. A cancel, a stop or a closure before
   then leaves the job waiting as it was (C25, with nothing to undo).
6. **The token at send.** A refresh starts while more life is left
   than a send's deadline. A 401 clears the token and fails its job,
   and the next job refreshes (C87, without the second send).
7. **A body stands.** A 2xx whose rate-limit headers cannot be used
   keeps its body; the send stays counted and the log says so
   (C131, on every route).

## Decisions

- **A 403 of GGG's own joins a lane's run**, which C190 leaves out: a
  route refused for a scope would answer every job once its HEAD no
  longer closes it.
- **One verb ends every closure**; its name is step 1's.
- **A fault in the opening step** is its waiting job's (C134, a
  breaking body is sent once).

What goes, each by C154's line (the retirement rule): the gate
(C21), the probe as a job (C20), the patches for a send with no
report (C19), the block's mark, the halts and the tripwire (C129),
the stale bearer's second send (C87), the keyed waiters (#373).

## Step 0: the model, before any step

`lanes-0.md`: the rules as a model a checker has searched and as Rust
functions a search has run, six questions answered, recorded journals
replayed and what goes counted. No production code changes, and a
finding that breaks a rule changes this brief before a step is built.

## The steps after it

Each its own brief, its registry lines and the invariants' new words
(the owner's) committed before its code:

1. The ladder (rule 4, rulings 5 to 7), with the live-run skill and
   its driver.
2. Lanes, the opening step, the spacing, a body stands (rules 1 to 3
   and 7). Invariant 1's "one send-lifetime global gate" becomes one
   send in flight per lane and the spacing.
3. Running at the wire and the token at send (rules 5 and 6).

A live run (the live-run skill) follows step 2: the path a send
takes has changed.

## Done when

- This brief's one cold review (C176, the count of reviews) is
  answered.
- `lanes-0.md`'s done-when is met.
- The gate is green on the step's tree.

## Not in scope

- Sessions, the keyring, logins (#447) and the dead grant's mark.
- The padding arithmetic and the header grammar.
- A table of declared limits, and any lane state kept on disk.
- Where a closure of every lane is filed (#457).

## Rules

`TEMPLATE.md`, and a cold review (C175, what is reviewed).

## Report

`TEMPLATE.md`.
