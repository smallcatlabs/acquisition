Reviewed by a model of the author's family (Claude Opus), no outside reviewer being installed (C177).

- `roadmap/briefs/interlock-1.md` at `b40ccaa6b`: a builder could not start from it as it stands. Three things stop it. Its interface is fixed for `interlock-2` but cannot be searched. Its done-when for the adversaries cannot be met under the design's rule 6 without an excuse it does not name. And it builds the design's rules 2, 4, 6 and 8, which let refused sends through (see that review).

## Findings

1. **Decisions, decision 4, and the done-when "no refusal by the server that is not excused": under the design's rule 6, a free adversary produces refusals and lane overlaps that no named excuse covers.** Changes what gets built.
   - The first adversary asks to start every job at every event. Rule 6 lets it send a counted GET on any route no report has named, provided it is alone on that route.
   - In the mixed world, or wherever two routes share a counter, that GET lands on a full or busy counter. The "one a lane from the server's counters" checker and the 429 checker both fail.
   - pacing-3's checkers (its decision 2) excuse only a foreign hit, a reshape, a remap, and C219's one over.
   - The prototype's own strict check ("Behind the interlock, no 429 is excused while the server keeps its word", `poc/.../tests/sim/mod.rs` near line 580) was written for the stricter rule 6. This brief points at that file as a guide.
   - Smallest change: name the excuse this step uses for a send on an endpoint no report had named. Also say that the lane checker counts only counters a report had named to the interlock (invariant 1's "known to count"). Or build the design review's finding 1 (a counted send on an unlearned route only after its HEAD failed), which shrinks that excuse to the discovery overlap.

2. **Decisions, decision 1 (the interface): `Permit` is neither `Clone` nor `Hash`, and `interlock-2` must fork and hash states that hold permits.** Changes what gets built.
   - `interlock-2`'s decision 1 is "a depth-first search with a visited set over the pair of the model's state and the interlock's". Its decision 3 branches each send's fate.
   - Each branch needs a copy of the sends in flight, and each send in flight is a `Permit` that `heard` borrows and `ended` consumes.
   - With no `Clone`, the search can only replay every path from the root. With no `Hash`, the visited set cannot key on what is in flight.
   - The brief fixes this interface precisely because `interlock-2` is written against it unseen.
   - Smallest change, either of:
     - a test-facing `fork(&self, &[&Permit]) -> (Interlock, Vec<Permit>)`;
     - make `Permit` an id with `Clone + Eq + Hash` here, have `ended` on an id it no longer holds do nothing, and leave "one permit, one send" to step 3's non-`Clone` `Started`.

3. **Decisions, decision 1: `start` has to be asked at the handoff instant, and a permit the ladder then refuses has no way back.** Changes what gets built.
   - The design's decision 2 asks before the ladder and before `begin`. `Lanes::step` reads the start after both (see the design review, finding 5).
   - The interface fixed here then cannot be met in step 3 without a call it lacks: a pure `check` beside `start`, or a `withdraw` for a permit that never reached the transport.
   - Smallest change: add `check(&self, endpoint, counted, now) -> Result<(), No>`, and have `start` stamp the handoff instant.

4. **Decisions, decision 3 (forgetting), and the done-when "a run of 100,000 events leaves no more sends and reports held than a run of 10,000 does": the line pushes toward the forgetting that breaks rules 5 and 6.** Changes what gets built.
   - The rule as written drops a report before its restriction ends, and drops a send that has no counters before its 60 s (design review, finding 2).
   - Nothing in the interface reports what is held, so the line needs an accessor the brief does not name.
   - "At the end of the run" can be met by a run that drains to idle while its peak grows without bound.
   - Smallest change:
     - name a `held(&self) -> usize`, or `Debug`, for the test;
     - measure the peak, not the end;
     - add a done-when line that a restriction longer than its window, and rule 6's 60 s, each survive forgetting, each with a test.

5. **Decisions, decision 4: what an uncounted start puts on the wire is not said.** Changes what gets built.
   - The adversaries "ask to start" jobs, but `start` takes `counted` from the caller.
   - A pacer that passes `counted = false` and then has the model answer a GET bypasses rules 4 and 6. A pacer that sends a HEAD on league is counted (N39).
   - Smallest change: in the simulation, the method follows the permit (uncounted means HEAD, counted means GET or POST). An adversary that may lie about `counted` is out of scope, and the brief should say so, naming step 3's permit-decides-the-method.

6. **Done when: "each of the prototype's three holes is a test that fails with its fix taken out".** Wording.
   - Hole 1 was "a route declared alone took unbounded blind GETs". The design has no declared-alone route, so that hole has no fix to take out.
   - Name what it becomes: rule 6's 60 s hold after a counted send with no report.
   - The prototype's "fix" lines are in `poc/`, not in the new file. "Which line each was" should mean the new file's line.

7. **Find first, the first command: it reads `src`, where the limiter defines these functions, not where the simulation's driver calls them.**
   - The regex `fn (admit|hand_off|heard|end|head_due)` also matches `fn endpoint_key` and `fn endpoint_state`. At `b40ccaa6b` against `audits/test-cost-2026-12/poc/acquisition-pacing/src` it prints `endpoint_key` and `endpoint_state` beside the five intended. The driver's calls are at `tests/sim/mod.rs:529,672,674,731,822,882` there.
   - Smallest change: `git grep -n -E '\.(admit|hand_off|heard|end|head_due)\(' -- crates/acquisition-pacing/tests/sim`.
   - Wording.

8. **Decisions, decision 1: "If `Instant` will not hash".** Wording.
   - `std::time::Instant` is `Hash`. The open question is that a search cannot make an `Instant` from a tick count except as base plus `Duration`, while the model takes `Ms`.
   - Say the search fixes one base `Instant` and adds ticks, or take `Duration` now.

9. **Not in scope is missing:**
   - changes to pacing-3's checkers and excuse counters, which the adversaries share and which finding 1 will tempt;
   - adding the interlock to `.cargo/mutants.toml` or a weekly workflow;
   - a registry entry for the nine rules.
   
   Each is a place a builder will go. Wording.

10. **Done when, "with the limiter as pacer, seeds 0 to 999 pass with the veto on": this cannot catch the design's spacing fault.** Wording.
    - The simulation has no ladder or `begin` between the veto and `hand_off`, so the veto's `now` and the handoff are one instant.
    - Say so, so that step 3 owns it.

## What I did not check

- I did not run either find-first command against the crate. `crates/acquisition-pacing` does not exist at `b40ccaa6b`, so I ran the first one against the prototype under `audits/` as the nearest stand-in.
- I did not check that pacing-3's checkers, once built, name their excuses as its brief says.

## Form and prompt

- The interface block is the one place this brief fixes a mechanism for another unseen author, and it is where the most serious finding sits. A brief that fixes an interface for a blind consumer could be asked to name the consumer's operations (fork, hash, replay) beside it.
