Reviewed by a model of the author's family (Claude Opus), no outside reviewer being installed (C177).

- `roadmap/briefs/pacing-3.md` at `b40ccaa6b`: a builder could start the simulation (decisions 1 to 6) as it stands, but not the retirement (decision 8) or the mixed-scope fix (decision 7). Four of their outcomes are left to the builder to guess, and two of those guesses would turn a standing check red.

**Findings, most severe first**

1. **Decision 8 and Done when: the weekly mutation run would turn red.** Taking rows out of `spec.rs` leaves the weekly mutation run judging the limiter with tests that no longer catch what those rows caught, and the brief neither changes that judge nor takes its mutants as the evidence. The reading: `.cargo/mutants.toml` says "Each mutant is judged by the daemon package's own tests", and `test_package = ["acquisition-daemon", "acquisition-transport"]`. `.github/workflows/weekly.yml` fails a shard on any missed mutant (`test ! -s mutants.out/missed.txt`) across "the 427 mutants over invariants 1 and 2". Invariant 3's *Pinned* names that run. After pacing-1, the limiter's mutants are still judged only by the daemon's tests, and the simulation lives in `acquisition-pacing`'s tests, which `test_package` does not list. A row retired because 15 hand-made bugs show the simulation holds it can be the only killer of one of the 427 machine-made mutants. Nothing in the gate would show this; the next Monday's run would. Smallest change: (a) add `acquisition-pacing` to `test_package`; (b) make decision 8's evidence the `cargo mutants` set over the pacing crate's files, judged by the pacing crate's tests plus what stays of `spec.rs` (about 1 to 2 s a mutant, per the prototype report's section 7), with the hand bugs as extras; (c) add a done-when line that no mutant the base caught is missed. **Changes what gets built.**

2. **Decision 8: retiring `pacing_table` means editing an invariant.** Invariant 2's *Pinned* ticks `pacing_table` (`AGENTS.md:43-44`), and C219's *Pinned* names it too. `tools/bothy.py`'s `check_pinned` fails on a ticked name the code no longer has, so retiring the row forces a rewrite of the invariant's *Pinned*. Invariants are in the owner's classes (C170, who decides). The brief drafts no such line. The same row is also the only thing that catches the prototype's M11, an equivalent mutant under C222 (`poc-kernel.md`, section 4). Decision 8's rule would keep the row for M11. The mutants file's own rule would instead remove the unreachable branch ("that code is removed"). The brief does not say which applies. Smallest change: (a) say that rows an invariant's *Pinned* ticks stay, or add the new invariant 2 *Pinned* to the drafts; (b) say what happens to a mutant only an unreachable state shows (keep the row, or delete the branch with its own `retired … held by` line). **Changes what gets built.**

3. **Decision 7: the fix names how state is keyed, but not what a mixed policy's lane is.** Today a lane is one string, the policy's state key (`Unanswered.lane` in `limiter.rs`), and both C222's busy rule and the ladder's closure (C216) are keyed by it. Under "each rule keyed by its own scope", a send on a mixed policy counts against an `Account@a` group and a shared `Ip` group. The brief does not say:
   - whether account b's send is busy while a's is unanswered, which invariant 1 ("known to count against the same rate limit") and decision 2's counter-based checker would both require;
   - which lane a 429 closes;
   - how a `Client`-scoped rule is keyed (N8 names that scope; the C18 draft names only `Account` and `Ip`).

   #593 itself offers two mechanisms ("gate a send on both its own lane and the `Ip` part, or take the max per rule"). This is the first thing a builder would guess. Smallest change: one paragraph in decision 7 that names the lane of a mixed policy, what it is busy on, what a 429 on it closes, and the keying of any scope other than `Account`. **Changes what gets built.**

4. **Decision 7 against decision 8: the order of the fix and the measurement is not set.** The #593 fix rewrites `policy_state_key`, which is the text the prototype's M13 patches (`data/mutants/mutate.py`: `let all_account = …`). The base's catch record is also taken against the old keying. So "No bug the step's base caught is missed by all three" compares limiters that differ. Smallest change: land the #593 fix as its own commit first. Measure the mutation table on that commit, against the full `spec.rs`, with M13 restated for the new keying. **Changes what gets built.**

5. **Decisions 2 and 5 against pacing-2's decision 5: no rule for a seed that fails on one of the model's readings.** pacing-2 has the model take "the one that refuses more" wherever a claim has two readings. The gate's seeds must pass. "Changing the model to agree with the limiter" is out of scope, and so is changing what the limiter admits outside #593. So a fixed seed that fails only on such a reading leaves the builder three options and no rule to choose between them: a new excuse, a generator that avoids the world, or a stop. The done-when line only asks for the difference to be listed. Smallest change: say that such a difference becomes a counted excuse named by its claim, or leaves the world out of the generator with a comment naming the claim (pick one), and is filed as a `trigger:ruling` issue when the limiter's reading is the one in doubt. **Changes what gets built.**

6. **Decisions 8 and 9: the brief does not say where the remaining `spec.rs` rows live.** pacing-1's "Not in scope" defers "Moving or splitting `spec.rs`, and narrowing what decision 2 opened" to pacing-3. This brief rules neither. The prototype suggests the grammar and ETA rows "move into the kernel crate as small tables, where they build in seconds". Whether they move decides how much of decision 9's narrowing is possible, since items they read stay `pub` while those rows stay in the daemon. Smallest change: one decision that either moves the rows that touch only the limiter (grammar, ETA) into `acquisition-pacing`'s tests or keeps them where they are, plus a "Not in scope" line for the other option. **Changes what gets built.**

7. **Done when: every line can be met while missing the goal.** A builder can build the simulation with broad excuses, retire no row, leave #593 alone and narrow nothing, and still meet every line ("Each retired row has its line" holds for zero rows). No line checks that decision 4's twelve states are reached, that decision 7's keying and its rewritten test landed, or that decision 9 narrowed what it opened. Smallest change: add these lines:
   - the seeded test names its reached-state list and fails on a missing one;
   - `mixed_scope_and_accountless_sends_use_the_shared_state` (renamed) pins per-rule keying, and the mixed world is in the default batch;
   - `git grep -n 'pacing-3' -- crates/acquisition-pacing/src` prints nothing for a retired row's item;
   - the message names each row considered and kept, with the bug that kept it.

   **Changes what gets built.**

8. **Find first, first command: it does not separate tests from helpers, or tests from each other.** At `b40ccaa6b` the `fn` grep counts 146, which includes helpers; the file has 78 tests (`git grep -n -E '^\s*#\[(tokio::)?test' -- …/spec.rs | wc -l`), plus a proptest inside `proptest!`. `git grep -c 'parked_choke\|ChokePoint'` prints one count for the whole file (32), not one per test, so it cannot show "which rows touch only the limiter". Smallest change: give a command that lists each `#[test]`/`#[tokio::test]` function with whether its body names `ChokePoint` or `parked_choke`, for example an `awk` over the file between test attributes. **Wording.**

9. **Find first, second command: the search scope is too narrow.** It searches only `AGENTS.md decisions .cargo tools`. It misses `.claude/skills/live-run/SKILL.md:59`, which tells a live run that its ledger row "is what `…/spec.rs`'s test table cites", and it misses code comments under `crates/` that name a test that may retire. The prefixes cover `pacing_table` and the `c219_`, `c222_` and `c223_` rows. A *Pinned* that names another row, such as C31's `account_rules_are_paced_per_account`, is found only because its line also says `spec.rs`. Smallest change: search the whole tree outside `audits roadmap` for each candidate row's name, and add `.claude` to the paths. **Wording.**

10. **Find first, third command: it points at golden helpers the crate cannot use.** `git grep -n ACQ_UPDATE_FIXTURES -- crates/*/tests/harness` finds only the CLI's and the client's harnesses, which a crate that links the protocol crate alone cannot use as a dev-dependency without a new edge. The shape it can copy is the small local helper in `crates/acquisition-protocol/tests/wire.rs:39-147` or `crates/acquisition-search/tests/panel.rs:451`. Smallest change: `git grep -n -E 'fn golden|ACQ_UPDATE_FIXTURES' -- crates/acquisition-protocol/tests crates/acquisition-search/tests`, and say not to link a harness from another crate. **Wording.**

11. **Drafts: three problems with the draft text.**
    - The C33 draft's *Pinned* names "the simulation's file", which does not exist at the drafts commit. `bothy check` fails a *Pinned* that names no file under the tree, and `TEMPLATE.md` asks that a drafted line pass that check first.
    - The C18 draft is conditional ("if #593 is taken here"), but decision 7 is not.
    - Decision 7 cites #593's choice C. The owner's word, quoted in pacing-1, endorses "the approach you've recommended", which in #593 was A. C is the same fix, but the brief should say so.

    Smallest change: the C33 *Pinned* keeps `spec.rs` until the code commit names the new file; drop "if"; say "choice C (A's fix, made here)". **Wording.**

12. **Decision 5: two things it relies on have no home.** It does not say where "a list of kept seeds" lives, how the gate runs it, or where the weekly job's "fresh" seeds come from (for example the run number as an offset), or the variable that sets a batch's start. Done when names only `SIM_SEED`. Smallest change: name the file, or the constant in the test, that holds the kept seeds, and the variable the weekly job sets, and say a red weekly run is filed `trigger:ci`. **Wording.**

13. **Decision 8 and Done when: two terms are ambiguous.**
    - "Each bug in `audits/test-cost-2026-12/data/mutants/`" covers the interlock's bugs too (`ilmut.py`, I1 to I10), which belong to #595. The scripts also hard-code scratch paths that do not exist (`apply.py`, `mutate.py`).
    - "Caught" does not say whether a hang counts. In the prototype, `spec.rs` caught M6, M7 and M14 only by hanging. nextest ends a hung test at `terminate-after = 4`, and the mutants file counts a timeout as caught.

    Smallest change: "each limiter bug in `mutate.py`'s table, its patterns applied by hand"; and "a test that times out under `.config/nextest.toml` counts as catching". **Wording.**

14. **Inputs: the CI line names no run.** It reads "as the launch finds it by the template's command". `TEMPLATE.md` asks for each gate's run on `main` by id and conclusion. Smallest change: name the run ids, or say that pacing-1's close records them. **Wording.**

**What I did not check, and why**
- `spec.rs` row by row, to judge which rows the simulation can hold. That is the builder's evidence under decision 8, and only possible once the crate and the model exist.
- pacing-2's model: it is not built at this commit.
- The prototype's simulation code under `poc/acquisition-pacing/tests/sim/`, beyond what the report says of it.
- Whether `tools/arch-check.sh` would refuse a dev-dependency edge from `acquisition-pacing` to another workspace crate. Finding 10 assumes it would, or that it should.
- The interlock sections of `poc-kernel.md` (section 8), which are out of scope here.
- I built and ran nothing, and so measured no time.

**What got in the way**
- The brief depends on two earlier briefs whose outputs are not in the tree, so "can it be built as drawn" could only be judged against their briefs, not their code.
- The prompt's "a list of instances with no command beside it" also catches the prototype's mutant table, which the brief rightly cites by path rather than copying. Saying that citing a record by path is enough would have saved me a judgement.
