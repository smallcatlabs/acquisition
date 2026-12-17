# interlock-1 — The judge, in the crate, against any caller

Step 1 of `interlock-design.md` (#595), after pacing-3. No production
code calls what it adds. The second cut: the first (`b40ccaa6b`) was
reviewed cold (`roadmap/reviews/interlock-1-brief-b40ccaa6.md`).

## Goal

`crates/acquisition-pacing/src/interlock.rs` holds the nine rules of
the design, and the simulation shows that no caller, however wrong,
gets a start past it that breaks the spacing or a lane, or that the
model refuses outside the one excuse the design names. The limiter
is not that caller here: two adversaries are.

## Inputs

- `interlock-design.md`: its rules, decisions 1 to 6 and "What it
  does not hold".
- `audits/test-cost-2026-12/reports/poc-kernel.md`, section 8: the
  three holes of the prototype's first version, and its unbounded
  memory. `poc/acquisition-pacing/src/interlock.rs` beside it was
  written to other rules and is a guide to shape alone.
- Held: invariant 1; C219, C222, C223, C32 and C159 as the design
  glosses them; C15 (no runtime); C47 (no `unwrap` or `expect`).
- CI: the runs pacing-3's close names.

## Decisions

1. **The interface**, fixed here because `interlock-2` is written
   against it unseen, and must fork, hash and compare a state with
   its sends in flight:

```rust
pub enum Kind { Probe, Counted }
pub enum Opening { NoProbe, Policyless }
pub enum No { Until(Instant), WhenASendEnds }
/// Private fields. Clone + Eq + Hash + Debug.
pub struct Permit;
impl Permit { pub fn kind(&self) -> Kind; }

impl Interlock {            // Clone + Eq + Hash + Debug
    /// `declared`: a route and how it opens (the design's decision 5).
    pub fn new(declared: &[(&str, Opening)]) -> Interlock;
    pub fn check(&self, endpoint: &str, kind: Kind, now: Instant)
        -> Result<(), No>;
    pub fn start(&mut self, endpoint: &str, kind: Kind, now: Instant)
        -> Result<Permit, No>;
    /// `report`: the answer's parsed policy, or `None` for an answer
    /// with no usable rate-limit headers.
    pub fn heard(&mut self, permit: &Permit, report: Option<&Policy>, now: Instant);
    pub fn ended(&mut self, permit: &Permit, now: Instant);
    /// The sends, reports and restrictions held, for a test of rule 8.
    pub fn held(&self) -> usize;
}
```

   An endpoint is `endpoint_key`'s `route@account`, as the limiter
   takes it. `heard` or `ended` on a permit already ended does
   nothing. A permit's `kind` is what was permitted: `Counted` for
   any start on a route declared to take no probe.
2. **`start` is `check` and then the stamp**, one body, so the two
   cannot differ.
3. **Rule 5 reads a restriction from the report's state**, the third
   field of a rule's state where it is above zero.
4. **Rule 8 is one function** that every changing call runs first.
5. **Two adversaries in the simulation**, each a pacer in place of
   the limiter: one asks to start every waiting job at every event,
   one asks at random; each asks for a probe or a counted send as it
   likes. The method sent is the permit's: a HEAD for a probe.
   Under them only the wire checkers judge. Nothing judges whether
   jobs end.
6. **The checkers' one new excuse** is the design's: a counted send
   on an endpoint for which the interlock had heard no report when
   it started. It is excused a refusal and a shared counter, and
   counted apart from pacing-3's excuses. A lane is judged on the
   counters a report had named to the interlock when the send
   started, as invariant 1 says "known to count".
7. **With the limiter as the pacer, the interlock is a veto** in the
   existing batch. Each refusal is counted by its rule and judged
   against the model: one the server would have refused, or one it
   would have taken. The simulation has no ladder between the veto
   and the hand-off, so the gap between `check` and `start` is step
   3's to show.

## Find first

- `git grep -n -E '\.(admit|hand_off|heard|end|head_due)\(' -- crates/acquisition-pacing/tests/sim`:
  the driver's calls, to put the veto between.
- `git grep -n -E 'excus' -- crates/acquisition-pacing/tests`: the
  excuses the checkers allow.

## Done when

- `git grep -n -E 'limiter::|Limiter' -- crates/acquisition-pacing/src/interlock.rs`
  prints nothing.
- Seeds 0 to 999 pass under each adversary, in the default world and
  the mixed one, and the message gives the count of each excuse.
- With the limiter as pacer, seeds 0 to 999 pass with the veto on;
  the message gives the refusals by rule, how many the model would
  have refused, and the mean wait of a job with the veto off and on.
- Each of these is a test that fails with its line of the new file
  taken out, and the message names the line: the 60 s after a
  counted send that brought no report; a blind send taking the lane
  its report names; an open send following its route to new
  counters; a counted send refused on an unlearned endpoint no probe
  has failed on; a hit started before the held report's request and
  heard after it; a rule of another name counted for every account.
- Rule 8: the peak of `held` over a run of 100,000 events is no
  higher than over 10,000; a restriction longer than its window and
  the 60 s each outlive forgetting, each by a test.
- Nothing under `crates/acquisition-daemon` changes.
- The gate is green on the step's tree.

## Not in scope

- Any call from the daemon: `interlock-3`.
- A change to the limiter, where the two differ.
- A change to pacing-3's checkers or excuses beyond decision 6.
- The mutation run's file, a workflow, a registry entry.
- The search of every ordering: `interlock-2`.

## Rules

`TEMPLATE.md`. This machine runs as root: builds, tests and the gate
are run through the wrappers the launch names.

## Report

`TEMPLATE.md`.
