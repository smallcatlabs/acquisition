# interlock-2 — Every ordering in small worlds, written unseen

Step 2 of `interlock-design.md` (#595), and a blind one: its author
reads the interlock's interface and never its body.

## Goal

A search in the pacing crate's tests takes the interlock through
every ordering of events in a few small worlds and finds no state
where it let a send start that the model refuses, that came within
200 ms of another, or that shared a counter with an unanswered one.
Bugs put into the interlock are each found by it within seconds. The
simulation samples; this counts.

## What you read, and what you do not

Read: this brief, `roadmap/briefs/TEMPLATE.md`, `AGENTS.md`,
`roadmap/briefs/interlock-design.md` ("The rules" and "Decisions"),
`docs/design/network-ground-truth.md`, everything under
`crates/acquisition-pacing/tests/model/`, and from
`crates/acquisition-pacing/src/interlock.rs` its public signatures
and their doc comments alone:
`grep -n -B6 -E '^\s*pub ' crates/acquisition-pacing/src/interlock.rs`.

Do not read the interlock's bodies or private items, the limiter,
the simulation under `crates/acquisition-pacing/tests/sim/`,
anything under `audits/`, or `crates/acquisition-daemon`. You are
its adversary: what you believe it does must come from its rules as
written, so that a rule it fails to keep is yours to find. Your
report lists every file you opened. To put bugs into it (decision
5), hand the list of bugs to a sub-agent that applies each and runs
your search; you read its results, never the source.

## Inputs

- The nine rules. The model's interface, and its module doc on the
  claims it could not settle.
- C122 (one test binary a crate; the search is a module of
  `tests/main.rs`).
- CI: as the launch finds it by the template's command.

## Decisions

1. **A depth-first search with a visited set** over the pair of the
   model's state and the interlock's, both values that hash. Time
   moves in ticks of 100 ms.
2. **The client is greedy and free.** At each tick it may try a start
   on any endpoint, counted or not, or wait; the interlock's answer
   is the only thing that stops it. That is every caller.
3. **Each send's fate branches**: it arrives now or a tick late; its
   headers come at once or late; its body ends at once or late; it is
   answered with no headers, counted by the server; it is lost after
   the server counted it; it is lost before. Where the full set of
   fates outgrows the time allowed, the cut is named in the module's
   doc with what it leaves out.
4. **The worlds**, each with every way a bucket can start that the
   model allows: one route under an `Account` rule; two routes
   sharing a policy with two windows; two accounts under an `Ip`
   rule and an `Account` rule in one policy; a route no report has
   named, beside a learned one that shares its counter; a route the
   server moves to another policy mid-run; a window that reports a
   restriction. Periods are a few ticks, so that a horizon the
   search can finish holds several expiries and reaches rule 8's
   forgetting.
5. **The search is itself checked.** A list of at least ten bugs,
   written from the rules (a rule dropped, a bound off by one, a
   scope confused, an expiry from the wrong instant, forgetting too
   soon), each applied alone. The search finds each, or the bug is
   shown to change nothing the model can see and the doc says why.
6. **Two speeds.** A cut that finishes in under ten seconds runs in
   the gate. The whole search runs on request (`EXH=1`, a release
   build) and weekly, and prints its worlds, states and time.

## Find first

- `grep -n -B6 -E '^\s*pub ' crates/acquisition-pacing/src/interlock.rs`:
  the interface.
- `git grep -n -E 'pub (fn|struct|enum|type)' -- crates/acquisition-pacing/tests/model`:
  the model's.

## Done when

- The whole search ends with no counterexample, and the message
  gives, a world: its depth in ticks, its states and its seconds.
- The message's table has each bug of decision 5, the world that
  found it and after how many states.
- A counterexample prints the shortest trace found: each tick's
  start, answer and the rule broken.
- The gate's cut runs in under ten seconds, by the time the message
  gives.
- The commit touches only `crates/acquisition-pacing/tests/`. A fault
  it finds in the interlock is reported with its trace, and fixed in
  a commit of its own by a session that may read the interlock.
- The gate is green on the step's tree.

## Not in scope

- Whether jobs end. The interlock may refuse for ever and pass here.
- Fixing the interlock or the model.
- Other tools' hits and a claim that is wrong: no search sees them.

## Rules

`TEMPLATE.md`, but for its "read the rulings the file cites" rule,
which "What you read" replaces. This machine runs as root: the gate
is run through the wrapper the launch names.

## Report

`TEMPLATE.md`, and the list of files opened.
