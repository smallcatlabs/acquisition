Reviewed by a model of the author's family (a fresh Claude subagent, Opus): Codex is not installed in the cloud container this step ran in, and no model of another family was available there.

- 9bec22757, the fix round answering `roadmap/reviews/search-reference-check-898b0722e.md`: its done-when mostly holds. Each of the six findings is either fixed under the one rule the message states, or named as not taken with a reason. One fix is only part done: finding 6's move to cite a ruling cites C98 for the asks, which C98's text does not cover (finding 1 below). Whether the gate is green and whether the test counts are right are not verified, since I ran nothing.

**Findings**

1. P3, shapes 7 and 1. `crates/acquisition-search/clippy.toml:8` and `crates/acquisition-search/tests/common/mod.rs:232–237` (the `held_afresh` doc) cite C98 for where an answer is held to the answer read afresh. C98's rewritten *Pinned:* clause (`decisions/search.md:19`) names only `held_to_fresh`, which is the corpus check.
   - Concrete reading: a session that follows the `(C98)` in clippy.toml to learn which tests answer twice finds a sentence about loads only. The asks' rule is still stated in full only in the test comments.
   - Rule a fix must hold: C98's pin also names the tests' door (`common::answered`, `read_back`, `on_workers`) and says it holds an ask afresh in a test that holds a world whole (`generated::held_whole`). Otherwise those two comments drop the C98 citation.
   - Who meets it: a session reading the citation, every time it reads it. Words only.
   - Input class: none (test-harness text).

2. P3, shape 3. `audits/test-cost-2026-12/reports/search-reference-check.md:39`: the table row "**what is now on the branch** (R0) | 45.2 s | 169 s" now describes 898b0722e, not the branch.
   - The branch now also holds `generated_routes`' world. It was re-timed at lines 145–146 (40.5–47.5 s, 155–174 s summed), and the row was left standing.
   - Fix rule: relabel the row as the form 898b0722e committed, or give it the re-timed figures.
   - Who meets it: a reader of the audit record. Words only.

3. P3, shape 10 (structure over discipline). Nothing structural stops a generated world from being built without `held_whole`, the shape this round's finding 1 came from.
   - `tests/generated_routes.rs:189–235` still copies `generated::fixture_with_store`'s world builder by hand and gained the call only by discipline. The next generated file to copy it will be unheld again, silently.
   - `generated::hold_asks` (`tests/common/generated.rs:2722`) stays `pub` although only `held_whole` calls it. So a test can set the mark without holding a world, against the `held_afresh` doc's "In a test that holds no world whole nothing is held".
   - Fix rule: make `hold_asks` private to `generated`. Optionally build `generated_routes`' world through one shared builder parameterised on its names, so a generated world has one constructor that ends in `held_whole`.
   - Who meets it: an agent adding a generated test file, rarely. Loss of coverage in the gate, not a wrong answer.

**Cases the brief accepts**
- A hand-written test's own loads and asks are no longer held (decision 4, R0). Both corrected `retired … held by` lines hold less than X by design. The report states that cost ("thin… two faults"), correctly.
- The kept.rs loads that review finding 3 listed are not wrapped in `held_to_fresh`. The message names this as not taken because wrapping them is out of the brief's scope, and says the `every_load_over_a_moving_store_is_the_reference_whatever_was_kept` proptest still holds loads from kept bytes. The words that claimed more are gone, so this is no finding.
- The `clippy.toml` citation of `roadmap/briefs/layout-5.md` stays. It predates the step and the message names it as standing.
- The product doc comments under `src/` are left stale (decision 8). The report lists them.
- C98's *Pinned:* clause was edited in a rulings file. That restates where the pin runs and does not change the ruling's rule.

**What I did not check, and why**
- That the 556 tests pass, that the planted `h12` now fails 12 tests (including `c93_a_count_by_a_number_routes_every_bucket_to_what_it_counted`) and `m061` 15, the timings, and the gate. The prompt forbids running anything.
- Whether proptest ever runs a case on another thread in this crate, which would lose the thread-local mark. I found no `timeout` or `fork` in the tests, so I take it as unlikely, but not verified.
- I did confirm by reading that `generated_routes`' `run` asks through `common::answer` → `answered`. So its asks are now held from the fixture on, not only its load.

**Nitpicks for cases unlikely in practice**
- All three findings: 1 and 2 are wording only, and 3 is a guard against a future file.

**About the brief, the plan or this prompt**
- The brief's decision 5 says "the doc comments say what holds now" but names no ruling to hold where the asks are checked. That is why this round had to find a C-id for it, and found one that covers only half.
- The prompt's fix-round rule ("each finding … fixed by one rule and pinned") does not say how to judge a finding that is words only and has nothing to pin. I judged those by their text.
