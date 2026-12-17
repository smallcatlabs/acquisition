I am a Claude model, the same family as the brief's author.

- `roadmap/briefs/pacing-4.md` at `9b2705ecd`: a builder could start from it, but would likely stop, or guess, at three places first: what C219's words mean once a lane holds more than one count (finding 1), how a send's end finds its states (finding 2), and a gate failure the brief does not foresee (finding 3).

## Findings, most severe first

1. **Inputs ("No registry entry changes") against C219, the lane's count. Changes what gets built.**
   - **What is wrong:** the brief separates a lane (C222, one send unanswered) from the states that pace it. C219's text and the limiter's module doc treat these as one thing, and the brief never says how it reads C219 instead.
   - **The reading that shows it:** C219 in `decisions/network.md` says "A lane's count is its last report plus every send since … a report from a request older than the held one's is dropped". After decisions 1 and 3, the bare lane of a mixed policy holds several reports at once: the shared part's report can come from B's newer request while A's part keeps A's older one. The limiter's doc (`limiter.rs:9-12`, the C18 bullet) says "a lane is the key a policy's state is kept under". The brief's own rule is "if the build finds one [registry entry] must [change], stop and report". So a builder who reads C219 literally stops.
   - **Smallest change:** add a sentence under Decisions saying how C219 is read: its count and its drop rule apply to each state, and a lane's wait is the latest of its states' waits. Either get the owner's word that C219's text stands under that reading, or draft the one-line clarification and take it to him before the brief is committed.

2. **Decisions 2, 3 and 6: a send's end, and the ETA's synthetic report. Changes what gets built.**
   - **What is wrong:** the first thing a builder must guess is how `end` finds the states a send counted on. Decision 2 keeps `Unanswered.lane` "in its meaning". Decision 6 says the end calls the one derivation.
   - **The reading that shows it:** today `end` answers the send in `send.lane`, the lane recorded at hand-off (`limiter.rs`, `Limiter::end`). The send was pushed into the states the derivation gave at hand-off. If a report moves the route before the send ends, deriving again at the end gives other states. The send is then never marked answered where it was counted, and the pacing basis never moves there.
   - **A second guess on the same path:** `simulate` builds one synthetic report from `lane_alone` and `policy_for`, which copy a single `PolicyState`. The ETA then needs a report that joins the shared part's rules and the account part's rules. Neither decision says how.
   - **Smallest change:** state the mechanism for both:
     - Either record the states at hand-off, or have `end` mark the send answered by its id in every state whose sends since hold it.
     - `lane_alone` copies every state the endpoint counts on, and the synthetic report is the union of their `report_at`.

3. **Find first and Done when: the gate's excluded-mutant line. Changes what gets built.**
   - **What is wrong:** the step will move a line that the gate pins by its line number, and the brief never names that line.
   - **The reading that shows it:** `.cargo/mutants.toml` excludes `'limiter\.rs:592:23: replace > with >= in Limiter::take$'`. `sed -n 592p` at the commit gives `if id > state.report {`. `tools/arch-check.sh` check 16 (C200, an excluded mutant's line) fails the gate when a listed line moves or its code changes. Decision 3 rewrites exactly this comparison, once per state.
   - **Smallest change:**
     - Add a Find-first line: `grep -n 'limiter' .cargo/mutants.toml`.
     - Add to decision 3: the exclusion is read again against the split `take`, and its reason still holds per state ("each send's headers are heard once"). Its pattern is moved, or the tie is pinned instead.
   - **Same section, the mutants line:** it says ``cargo mutants -p acquisition-pacing` (the config's run)``. That is two different runs: the config's run is a bare `cargo mutants`, with `test_package` naming three packages. "The lines the step changed" points to `--in-diff`. Name one command.

4. **Done when: decisions 4 and 5 are pinned by nothing. Changes what gets built.**
   - **What is wrong:** every done-when line can be met while a quote's ETA reads only the shared part, and while the dropping of decision 4 is absent or wrong.
   - **The reading that shows it:**
     - The simulation's checkers read the model, never the limiter's views (`tests/sim/mod.rs`, module doc).
     - The generator never changes a policy's scopes: "A reshape keeps its policy's rule names" (`generate.rs`). So no seed reaches decision 4's case.
     - No other done-when line names a test for either decision.
   - **Smallest change:** add a done-when line: `spec.rs` rows pin, on a mixed policy with two accounts,
     - the `statuses` rows (one shared row, one row per account, with their endpoints);
     - `project`/`eta_for` for an account whose `Account` window is full;
     - a newer report without an `Account` rule removing that account's part.

5. **Decision 8: "its seed joining the kept seeds". Changes what gets built (small).**
   - **What is wrong:** seed 28 (`MIXED`) is already in the gate's batch of seeds 0 to 999, so it does not belong among the kept seeds.
   - **The reading that shows it:** `seeds.rs` says `KEPT` holds "Seeds past the gate's thousand, each kept for the fault it catches that no seed under 1,000 does". Putting seed 28 there runs it twice and breaks that list's stated rule.
   - **Smallest change:** drop the clause. The retirement line reads `retired the_mixed_scope_defect_is_on_record; held by every_seed_holds_and_the_batch_reaches_every_state (seed 28)`.
   - **A related risk to name:** removing the exclusion changes the world of any kept seed that has a mixed policy. Seed 1329 is kept for "a HEAD's report on a lane that already holds a count". Its world may change, and with it what it catches. Add: the builder shows seed 1329 still catches the fault it is kept for, or keeps another seed that does.

6. **Decision 7: what the retired test also pinned. Changes what gets built (small).**
   - **What is wrong:** decision 7 lists only the mixed-scope property for the replacing row, but the retired test pins more.
   - **The reading that shows it:** `mixed_scope_and_accountless_sends_use_the_shared_state` (`spec.rs:4204`) also asserts:
     - an accountless send on an `Ip` policy is keyed `character-list-request-limit`;
     - `split_endpoint_key`'s two cases.
   - **Smallest change:** the new row keeps those assertions, or the `retired X; held by Y` line names what holds them (C154, a test retired by a commit that names its holder).

7. **Done when, the reached-state line: the state can be met without reaching the defect. Changes what gets built.**
   - **What is wrong:** decision 8 adds a state to the reached-state list, but nothing says what that state is. It could just be "a world with two accounts on a mixed policy". That is a property of the world and proves no seed exercised the defect.
   - **Smallest change:** name the state as the defect's path: "an `Account` window full on a mixed policy while another account's send starts". The sim `see`s it where it starts that send.

8. **Decision 4: the decision's title and its body disagree. Changes what gets built (small).**
   - **What is wrong:** the title says "A state no report names any more is dropped". The body drops only the reporting account's part.
   - **The reading that shows it:** B's newer report has no `Account` rule. B's part goes, but A's `p@A` stays and keeps pacing A on a rule GGG no longer reports. That errs only toward waiting too long, but the builder must guess whether to drop every account's part.
   - **A second guess, in the other direction:** `p@A` is both the account part of a mixed policy and the whole state of an all-`Account` policy. When a policy goes from mixed to all-`Account`, A's part becomes A's whole state and its lane moves to `p@A`. Say this is intended.
   - **Smallest change:** one sentence covering both cases.

9. **Find first, the sweep command: it misses the old rule's main statement. Wording.**
   - **What is wrong:** the second command misses the limiter's own C18 bullet.
   - **The input that shows it:** `limiter.rs:9-12` says "per account where every rule of the policy is `Account`'s". The command's patterns do not match it.
   - **Smallest change:** add `every rule of the policy` and `mixing .Account` to the pattern. Also add `git grep -n 'lane.s count\|on the lane since' crates/acquisition-protocol`: the doc of `PolicyStatus.sends_since` says "the sends started on the lane". That is a doc comment, not a wire type, so it may change.

10. **Decision 9: the comparison can be wider, and its mechanism is unnamed. Wording.**
    - **The input that shows it:**
      - The generator's exclusion is `accounts.truncate(1)`, which draws no random number. Worlds with no mixed policy, and mixed worlds with one account, are generated the same before and after. So the brief's reason ("the generator's change moves what a seed generates") holds only for mixed worlds with several accounts.
      - The trace logs only starts, answers, hits and ends, no lane names (`sim/mod.rs`, the `log` calls). A one-account mixed world should give the same trace too.
      - No command writes a batch's traces. `one_seed` prints one seed at a time.
    - **Smallest change:**
      - Compare every world that has at most one account on a mixed policy.
      - Name the mechanism: an uncommitted test that writes `sim.trace` for seeds 0 to 999 to the scratch directory, run before and after.

11. **Decision 5: the `headers` field of a split row is undecided. Wording.**
    - **What is wrong:** an account part's `rules` will be a subset of the report, but `raw` holds every rule's headers, so the row's `headers` and `rules` would disagree.
    - **Smallest change:** say which raw headers each part keeps.

12. **Inputs: the last push's CI is missing. Wording.**
    - **What is wrong:** `TEMPLATE.md` requires each gate's last run on `main`, by its id and conclusion. The brief names none.
    - **Smallest change:** add the three run ids and their conclusions, or say none applies.

13. **Not in scope: three things a builder will be drawn to. Wording.**
    - **A 429 on one account's `Account` window closes the shared lane for every account.** By decision 2 this is the ladder's, but the builder will see it in the simulation's mixed worlds.
    - **A second account's first send on a mixed policy goes on its own lane until its HEAD answers.** It shares the `Ip` counter with an unanswered send there. The sim excuses this as "an overlap at discovery", and it will now be reached more often.
    - **The orphaned state a scope change leaves on the remap path** (`audits/semantic-model-2026-11/README.md`, the policy-state-key row). Decision 4 takes part of it; say whether the rest is in scope.

## What I did not check

- I built, ran and measured nothing, as instructed. So these are untested:
  - whether `SIM_MIXED=1` fails only on seed 28;
  - whether seed 1329's world holds a mixed policy;
  - how long the mutants run takes;
  - whether any golden outside `spec.rs` changes.
- I could not fetch issue #593. I read it from the text given at launch.
- I did not read the daemon's `ratelimit/tests/spec.rs` beyond the retired test and the three `.policies` readers, which index `character-list-request-limit`, an all-`Account` policy, and should be unaffected. Nor did I read `interlock-design.md` or the #594 brief.
- I did not check CI runs, since the brief names none.

## Form and prompt

- The standing prompt's step 4 asks to run the Find-first commands. The last one is `cargo nextest`, which this review was told not to run, so its finding (finding 5's seed) rests on the test's own comments.
- The brief names the step that carries the commit ("pacing-3's simulation") but not pacing-3's close commit. I had to read the tree to learn what that step left.
