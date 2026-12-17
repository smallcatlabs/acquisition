I am a Claude model, the same family as the author of this range (Claude Fable 5.2).

- **747259d98^..c4f323e03** (pacing-3, both halves, #594): most of the brief's done-when holds as committed. One line falls short in words: the table of `spec.rs` rows that touch only the limiter leaves one row out (finding 3). The execution lines are not verified: the timings, the reached-state demonstration, the mutation counts and the gate are the author's claims.

## Findings

1. **P2 — `crates/acquisition-pacing/tests/sim/mod.rs:6-13` and `:232-236`; `ladder.rs:104` and `:647-655`. A known daemon fault against C216 is recorded only in a test comment and the commit message, with no issue and no test. The simulation was also changed so that it can no longer show this fault.** (Shape 2: the run is green because it no longer models the daemon.)
   - **The fault.** The daemon's `Closure::over` keeps the routes that were on the lane when the closure was made. Take a route whose first report puts it on a lane after another route's 429 closed that lane. That route is not held by the closure. It goes as soon as the limiter's count frees, which can be inside the restriction GGG reported.
   - **How it was found.** Seed 985 found it against a stand-in that copied the ladder. The stand-in now closes the lane the limiter names, read again at each start, so no seed shows the fault.
   - **What a fix must hold.** The fault itself is the ladder's and out of scope ("Not in scope: … the ladder"), so leaving it unfixed is accepted. But AGENTS.md puts work not done in an issue, and the comment at `mod.rs:232-236` tells the story without naming that issue or a test. The rule a fix must hold: file the issue (or name it if it exists), and have the comment cite it. Better still, keep a stand-in mode that copies `Closure::over` and a kept seed (985) that fails under it, the way `the_mixed_scope_defect_is_on_record` does for #593. Then the fault is on record in the suite and not only in a commit message.
   - **Input and who meets it.** This is upstream input: a GGG 429 whose restriction outlasts its window, followed by a sibling route's first report. That is a rare state of GGG's, but a real account can meet it, and a send into a standing restriction is the kind of violation N10 counts.

2. **P3 — commit c4f323e03, two `retired … held by …` lines. In each, Y holds less than X held.** (Shape 10.)
   - **`n6_n7_different_policies_are_independent`.** The row asserted that a send on one policy waits nothing while another policy's window is full. That property is about not waiting too long.
   - **`n9_new_definition_replaces_old`.** The row asserted that a loosened report admits at once. Same kind of property.
   - **Why Y is weaker.** Both Ys are the simulation's headers checker and seed 52. They refuse a limiter that waits too little. The commit itself says a limiter that waits longer than it must is refused only by the deadline, which is loose. In a world with a reshape, that deadline is `jobs * 4 * cycle()`, hours of virtual time (`mod.rs:831-832`).
   - **Bugs that now pass.** Two hand-made bugs would now pass every test:
     - `wait_for` taking the latest `frees_at` across every policy;
     - a report that keeps the stricter of the old and new limits. That one passes a tightening reshape and fails only the loosening the row tested.
   - **What a fix must hold.** Restore the two rows, or add a timeline that asserts the exact start in each case: a second policy starting while the first is full, and a start right after a loosening report.
   - **Who meets it.** Only a hand-made limiter bug. The retirement met decision 9's evidence (no mutant and none of the 32 hand bugs lost); the gap is in what the Y lines claim.

3. **P3 — commit c4f323e03, "Every other test of `spec.rs` drives the choke point or reads no limiter". This is not true.** (Shape 1.)
   - **The counterexample.** `generated_headers::a_generated_header_set_parses_within_its_caps_and_the_limiter_survives_it` (`spec.rs:4917`) reads only the pacing crate. It uses `Policy::parse`, `parse_retry_after`, `Limiter::observe` and every view in `read_all`, and drives no choke point.
   - **The effect.** It appears in neither the retired list nor the 28 kept, so the done-when line "the message's table has each `spec.rs` test that touches only the limiter" is short by one row.
   - **What a fix must hold.** One kept line with its reason, which is decision 10: the grammar stays.
   - **Who meets it.** Words only.

4. **P3 — `decisions/network.md`, the Pinned of C219 ("the `c219_` tests"), C222 ("the `c222_` tests") and C223 ("the `c223_` tests"). These shrank silently.** (Shapes 3 and 7.)
   - **What was retired.** Two `c219_`, three `c222_` and one `c223_` rows went to the simulation and the timelines.
   - **What no Pinned names.** C33's Pinned names `sim/seeds.rs` and the timelines. Neither does any of these three rulings' Pinned lines, although the retirement lines say the simulation and the timelines now hold the spacing at the limiter and a moved route's lane.
   - **Effect.** A reader of C222 who looks for what holds "none started in the last 200 ms" at the limiter finds a shorter list and no pointer to the simulation.
   - **What a fix must hold.** Each ruling whose rows went names the simulation's test, or the timeline, that now holds its part.

5. **P3 — `.cargo/mutants.toml:49-53` still says "A mutant the tests can be made to tell apart is pinned as a test instead (in `ratelimit/tests/spec.rs`, …)".** (Shape 3.)
   - **Why it is stale.** The brief's goal and `seeds.rs:7-8` now say a finding about pacing is a seed, a model rule or a timeline. For a mutant of `crates/acquisition-pacing/src/*.rs`, the listed home is no longer the first one.
   - **What a fix must hold.** The sentence names the kept seeds and the timelines beside `spec.rs`.
   - **Who meets it.** Words only.

6. **P3 — `crates/acquisition-pacing/tests/sim/seeds.rs:72-76`. `SIM_SEEDS=0` (with `SIM_FROM` unset) underflows at `from + count - 1`.** (Shape 4.)
   - **What happens.** A debug build panics with an arithmetic-overflow message that says nothing about the variable.
   - **What a fix must hold.** Refuse a count of 0 with a message naming `SIM_SEEDS`.
   - **Who meets it.** Only a person typing it.

## Cases the brief accepts

- **An excuse with no time limit.** The refusal checker excuses a 429 after any foreign hit, reshape or remap later than the last report the limiter had heard when the send started, even one no longer inside any window. This is decision 2's wording, taken as written. Its cost: a limiter error that follows a fault and a run of report-less answers is excused. That is fault-heavy worlds only.
- **#593 left unfixed.** The mixed-scope defect stays behind `SIM_MIXED` with seed 28 on record (decision 8).
- **A HEAD counted as a send.** No seed catches this, only rows that drive the choke point. The commit says so; decision 9 allows it.
- **Reading 5 (a HEAD inside a restriction) is counted under the one over.** It is met only on an endpoint no report has reached. The commit states this under decision 7.
- **Every send ends as opening, so the simulation has no block or 401.** The row `c223_a_heads_end_opens_its_route_and_its_report_teaches_without_counting` is kept for exactly that reason.
- **The timelines take `acquisition-client/tests/harness/diff.rs` by `#[path]`.** This is the protocol's and the search crate's practice, which decision 6 names.
- **Leaving the ladder's fault itself unfixed** ("Not in scope"). Finding 1 is only about where it is recorded.

## What I did not check, and why

- The mutation counts, the 32 hand bugs, the timings, the twelve-edits demonstration, the 100,000-seed claim and the gate are execution claims in the message: not verified.
- I did not read `tests/model/`, which is pacing-2's and unchanged here, beyond what the simulation calls. Whether the model's 429 and Retry-After match the claims is pacing-2's review.
- I did not check whether an issue for the ladder fault (finding 1) exists on GitHub. The tree is read-only and offline to me, and the commit names none.
- I did not check that the weekly step runs in CI. The commit says it has not.
- I did not check the timeline goldens column by column against a run. I read them against their tests' assertions and the source, and every changed golden is new and explained by `timeline.rs`.

## Nitpicks for cases unlikely in practice

Findings 3, 5 and 6, and finding 2 in so far as it needs a hand-made bug.

## About the brief and this prompt

- The brief's "Find first" awk prints 0 for every test of `spec.rs`, because the helpers that drive the choke point there are named `parked_over`, `answering` and the like, not `parked_choke`. It cannot sort the rows as it promises. The census had to be made by eye, which is how finding 3 slipped through.
- Decision 9 judges a retirement only by mutants and hand bugs, both of which mostly make a limiter wait too little. A line saying that rows asserting no wait (a zero or an exact start) need a timeline or an exact assertion as their Y would have prevented finding 2.
