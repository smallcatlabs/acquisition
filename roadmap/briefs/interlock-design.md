# interlock-design — A second judge that can only refuse

The design for #595, from the prototype in
`audits/test-cost-2026-12/reports/poc-kernel.md`, section 8. The
owner, 2026-12-17, on the investigation's recommendations: "I like
the approach you've recommended, so keep to it and see how much good
you can build." Steps 1 and 2 below touch no production path and are
built on that word. Step 3 changes how invariant 1 is held and waits
for his answer to "For the owner".

## Goal

Between the limiter's "go" and the transport stands a judge that
knows only what GGG's headers have said and what it has itself let
start. It shares no rule with the limiter and can only refuse. A bug
in the limiter then costs a wait and never a request GGG would
refuse, so the limiter and the daemon's usefulness tests can be held
more lightly without the registration riding on them.

## Inputs

- #595. The prototype: 163 lines of code; with it on, none of 15
  bugs injected into the limiter reached the wire in 10,000 seeded
  runs of two worlds; its first version had three holes that showed
  only when a broken limiter drove it.
- Invariant 1 as written. C219 (a lane's count, the one over, the
  60 s after a counted send that brought no report), C222 (a send's
  start), C223 (a route's opening: "a route opened unlearned is
  taught by its first GET"), C32 (the routes sent with no HEAD), C216
  and C217 (the ladder and its file), C226 (a send reaches the
  transport in the pass that hands it off).
- `pacing-1.md` to `pacing-3.md`: the crate, the model and the
  simulation this design builds on.

## The rules

What the interlock holds, each from a header or from its own
permits. `now` is the caller's.

1. **Spacing.** No start within 200 ms of the last start it
   permitted.
2. **Scope.** A rule named `Account` counts per account and one named
   `Ip` for every account. A report that names any other rule teaches
   nothing: its route stays unlearned.
3. **One a lane.** A route is learned once a report has named its
   counters. No start while a send it permitted is unanswered on a
   counter the route counts against. A report's counters are added
   to every unanswered send on its endpoint, so a send that began
   blind, or before the route moved, holds the lane it turns out to
   be on.
4. **A full window.** A window is full when the hits its last report
   showed and the counted sends permitted since that report's
   request reach its maximum. A report's hits count until one period
   and 100 ms after it was heard; a send of its own, until one period
   and 100 ms after it was heard or ended.
5. **A restriction a report shows** refuses its counters until the
   seconds it names have passed.
6. **An unlearned route.** A HEAD may start when the route has no
   unanswered send. A counted send may start only alone on its route,
   and never within 60 s of a counted send on it that ended with no
   report.
7. **The newer report stands.** A report from a request older than
   the held one's is dropped.
8. **Forgetting.** A send or a report is dropped only when it can
   change no answer: ended, and older than the longest period any
   report has named for its counters, with the 100 ms.
9. **It answers and does nothing else.** Yes, with a permit; or no,
   with the instant worth asking again or "when a send ends". It
   fails no job, sends nothing, keeps no file.

## Decisions

1. **Its own file in the pacing crate, sharing the parsed report and
   nothing else.** The grammar's parser is then common to both
   judges; the model writes its headers from the claims and no
   parser, so the simulation holds the grammar.
2. **Asked after the limiter and before the ladder.** A ticket the
   ladder gave and the interlock then refused would be a trial
   dropped, which C217 reads as an answer of nothing.
3. **The permit is the proof.** `start` returns a value with private
   fields that is no `Clone`; `heard` borrows it and `ended` takes
   it. In step 3 the choke point's `Started` holds it, so nothing
   reaches `carry` without one, and whether the send is counted is
   read from the permit.
4. **A permit never ended holds its lane.** It fails closed. The
   choke point already ends a dropped `Started`.
5. **Its adversary is any caller at all.** The simulation drives it
   with a pacer that asks to start every job at every instant and
   one that asks at random, in place of a list of broken limiters:
   what it holds against those it holds against every limiter. A
   search of every ordering in small worlds (step 2) is written
   blind, from the interface and the claims.
6. **The limiter's rules do not move in steps 1 to 3.** Where the two
   differ the interlock's no is a wait. Bringing the limiter's count
   to the interlock's, so that a refusal in production is rare enough
   to log, is after step 3.
7. **The ladder's file is as C217 left it.** The interlock keeps
   none: at a start every route is unlearned, and rule 6 holds it.

## Steps

1. `interlock-1`: the judge in the crate, driven by the simulation's
   two adversaries. No production code calls it.
2. `interlock-2`: the blind search of every ordering.
3. `interlock-3`: into `Lanes::step`, with the permit in `Started`.
   Its brief is written after steps 1 and 2 close and after the
   owner's answer below.
4. Later, each its own question: the route, its URL and its account
   as one typed value; "never sent again" held where the closure is.

## For the owner

- **Rule 6, an unlearned route.** As written it keeps C223's ruling
  that a failed HEAD opens its route and the first GET teaches it,
  and bounds that GET to one a route a minute. The prototype was
  stricter: an unlearned route sent HEADs alone until a report named
  its lane. That removed about half the refusals at discovery (625
  to 282 in 10,000 runs) and would stop every unlearned route if
  HEAD regressed at GGG again (N20). Recommended: as written. The
  prototype's "none of 15 reached the wire" was measured under the
  stricter rule, so step 1 measures it again under this one.
- **Invariant 1's pins** gain the interlock's tests at step 3, and
  its text is unchanged.
- #595 named C217 as touched. It is not: decision 7.

## Not in this design

- Cloudflare's answers: the ladder's, as now.
- Other tools' hits on the same account, a reshape before the next
  report, and a claim about GGG that is wrong: no local judge sees
  them. The simulation counts them as excused.
- A second choke point, a second world on one account.
