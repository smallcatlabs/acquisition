# interlock-2 — Every ordering in small worlds, written unseen

Step 2 of `interlock-design.md` (#595), and a blind one: its author
reads the interlock's interface and never its body. The third cut:
the first (`b40ccaa6b`) was reviewed cold
(`roadmap/reviews/interlock-2-brief-b40ccaa6.md`), and decision 5
follows what step 1's build found
(`roadmap/reviews/interlock-1-ad019b95.md`, finding 1).

## Goal

A search in the pacing crate's tests takes the interlock through
every ordering of events in a few small worlds and finds no state
where it let a send start within 200 ms of another, beside an open
send on a counter a report had named for both, or that the model
refuses outside the excuses below. Bugs put into the interlock
are each found by it. The simulation samples; this counts.

## What you read, and what you do not

Read: this brief, `roadmap/briefs/TEMPLATE.md`, `AGENTS.md`,
`roadmap/briefs/interlock-design.md` (all of it),
`docs/design/network-ground-truth.md`, everything under
`crates/acquisition-pacing/tests/model/`, and of
`crates/acquisition-pacing/src/interlock.rs` its public signatures
and their doc comments alone, as
`cargo doc -p acquisition-pacing --no-deps` writes them under
`target/doc/acquisition_pacing/interlock/`.

Do not read the interlock's source, the limiter, the simulation
under `crates/acquisition-pacing/tests/sim/`, anything under
`audits/`, or `crates/acquisition-daemon`. You are its adversary:
what you believe it does must come from its rules as written, so
that a rule it fails to keep is yours to find. Your report lists
every file you opened. To put bugs into it (decision 6), hand the
list to a sub-agent that applies each and runs your search; you read
its results, never the source.

## Inputs

- The nine rules and "What it does not hold". The model's interface,
  and its module doc on the claims it could not settle.
- C122 (one test binary a crate; the search is a module of
  `tests/main.rs`).
- CI: the runs interlock-1's close names.

## Decisions

1. **A search with a visited set** over the model's state, the
   interlock's and the permits in flight, all values that hash. One
   base `Instant` is fixed and time is that plus milliseconds.
2. **Time moves by jumps, not only by ticks**: by 100 ms, to the
   instant a refusal named, and to 100 ms before it. A period is a
   whole second or more, as the grammar states, and the 60 s of rule
   6 is one jump.
3. **The client is greedy and free.** At each instant it may ask for
   a probe or a counted send on any endpoint, or wait; the
   interlock's answer is the only thing that stops it. The model is
   sent the method the permit names: a HEAD for a probe, a GET
   otherwise.
4. **Each send's fate branches**: it arrives now or late; its
   headers come at once or late; its body ends at once or late; it
   is answered with no headers, counted by the server; it is lost
   after the server counted it; it is lost before. Where the fates
   outgrow the time allowed, the cut is named in the module's doc
   with what it leaves out.
5. **The excuses** are the lines of the judge's own "What it does
   not hold" (its module doc; the design's list), each written here
   from its line and the model, never from the simulation's code. A
   send on an endpoint for which no report had been heard, which the
   search knows since it makes every `heard` call: counted, it is
   excused a refusal and a shared counter; a probe, a refusal inside
   a restriction. A restriction only `Retry-After` told. What a
   refusal whose answer never came restricted, until a later
   request's report. A report rule 7 dropped. Each world prints its
   count of each by name. A remap or a reshape the search itself
   makes excuses the sends it reaches before the next report, and
   nothing after.
6. **The worlds**, each with every way a bucket can start that the
   model allows: one route under an `Account` rule; two routes
   sharing a policy with two windows; two accounts under an `Ip`
   rule and an `Account` rule in one policy; a rule of a third name;
   an unlearned endpoint beside a learned one that shares its
   counter; a declared route of each kind; a route the server moves
   to another policy mid-run; a window that reports a restriction
   longer than its period.
7. **A search is judged by what it reaches**, as the simulation is.
   Each world lists the states it must reach and fails when it does
   not: a window filled, freed and filled again; a refusal of each
   kind; the 60 s hold ending; a restriction ending; a report
   dropped as older; a probe that brought no report and the counted
   send after it.
8. **The search is itself checked.** A list of at least ten bugs,
   written from the rules (a rule dropped, a bound off by one, a
   scope confused, an expiry from the wrong instant, forgetting too
   soon), each applied alone. The search finds each within the
   states and seconds the message's table gives, or the bug is shown
   to change nothing the model can see and the doc says why.
9. **Two speeds.** A cut that finishes in under ten seconds runs in
   the gate. The whole search runs on request (`EXH=1`, a release
   build) and prints its worlds, states and time.

## Find first

- The interface: the built doc, as above.
- `git grep -n -E 'pub (fn|struct|enum|type)' -- crates/acquisition-pacing/tests/model`:
  the model's.

## Done when

- The whole search ends with no counterexample, or with one: then
  its trace is a test marked ignored with the reason, the step stops
  and reports, and the judge's fix is another session's commit.
- The message gives, a world: the states of decision 7 it reached,
  its states and its seconds.
- The message's table has each bug of decision 8, the world that
  found it and after how many states.
- A counterexample prints the trace found: each instant's start,
  answer and the rule broken.
- The gate's cut runs in under ten seconds, by the time the message
  gives.
- The commit touches only `crates/acquisition-pacing/tests/`.
- The gate is green on the step's tree.

## Not in scope

- Whether jobs end. The interlock may refuse for ever and pass here.
- Fixing the interlock, its interface or the model.
- A workflow: the whole search is run on request.
- Other tools' hits and a claim that is wrong: no search sees them.

## Rules

`TEMPLATE.md`, but for its "read the rulings the file cites" rule,
which "What you read" replaces. This machine runs as root: builds,
tests and the gate are run through the wrappers the launch names.

## Report

`TEMPLATE.md`, and the list of files opened.
