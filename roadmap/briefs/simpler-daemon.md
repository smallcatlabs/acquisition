# Simpler daemon — the programme

**Ended at its investigation on 2026-12-05: the owner keeps the daemon
as it is.** Nothing below was ruled and nothing was built. The
investigation (`simpler-daemon-0.md`, its record
`audits/simpler-daemon-2026-12/README.md`) found that give-ups 1 to 6
name 1,080 of the three crates' 22,617 production lines and 2,125 of
their 40,876 test lines, that most of what they touch would be
rewritten and not removed, and that the queue on disk is also the
daemon's only memory of a finished job. The decision is two lines of
"Not doing" in `decisions/daemon.md`. A fault or an improvement in the
daemon as it is stays a step of its own: #457, #458 (the owner's word
on who starts real sending, with his condition), and what the record
found of an apply's memory.

What follows is the programme as it was proposed, kept as the record
of what was weighed. It was no brief, and the owner had agreed the
direction as one to investigate, each property it gives up his to
rule before its code (`decisions/process.md`, C170, who decides).

## Goal

The daemon stays and becomes much smaller: easier to read, change,
test and troubleshoot, for a person and for an agent. Hindsight asked
whether the process could go and found the saving small
(`hindsight-4-design.md`, "Three ways from here"). This programme
asks what the process is made to guarantee, and gives up what is not
worth its code.

## The line

Complexity is spent only where a failure costs GGG's goodwill, which
cannot be taken back. Where a failure costs the user a rerun, the
daemon fails in words that say what to run. Two limits: a failure is
always reported as one (C144, no success unearned), and no error
causes a send by itself.

## What holds at every commit

- The five invariants of `AGENTS.md`, as properties. With one send in
  flight invariant 1's gate is the loop itself; its wording is the
  owner's to amend.
- The law, unchanged in behaviour: the limiter's arithmetic and its
  tables (C33, the spec is tables), the block's verdict and mark
  (C129), the transport, the token mechanics, the user-agent and the
  TLS stack (C169). State is regrouped around them; none is rewritten.

## What is given up (proposed, each to be ruled)

1. **A queue that outlives the daemon** (C6 and C45, retired to the
   tests that still hold them; C27's answer across restarts, not its
   rule that a client's exit cancels nothing). The queue is in
   memory. When the daemon ends, a frontend says so and the plan is
   applied again: a replayed plan sends nothing that landed (C111, a
   plan spends each request once). For that to hold, every apply
   must leave its plan on disk; whether one does today is the
   investigation's to find. No daemon then means nothing outstanding.
2. **A breaking body sent once, by a marker a job** (C134). A panic
   logs and aborts. A start after repeated crashes in a short time
   refuses until a reset: one breaker for every cause.
3. **Replacing a mismatched daemon whatever it is doing** (C10, C84).
   One identity value. An idle mismatch is stopped and replaced by
   any frontend; a busy one is an error naming what it is doing.
4. **The bounded drain** (C133). A stop finishes the one send in
   flight, records it and exits.
5. **The subscription** (C8, C85). Frontends poll, as a job's wait
   already does.
6. **Two sends in flight** (C21). One: the baton. Only the wire is
   serialized, never a wait: one policy's wait must not hold another
   policy's ready send, which was the C++ app's fault
   (`docs/design/network-ground-truth.md`, appendix A, "Concurrency,
   today"). One request on the wire is what that app has always shown
   GGG.
7. **A rule on who starts real sending** (C88's human, C13's spawn
   rule; #458). Logging in is the person's consent. His condition: a
   building session's mock world gets a structural guard that does
   not rest on the terminal check.

## The shape proposed

- One task owns the daemon's state and takes no lock. It waits on a
  frontend's request, the one send in flight, or a timer.
- A lane a policy an account: the limiter's state for it, its queue
  and its holds. Priority and order are a lane's own.
- Shared by the lanes: the baton, the global stops, each account's
  token. The token endpoint is a lane.
- Durable: the keyring, the account index, the block and dead-grant
  marks, the send journal, the facts.
- The interface rests on the frontends and the daemon being one build
  (C82, one installation): a request is one of a closed set of typed
  wants, where today a kind is a string and its params JSON (C127).
- Unchanged: the idle hour, one probe a lane a lifetime, the mock
  inside the daemon, the socket and the pipe, "job" as the user's
  word.

## Order

0. The investigation (`simpler-daemon-0.md`): a sweep, counts and two
   measurements. It builds nothing.
1. A design brief carrying those numbers, reviewed once and ruled by
   the owner (C173, a step's six moves).
2. The steps, each landing on `main` alone: the baton; the queue in
   memory; one identity, typed wants and no subscription; the simple
   exit and the breaker; lanes under one owner. The deletions come
   first, since only after them is it known how much of the last step
   is worth building.

Recommended, and his to place: the building waits for `alpha.2`, so
the release and PoE2's first contacts run on the daemon that live
runs have validated.

## How the work runs

- `decisions/process.md` applies whole. Unlike hindsight's lead, no
  session here holds the owner's classes.
- No programme branch. `main` is linear, and hindsight landed only
  by folding its start into one commit. A step lands when its gate
  is green.
- Whoever proposes takes none of its own numbers.
- The lanes are a shape others build on: two blind designs, as
  hindsight's programme had it.
- The baton changes what GGG sees, in timing across policies: one
  live run, the owner's (the live-run skill).

## Weighed and withdrawn

- **No daemon, in any form**, including one engine at a time holding
  the lock while it has work with the jobs table as the only channel:
  it ties sending to a frontend's health and adds a hand-over to
  remove a process that costs little once the guarantees above go.
- **A sender that parses no body**, spooling bytes for readers to
  ingest: a new step in every reader, for a fault the breaker covers.
- **A durable summary of the limiter**: not needed while a daemon's
  memory holds it through the idle hour.
- **Lanes as processes or locks**: the baton and the global stops
  would need a second lock every lane takes.

## What it takes from hindsight

- `hindsight-4-design.md`: what the daemon holds in memory, the seven
  places the engine names its shell, the eight where it assumes it is
  alone, and the cycle between the choke point and the token code.
- `audits/hindsight-2026-12/poc`: the kill trial and the mock that
  counts in GGG's buckets, for the baton's and the breaker's tests.
- Stage 2 left the daemon's own budget check with no frontend that
  sends it a budget.
- #457 (a block recorded a world, the real lock an OS user's).
