# acquisition-plan

## 1. Verdict

- **Fit: partial.** It is strong for the planner's core and for the shop page's arithmetic, and poor for the price write path and the evidence tables. Most of the first layer already exists: 14 generated properties, 2 byte-exact JSON goldens and 6 tests over a real account. The gain is mainly in *what can go*, not in new detectors.
- **The number that matters:** of 12,628 test lines, about **107 can go now** and about **1,130 more can go after small generator and oracle work**. `listing_before.rs` (1,003 lines) goes when its own recorded trigger comes. About **10,100 lines must stay**, and about 270 are unknown. Time is not a reason here: the whole crate's tests sum to about 3 seconds.
- **Main risk:** the generated layer's oracle borrows the code under test for *coverage*. The main property calls `Selection::covers_tab`, the crate's own function, to decide which targets count as covered. A wrong coverage rule (a folder not covering its children, C37) would pass every property. The hand-written coverage tests are the only thing that would catch it.

## 2. What the first layer would be

The crate's boundary is a **function call**, not a process. Callers hand in a store snapshot and get back a plan, a listing report or a render. The callers are `acquisition-verbs`, `-cli`, `-mcp` and `-search`. The process-level end-to-end runs live downstream, in `acquisition-cli/tests/` (`plan_json.rs`, `apply_loop.rs`, `price_story.rs`, `price_json.rs`, `shop_json.rs`, 5,404 lines, with `apply_loop` taking 16 s). For this crate, "end to end" means one call from a snapshot to a document.

**What already exists, and it is good:**

| Asset | Where | What it checks without restating the code |
|---|---|---|
| 5 planner properties, 512 or 64 cases each | `unit/tests/lib.rs`, `mod generated` | Every covered target is fetched or skipped exactly once. A budget keeps exactly the first N actions. The budgeted loop through a real store closes, sends no request twice, and over an unmoving world equals the first plan. Every plan round-trips. |
| Differential property: the new listing code must answer exactly as the old one did, 512 cases | `listing_before.rs` | The new listing code equals a verbatim copy of the old code. That copy is a *restatement*, by design. |
| Frame-equivalence property | `listing.rs` | Two frames that read a container alike list its items alike. |
| Page-cutting property | `shop.rs` | Every candidate is on one page or set aside. Pages stay within the size limit. Each link appears once. Groups stay contiguous. |
| Amount and note-grammar properties (6) | `price.rs`, `game_side.rs` | Round-trip of the canonical text. Any text is parsed or refused, never a panic. |
| 2 byte-exact JSON goldens | `listing.rs` and `shop.rs` → `reference/listing-report-schema-3.json` and `shop-render-schema-5.json` | The whole report and render shape. |
| Real-scale fixture, 402 tabs and 1,977 items | `real_scale_fixture.rs`, used by 6 tests | Item counts that must conserve (every fact has one listing; 31 posted, 52 omitted, 5 blocked, 1,889 off the page). |

All of it is deterministic. Proptest keeps its failing cases in `unit/proptest-regressions/`. The slowest test takes 0.7 s. Mutation evidence exists, recorded in commit messages:
- `801572ec0`: three planted faults in the budget cut, all caught by the properties.
- `b21401fa6`: three planted faults in the ranking, all caught.
- `83b4d1dd3`: a planted fault in the listing maker, caught at the first character case.

The plan crate is not in `.cargo/mutants.toml`.

**What a thin first layer needs that is missing:**

1. **An independent coverage oracle.** Five lines in the test saying what a folder, map or unique tab covers, so the property stops calling `covers_tab` from the code under test.
2. **Generator additions** for:
   - the skip *reason* (today only fetched-or-skipped is checked);
   - whether a listing is due;
   - the plan's basis fields;
   - a listed entry that is absent while its time is set;
   - a fetched body without `experience`.
   About 60–100 lines.
3. **Metamorphic properties that need no model.** Each compares two runs, so none restates the code:
   - Ageing a fact never removes a fetch.
   - Widening the window never adds a fetch.
   - Narrowing coverage never adds an action.
   - For pricing: adding a price row on one item changes only that item's listing; adding a row on a tab changes only the items whose chain reaches that tab and holds no nearer row; removing an unrelated row changes nothing.
4. **A spend property (C111).** After the store records a fetch of a target later than the snapshot, `unspent` excludes that target, and replaying the plan sends nothing. No generated test touches spending today.

**Can the invariants be stated without restating the implementation?**

Partly. The following are free of the implementation:
- conservation (each target once; each item one listing and one cell; the verdict counts sum to the item count);
- the budget is a prefix;
- the loop closes;
- round-trip;
- a refused write changes nothing;
- an undo after a write restores the row;
- the metamorphic relations above.

Two things are rules, not invariants, and need a second statement:
- **What is "due"**: window arithmetic, plus a listing newer than the fetch that disputes it.
- **The ranking.**

The test's `tab_reading` and `character_reading` (about 80 lines) already are that second statement, written smaller than the code. Likewise the effective-price rule (most specific statement wins, the game's on a tie) needs about 50 lines of model.

Exact numbers and GGG facts cannot be stated as invariants at all. A property can round-trip `999.1234`, but cannot know that the game means 999.1234 chaos. Those stay as evidence tables.

## 3. What could go (enumerated)

**Now:**
- `lib.rs` `c42_a_disputed_target_past_the_window_says_the_dispute_and_ranks_first` (about 107 lines). Its commit's mutant table shows `the_actions_are_ranked_likeliest_changed_first` catching all three faults it catches, and C42's *Pinned:* line does not name it.

**After the generator additions in §2 (lib.rs, about 438 lines):**
- `a_disagreeing_count_proves_change_and_an_agreeing_one_proves_nothing` (77)
- `character_freshness_reads_experience_forward_from_a_newer_listing` (80)
- `a_character_row_without_a_listed_entry_plans_by_the_window_alone` (39)
- `deleted_expired_and_league_less_characters_are_skipped_never_fetched` (63)
- `staleness_forces_fetches_and_a_stale_listing_relists` (55)
- `fresh_facts_compile_to_an_empty_plan_that_still_cites_its_basis` (67)
- `a_league_move_forces_a_fetch_in_the_new_league_and_leaves_the_old` (57)

Caveat: several of these build their snapshot *through the store*, while the main generator does not. The first one exercises the map-page count that the store copies from the parent tab's fetch. The store-driven loop property (`world()`) has map pages and partly covers this, but each retirement needs a `retired X; held by Y` line (C154).

**After a specificity model or the metamorphic pricing properties (listing.rs, about 604 lines):**
- `c69_two_sides_resolve_independently_and_the_relation_names_both` (163)
- `c81_the_effective_price_is_the_most_specific_statement_and_the_games_on_a_tie` (217)
- `c70_the_manual_side_resolves_by_specificity` (91)
- `c80_a_substash_reads_its_parent_a_folder_child_itself_and_a_folder_never` (50)
- `c70_a_targets_coverage_is_every_listing_whose_chain_holds_it` (83)

These hold four retired rulings (C69, C70, C80, C81), so they go only by a commit that names the new holder.

**Folded into extra golden scenarios (shop.rs, about 92 lines):**
- the four `c162_a_render_*` tests, each one small variation of the render's facts block. This is a marginal gain.

**On its recorded trigger:**
- `listing_before.rs`, whole, 1,003 lines. The owner's "Not doing" line in `decisions/pricing.md` keeps it until a maker change would force the reference to be rewritten. It already costs that: `0dc9ab425` changed 3 source lines and 159 reference lines, and `ddce2c2ea` changed 234 reference lines. A differential copy locks every rule twice.

**Unknown:**
- `pricing.rs`: sentence-literal asserts (3 exact `r.message` equalities, 15 `contains`). One of them, the revision-conflict sentence, is also held by `acquisition-cli/tests/goldens/price_json/a_write_walk_refused.txt`. Under C153 the duplicate literals could go. Settling this means checking each literal against the CLI goldens; the affected tests keep their structural asserts.
- `ages.rs` (124 lines): words of ages; not checked against goldens.

## 4. What must stay, and why (the misses)

1. **Coverage.** The property borrows `covers_tab`, so these stay:
   - `a_named_folder_covers_its_children_at_once`
   - `a_named_map_tab_covers_its_substashes_the_cycle_after_its_first_fetch` (166 lines)
   - `folders_are_never_fetched_and_their_children_go_by_own_id`
   - `characters_are_covered_by_exact_id_and_unknown_ids_are_reported`
   - `ids_the_facts_do_not_know_are_reported_never_invented`

   C37 retired to these.
2. **Snapshot shapes the generator never draws.** It never builds a revived tab or character, a recreated name, an orphaned substash, corrupt timestamps or the poe2 realm:
   - `a_revived_tab_is_planned_as_never_fetched`
   - `a_revived_parent_replans_its_substashes`
   - `a_revived_character_is_planned_as_never_fetched`
   - `a_recreated_name_plans_the_new_id_only`
   - `an_orphaned_substash_is_skipped_never_rendered_by_the_wrong_path`
   - `corrupt_store_timestamps_read_as_stale_never_panic_or_wrap`
   - `a_plan_is_for_one_realm_and_its_tuples_say_which`
   - `c76_a_selection_naming_tabs_under_poe2_is_refused_as_a_policy_is`
   - `a_poe2_policy_set_alone_leaves_the_pc_policy_standing`
3. **Spending (C111, C44).** A miss here is a request sent twice to GGG or a request never sent:
   - `check_spendable_is_the_shared_staleness_and_identity_gate`
   - `an_open_apply_spends_the_requests_it_lists_and_a_child_is_named_first`
   - `an_action_is_spent_by_a_later_fetch_or_an_open_job_and_by_nothing_else`
   - `a_retired_tab_is_spent_at_its_real_fetch_time`
   - `an_open_job_spelling_no_sub_as_null_spends_the_action_naming_none`, an encoding edge no generator would think of
   - `c111_a_selection_sends_what_was_fetched_in_its_own_second_and_once`
   - `c44_fact_drift_never_refuses`
   - `c44_a_selection_plan_is_authorized_by_its_selection`
4. **The plan as a trust boundary (C38).** Adversarial inputs, not generated:
   - `a_tampered_or_newer_plan_does_not_parse_into_a_trusted_envelope`
   - `c42_a_budgets_envelope_refuses_what_its_cut_cannot_be`
   - `a_plan_an_earlier_build_saved_is_refused_by_its_schema`
   - `the_policy_parses_strictly_and_versions_are_refused_not_guessed`
   - `c66_a_current_schema_policy_must_be_canonical_and_older_ones_are_refused`
5. **Irreplaceable intent (C35, C66, C78, C151).** Writes to a real intent file:
   - `price.rs`:
     - `c35_a_stale_revision_conflicts_and_changes_nothing`
     - `a_create_after_a_racing_clear_reports_no_prior`, a real two-connection race with a 500 ms sleep that no boundary detector would stage
     - `c151_a_write_naming_the_revision_replaces_or_clears_a_row_this_build_cannot_read`, a damaged row planted through a second connection
     - `c78_a_write_returns_the_prior_value_so_a_hand_can_undo_it`
     - `an_undo_reads_its_prior_through_the_stores_door_and_a_noncanonical_one_has_none`
     - `c67_a_new_price_never_names_a_retired_tag_though_a_stored_row_may`
   - `lib.rs`: `put_sync_policy_validates_before_it_stores_and_is_a_cas`, `a_policy_write_over_a_row_that_moved_since_it_was_read_is_the_conflict` and `a_policy_this_build_cannot_read_is_replaced_whole_never_merged`. The sync policy is intent too.
   - Most of `pricing.rs`: refusing before the write, never writing blind.
6. **Exact numbers a user trades on.** These are external truth, not invariants:
   - `c67_the_amount_is_a_four_place_decimal_or_an_unreduced_lot_pair`: "2.50" equals "2.5"; "22/10" is not "11/5"; "2.12345" is refused.
   - `c69_every_fixture_note_reads_as_the_game_meant_it` and `c69_the_amount_is_the_typed_grammar`
   - the 7 `c68_` currency-table tests
   - both `t24_` tests: the stash number a forum link uses must match the website's own numbering; a wrong one links buyers to the wrong tab
   - the 6 `site.rs` C117 tests, which say what the trade site shows of an item. `c117_a_table_without_any_one_row_answers_that_rows_case_otherwise` is a small mutation test already.
   - the real-scale shop counts `(31, 52, 5, 1889, 1)`
7. **Never-panic on bad input (C47):** `c47_corrupt_facts_and_unruled_words_are_cells_never_panics`, plus the existing any-text properties.

## 5. Stakes

**Planner.** A plan becomes GGG requests through apply. The daemon's choke point still guards invariant 1, so a planner bug wastes request budget; it cannot breach the rate limit.

- **Worst silent planner bug: an under-fetch.** A target wrongly judged fresh, or a coverage gap. The user then prices from stale facts that read as current. Nothing in the journal looks wrong, because nothing was sent. It is recoverable by the next correct plan, but trades made in between are not.
- **A wrong spend check** sends duplicate requests. Those are visible in the send journal.

**Pricing.**
- **The write path touches irreplaceable intent (C35).** A clobbered price is lost; an undo exists only by hand, from the write's returned prior value.
- **A mis-parsed amount or currency, or a wrong stash number**, reaches a forum page that a human pastes. A sale at a wrong price in in-game currency cannot be undone.

## 6. Diagnosability

Good:
- Everything is deterministic and in memory, apart from the tempdir and race tests.
- Proptest shrinks a failure to a small drawn world, and the asserts print the whole plan with Debug.
- The crate's tests sum to about 3 s.
- The store-driven loop is bounded at 200 rounds and panics with what was sent, so it cannot hang silently.
- The race test relies on a 5 s busy timeout; a fault there shows as a slow test, not a hang.

**One weakness:** both goldens assert `actual == committed` with a fixed message and **print no diff**. An agent has to regenerate with `ACQ_UPDATE_FIXTURES=1` and read the `git diff` to see what moved. That is cheap to fix and worth doing before leaning on the goldens.

Under one property the planner's whole `compile` sits behind a single detector, about 2,600 lines in `src/lib.rs`. But the shrunk case plus the oracle's own reading names the target and the expected reason, so locating the fault is quick.

## 7. Churn and lock

Over the last three months, 174 commits touched the crate:

| Part | Lines added | Lines removed |
|---|---|---|
| Source | 29,610 | 19,706 |
| Tests (`unit/`) | 13,413 | 769 |
| `reference/` fixtures | 35,783 | 1,483 |

Tests are added and almost never removed.

Lock examples:
- **`b21401fa6`** changed the action order (356 source lines) and had to reorder expected action lists in existing example tests (226 test lines), such as `a_named_map_tab_covers_…` and `staleness_…`. Example tests that compare a whole action vector pin the order as a side effect; the ranking property pins it once.
- **`ddce2c2ea` and `0dc9ab425`** show the differential reference as a lock: each listing-rule change is written twice.
- **Private-function reach:** the tests call private functions such as `cut_pages`, `stash_numbers` and `page_fixed_chars` in `shop.rs`, and `wire_estimate` and `ranked` in `lib.rs`. Only a few do, so lock through private access is modest. Lock here comes mainly from whole-value equality in example tests.

## 8. The trial that would settle it

1. Add `crates/acquisition-plan/src/lib.rs` and `src/listing.rs` to a one-off cargo-mutants run.
2. Judge the faults with the coarse layer alone: the 14 properties, the 2 goldens and the 6 real-scale tests, selected by a test filter.
3. **Prediction:** faults in `Selection::covers_tab` and in the spend functions (`check_spendable`, `unspent`) survive. Faults in ranking, budget and the freshness readings are caught.
4. Then make the five-line independent coverage oracle and the generator additions, rerun the same faults, and retire the eight lib.rs tests in §3 by C154 commits.

Expect about a day of agent work plus one overnight mutation run. A test run is about 3 s, but each fault costs a rebuild of the plan crate and its test binary.

## 9. What was read, sampled, and not opened

- **Read whole:**
  - `decisions/plans.md` and `decisions/pricing.md`
  - `real_scale_fixture.rs`
  - the `generated` module and the properties in `lib.rs` (lines 3255–4176)
  - the listed lib.rs candidates `a_disagreeing_count…`, `character_freshness…` and `a_character_row_without…`
  - `price.rs` lines 1–30 and 151–770
  - the listing.rs golden and property
  - the shop.rs golden, the `t24_` and `c162_` tests, and the property's head
  - `listing_before.rs`, its head and its last 100 lines
- **Sampled:**
  - the heads of `site.rs` and its C117 tests
  - `game_side.rs` grammar
  - `pricing.rs` (the fixture, the conflict-wording test and `c146`)
  - `ages.rs`
  - `.cargo/mutants.toml`
  - the commit messages of `83b4d1dd3`, `801572ec0`, `b21401fa6` and `476e470ec`, and the stats of `0dc9ab425` and `ddce2c2ea`
- **Counted by name, not read:** the remaining roughly 40 lib.rs tests, most of `listing.rs`, `shop.rs` and `pricing.rs`, and `currency.rs`.
- **Not opened:** `src/*.rs` bodies (only the public signatures were listed), `examples/`, and the CLI and MCP tests beyond names and one golden grep.

Line spans per test were measured from each test's doc comment to the next test. Spans of the last test before a helper module include those helpers.
