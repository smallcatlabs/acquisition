`roadmap/briefs/first-run.md` at `742a76c1989763a573ee8c8a81d6536d80578745` — a builder should wait for revisions to the brief.

## Findings

1. **Decisions — The commands · changes what gets built.** The prototype’s `keep_league` can overwrite a league it never read, violating C35 and C52. Give it `--if-revision 5` while revision 4 stands, then let another writer add a league at revision 5 between `self.policy()` and `set_policy`. The prototype constructs the realm from 4 and successfully replaces it against 5. `frontend.rs` checks the supplied revision, and `put_sync_policy_over` replaces the entire realm. Require the supplied revision to match the snapshot used to construct the value before attempting the write, and pin the mismatch case.

2. **Decisions — The window · changes what gets built.** The prototype’s keep route allows a policy write after the first run has ended, outside C168’s grant. `proto/first-run`’s desktop `keep` checks that an account exists but calls `keep_league` without checking `FirstRun::stands`. A second POST with a current revision can add another league after the first click. Require the route to recheck eligibility before writing and refuse a repeated click or a click after facts arrived elsewhere, with no write or Update.

3. **Decisions — The window · changes what gets built.** The brief needs to distinguish a refresh the window started from one it merely discovered. `Refreshes::read` calls `Round::read` on both, and `look` can replace an unfinished round with a discovered job. Continuing either indiscriminately would let an untouched window submit another round of a terminal’s bounded apply, contrary to C232 and C38. State that only this window’s own Update may advance, and exclude extending discovered or resumed jobs without a new click under **Not in scope**.

4. **Done when — browser test · changes what gets built.** An empty plan proves freshness against the stored policy, not complete coverage or presentation. A keep that selects characters alone on pc can produce zero remaining requests and display items while every stash remains unfetched. Retain the prototype browser test’s independent assertion on the stored policy and require known mock items from both a tab and a character to be visible in the selected league.

5. **Decisions — The commands · changes what gets built.** The prototype counts requests it did not submit as sent. Its `apply_next` adds every action in the plan to `Sent` after any submission, whereas `Opened::applying` removes actions already held by other jobs. If another job holds A, this run submits B, and A’s job fails before replanning, A is incorrectly excluded. Specify that only the submitted subset enters `Sent`, and test that mixed case alongside the zero-age termination case.

6. **Decisions — The window · changes what gets built.** The proposed source loses an earlier lookup failure while another lookup remains open. `FirstRun::read` clears `faults` on every reading, and `reading` removes completed failures from `open`. Fail the leagues job first and finish the characters jobs on a later reading. The final choices can appear without the failure. Require completed failures to survive until the next lookup, with a test covering staggered completion.

7. **Decisions — The window · changes what gets built.** The first unanswered design question is what the click returns and does when the policy already names the league. The commands section promises no write, while the window promises a write receipt or refusal. An empty store with an existing characters-only policy satisfies both entry conditions. Adopt the prototype’s explicit unchanged answer, preserve the narrower coverage, and say that Update follows either successful outcome and never a refusal.

8. **Decisions — The commands · changes what gets built.** The proposed JSON omits C149’s count beside `rounds`. The prototype’s `refresh_to_end` emits only `rounds`, `realm` and `league`. Require a sibling count and check it against the array length in the CLI shape test.

9. **Done when — refresh · changes what gets built.** Termination at age zero does not establish that a refresh advances, sends each request once, or honors Stop across rounds. A command that exits after its first apply passes the termination test, and the browser test exercises a different caller. Require the verbs test to demonstrate newly discovered requests sent once across rounds, and extend the existing Stop test to cancel through an earlier round’s job id while a later round is open.

10. **Find first · wording.** The one-round search misses the README’s actual description and returns unrelated arithmetic and protocol text. `README.md` says “one refresh a click”, while the hits include `Math.round`, trade DPS rounding and “one round-trip”. Split the Rust caller search from a desktop and README search for `one (round|refresh)|refresh --apply|Update again`. The `Way::PolicySet` search also misses the variant declaration in `refusal.rs` and catches constructors that need no new arm. Search `PolicySet` across the relevant crates and classify the hits.

11. **Inputs / Done when · wording.** The brief leaves contradictory descriptions of the desktop outside its documentation check. `AGENTS.md` calls it “one account read-only”, and `crates/acquisition-desktop/Cargo.toml` also describes a read-only window. Add `git grep -n 'read-only' -- AGENTS.md crates/acquisition-desktop` and require the descriptions of the window’s rights to reflect the first-run exception.

12. **Inputs · wording.** The list of intervening issue numbers carries history without a command establishing it, contrary to C174. The supplied path-specific log shows commits since the fork but does not establish that particular list. Drop the list and keep the diff and log instructions. Also attribute whole-realm replacement to `put_sync_policy_over` rather than C36’s registry entry, which states the policy’s purpose but does not specify merge semantics.

## What I did not check

I did not build, run the application, execute tests or verify CI results, as requested. I did not independently verify issue #658 or the intervening issues against GitHub. I reviewed the committed tree and the locally available prototype. I ran all six read-only discovery searches, including the three `bothy.py show` invocations. The remaining searches found their stated targets.

## Form and prompt

The brief’s instruction to take named prototype functions makes it difficult to distinguish accepted behavior from implementation details that need correction.

The prompt’s prohibition on running anything overlaps its request to run read-only discovery commands. I treated those commands as the explicit exception.
