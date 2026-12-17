# interlock-1 — The judge, in the crate, against any caller

Step 1 of `interlock-design.md` (#595), after pacing-3. No production
code calls what it adds.

## Goal

`crates/acquisition-pacing/src/interlock.rs` holds the nine rules of
the design, and the simulation shows that no caller, however wrong,
gets a start past it that the model would refuse or that breaks the
spacing or a lane. The limiter is not that caller here: two
adversaries are.

## Inputs

- `interlock-design.md`, its rules and decisions 1, 3, 4, 5 and 7.
- `audits/test-cost-2026-12/reports/poc-kernel.md`, section 8: the
  three holes of the prototype's first version (a route declared
  alone took unbounded blind GETs; a blind send took its lane only
  from its own report; an unanswered send kept its counters from
  before a remap), and its unbounded memory.
  `poc/acquisition-pacing/src/interlock.rs` beside it was written
  to a stricter rule 6 and is a guide.
- Held: invariant 1; C219, C222, C223 and C32 as the design glosses
  them; C15 (no runtime); C47's spirit: no `unwrap` on a header's
  value.
- CI: as the launch finds it by the template's command.

## Decisions

1. **The interface**, fixed here because `interlock-2` is written
   against it unseen:

```rust
pub enum No { Until(Instant), WhenASendEnds }
pub struct Permit { /* private; no Clone */ }
impl Permit { pub fn counted(&self) -> bool; }

impl Interlock {            // Clone + Eq + Hash, for a search
    pub fn new() -> Interlock;
    pub fn start(&mut self, endpoint: &str, counted: bool, now: Instant)
        -> Result<Permit, No>;
    /// `report` is the answer's parsed policy, or `None` for an
    /// answer with no usable rate-limit headers.
    pub fn heard(&mut self, permit: &Permit, report: Option<&Policy>, now: Instant);
    pub fn ended(&mut self, permit: Permit, now: Instant);
}
```

   An endpoint is `endpoint_key`'s `route@account`, as the limiter
   takes it. If `Instant` will not hash, time is a `Duration` since a
   start the caller fixes, and the report says so.
2. **Rule 5 reads a restriction from the report's state**, the third
   field of a rule's state where it is above zero.
3. **Rule 8 is one function** that every call runs first, so memory
   is bounded by the sends of the longest window, and a test shows a
   long run's state stops growing.
4. **Two adversaries in the simulation**, each a pacer in place of
   the limiter: one asks to start every waiting job at every event,
   one asks at random. Under them only the wire checkers judge: the
   spacing, one a lane from the server's counters, and no refusal but
   an excused one. Nothing judges whether jobs end.
5. **With the limiter as the pacer, the interlock is a veto** in the
   existing batch. Each refusal is counted by its rule and judged
   against the model: one the server would have refused, or one it
   would have taken. The counts are printed.

## Find first

- `git grep -n -E 'fn (admit|hand_off|heard|end|head_due)' -- crates/acquisition-pacing/src`:
  the calls the simulation's driver makes, to put the veto between.
- `git grep -n -E 'excus' -- crates/acquisition-pacing/tests`: the
  excuses the checkers allow, which the adversaries share.

## Done when

- `git grep -n -E 'limiter::|Limiter' -- crates/acquisition-pacing/src/interlock.rs`
  prints nothing.
- Seeds 0 to 999 pass under each adversary, in the default world and
  the mixed one, with no refusal by the server that is not excused,
  and the message gives the count of each excuse.
- With the limiter as pacer, seeds 0 to 999 pass with the veto on;
  the message gives the refusals by rule, how many the model would
  have refused, and the mean wait of a job with the veto off and on.
- Each of the prototype's three holes is a test that fails with its
  fix taken out, and the message says which line each was.
- A run of 100,000 events leaves no more sends and reports held than
  a run of 10,000 does.
- Nothing under `crates/acquisition-daemon` changes.
- The gate is green on the step's tree.

## Not in scope

- Any call from the daemon: `interlock-3`.
- A change to the limiter, where the two differ.
- The search of every ordering: `interlock-2`.

## Rules

`TEMPLATE.md`. This machine runs as root: the gate is run through
the wrapper the launch names.

## Report

`TEMPLATE.md`.
