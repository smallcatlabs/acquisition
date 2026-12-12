# lane-name — A lane's name has one owner, and each reader asks it under one hold

Builds #549, less its "turn" half: `JobTurn` went when the
dispatcher's pass became the one place a job's request starts (C226,
one start). What is left is the estimate's grouping, the quote's two
reads and the name's three derivations.

## Goal

"Which rate limit is this route on" is answered by one function, and
every reader that groups jobs by it does so under one hold of the
limiter's lock. A waiting job's ETA then counts every job ahead of it
on its rate limit, whichever route each is on, and a quote's scopes,
its queue counts and its projections are one reading.

## Inputs

- C222 (one send in flight per rate limit); C226 (one start: the pass
  reads every lane under one hold); C219 (a lane's count); C216 (a
  closure: an estimate starts at its end, and has none while its trial
  is out); C40 (the quote reserves nothing); C18 (a route with no
  learned policy is its own lane).
- `crates/acquisition-daemon/src/daemon/dispatch.rs`, `Daemon::pass`:
  the shape to copy. `shared`, then `self.choke.lanes()`, then every
  lane read from that guard.
- The issue: `gh issue view 549`.
- CI on `ed0886d32`: Gate (Linux) 49037436298 and Gate (Windows)
  49037436360, both success.

## Decisions

1. **The owner is `Limiter::lane_of`.** It becomes `pub(crate)` and
   stays the borrowed `&str` it is. `Limiter::lane` takes its key from
   it. `Lanes::key` returns it. The free `lane_key` and
   `ChokePoint::serial_key` go, with no successor: a caller that wants
   a lane's name holds a `Lanes`.
2. **A reader that compares lanes holds one `Lanes`.** The lock is not
   re-entrant, so what such a reader asks of the limiter moves onto
   `Lanes` (the projection, the positions' estimates) and the
   `ChokePoint` method of the same name goes where the move leaves it
   no production caller. Lock order is the pass's, `shared` before the
   limiter, everywhere.
3. **`waiting_etas` counts ahead by lane and estimates by route.** The
   walk's "passed" count is keyed by the lane's name; the estimate for
   a job is still its own route's simulation at that count, since a
   closure is held over routes and two routes of one lane can start
   from different instants. One simulation a route, as now, never one
   a job.
4. **The quote takes `shared`, then one `Lanes`, once**, and builds
   its scopes, its queued counts and its projections inside that hold.
   Its account resolution stays before the hold as it is.
5. If the pass, the estimate and the quote then show one walk written
   three times ("the jobs in order, each with its lane"), write it
   once as a plain function they call. If they do not, leave them:
   no trait, no new type, for a shape that is not there.

## Find first

- `git grep -n 'serial_key\|lane_key\|lane_of\|\.lane(' crates/acquisition-daemon/src`:
  every derivation and its callers.
- `git grep -n 'etas_for\|eta_for\|\.project(' crates/acquisition-daemon/src`:
  who locks the limiter for an estimate, tests included.
- `git grep -n 'waiting_etas\|\.lanes()' crates/acquisition-daemon/src`:
  each caller, and whether one already holds a `Lanes`.
- `git grep -ln 'eta_seconds\|queued_ahead' crates/*/tests crates/*/src`:
  the tests and goldens that read an estimate.

## Done when

- `git grep -n 'serial_key\|fn lane_key' crates` prints nothing, and
  the lane's key is derived in one function.
- A daemon test with two routes that have learned one policy and a
  waiting job on each shows the later job's ETA counting the earlier
  one. It fails on the parent commit.
- The quote locks the limiter once: no `self.choke.` call in
  `daemon/quote.rs` takes the limiter's lock but `lanes()`.
- No wire shape and no golden changes. A golden that does change is
  read as what a user now reads, and the commit message says why.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- The dispatcher's sleep and a refresh's re-ask (#551), next.
- What a quote says or how an ETA is simulated: only who is counted.
- `ChokePoint::check` and `eta_for`, both `cfg(test)`: leave them
  unless decision 2 moves what they call.

## Rules

`TEMPLATE.md`. Also: do not push; no closing keyword in a commit
message; run the gate in the foreground, a new log file each run, in
your scratch directory.

## Report

`TEMPLATE.md`. Before building, say if a decision above has a fault.
