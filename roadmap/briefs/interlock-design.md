# interlock-design — A second judge that can only refuse

The design for #595, from the prototype in
`audits/test-cost-2026-12/reports/poc-kernel.md`, section 8, where
its measurements are. The owner, 2026-12-17, on the investigation's
recommendations: "I like the approach you've recommended, so keep to
it and see how much good you can build." Steps 1 and 2 touch no
production path and are built on that word. Step 3 changes how
invariant 1 is held and waits for his answers to "For the owner".
The second cut: the first (`b40ccaa6b`) was reviewed cold
(`roadmap/reviews/interlock-design-brief-b40ccaa6.md`), which found
four rules that let a refused send through.

## Goal

Between the limiter's "go" and the transport stands a judge that
knows only what GGG's headers have said and what it has itself let
start. It shares no rule with the limiter and can only refuse. A bug
in the limiter then costs a wait, and a request GGG would refuse only
where "What it does not hold" says so.

## Inputs

- #595. Invariant 1 as written. C219 (a lane's count, the one over,
  the 60 s after a counted send that brought no report), C222 (a
  send's start), C223 (a route's opening: a HEAD first, and "a route
  opened unlearned is taught by its first GET"), C32 and C159 (the
  routes sent with no HEAD, and the policyless one), C216 and C217
  (the ladder and its file), C3 (the daemon exits when idle).
- Claims N6, N8, N23, N24, N37, N39 and N62.
- `pacing-1.md` to `pacing-3.md`: the crate, the model, the
  simulation.

## The rules

An endpoint is a route and its account. A send is a probe (a HEAD)
or counted (anything else); on a route declared to take no probe,
every send is counted (N39). A send is open until `ended`. `now` is
the caller's.

1. **Spacing.** No start within 200 ms of the last start.
2. **Scope.** A rule named `Account` counts per account. A rule of
   any other name counts once for every account.
3. **One a lane.** An endpoint is learned once a report has named
   its counters. No start while a send is open on a counter the
   endpoint counts against. A report's counters are added to every
   open send on its endpoint, so a send that began blind, or before
   its route moved, holds the lane it turns out to be on.
4. **A full window** refuses every start. It is full when the hits
   its report showed and the other counted sends not heard or ended
   before that report's request started reach its maximum. A report's hits
   count until one period and 100 ms after it was heard; such a
   send, until one period and 100 ms after it was heard or ended.
5. **A restriction a report shows** refuses its counters until the
   seconds it names and 100 ms have passed since it was heard.
6. **An unlearned endpoint.** A probe may start when no send is open
   on the endpoint. A counted send may start only when no send of
   its route is open on any account, only on a declared route or
   after a probe on the endpoint that ended with no report, and
   never within 60 s of the end of a counted send on the route that
   brought none. A route declared policyless (C32) is held by the
   first of those three alone.
7. **The newer report stands.** A report from a request older than
   the held one's gives no hits; its counters still teach (rule 3).
8. **Forgetting changes no answer.** A window's shape and an
   endpoint's counters are kept for the lifetime. A report's hits, a
   restriction and an ended send go only when rules 4, 5 and 6 can
   no longer read them.
9. **It answers and does nothing else.** Yes; or no, with the
   instant worth asking again or "when a send ends". It fails no
   job, sends nothing, keeps no file.

## Decisions

1. **Its own file in the pacing crate, sharing the parsed report and
   nothing else.** The model writes its headers from the claims and
   no parser, so the simulation holds the grammar both judges read.
2. **Two calls.** `check` reads and changes nothing; `start` stamps
   the instant and gives the permit. Every rule only frees with
   time, so under one hold of the lock a `check` that passed makes a
   later `start` pass. In step 3 `check` is asked after the limiter
   and before the ladder, since a ticket the ladder gave and the
   interlock refused would be a trial dropped (C217), and `start` at
   the instant the limiter's hand-off reads. A `start` refused there
   is a bug, and the send is not made.
3. **The permit decides the method.** It says probe or counted, and
   in step 3 the request is built from it: a HEAD exactly for a
   probe. The choke point's `Started` holds it, so nothing reaches
   the transport without one. A permit is a value anyone may copy
   and compare, for a search to fork; `Started` is what is not
   copied.
4. **A permit never ended holds its lane.** It fails closed.
5. **The declared routes are an input it trusts**, given at `new`:
   which take no probe and which is policyless. In step 3 they are
   the daemon's own declaration, passed in and never copied (C159).
6. **Its adversary is any caller at all**: in the simulation a pacer
   that asks to start every job at every instant and one that asks
   at random, and in step 2 a search of every ordering, written
   blind. A caller that sends a method its permit did not name is
   step 3's to make impossible and no adversary here.
7. **The limiter's rules do not move in steps 1 to 3.** Where the
   two differ the interlock's no is a wait.
8. **No registry entry until step 3**, whose brief drafts one from
   these rules for the owner. Until then nothing in production
   depends on them, and the file's doc states them under #595.

## What it does not hold

- **The first counted send on an endpoint no report has named**: on
  a declared route, or after a probe that brought no report. It may
  meet a counter another endpoint filled, or share one with an open
  send (C219's one over). The simulation and the search excuse this
  and the four below, each by name, and count them.
- **A lifetime's start.** It keeps no file and the daemon exits when
  idle, so every lifetime begins unlearned. A probe relearns what
  GGG holds; a declared route's first send goes on the limiter's
  word.
- Cloudflare's answers: the ladder's, as now.
- Other tools' hits, a reshape or a remap before the next report,
  and a claim about GGG that is wrong.

Step 1's build found four more, which the file's doc lists and the
simulation excuses by name. The owner accepts each with step 3's
entry, or the judge is strengthened until its excuse goes:

- A probe on an unnamed endpoint, inside a restriction on a counter
  it turns out to share.
- A restriction only `Retry-After` tells (the ladder's, C216).
- What a refusal restricted when its answer never came.
- A report rule 7 drops that the server made after the held one:
  two sends open at discovery answer in either order.

## Steps

1. `interlock-1`: the judge, driven by the two adversaries.
2. `interlock-2`: the blind search.
3. `interlock-3`: into `Lanes::step`. Its brief follows steps 1 and
   2 and the owner's answers.
4. Later, each its own question: the route, its URL and its account
   as one typed value; "never sent again" held where the closure is.

## For the owner

- **After a HEAD that brought no report.** Rule 6 keeps C223: the
  route's GET goes blind, bounded to one a route a minute.
  Recommended. The stricter choice is HEADs alone until a report
  names the lane; it would stop every unlearned route if HEAD
  regressed at GGG again (N20).
- **A lifetime's start on the three declared routes.** As above,
  recommended as it stands. The other choice is a file of the
  interlock's own, a new durable state beside C217's.
- **Invariant 1's pins** gain the interlock's tests at step 3; its
  text is unchanged. #595 named C217 as touched; it is not.
