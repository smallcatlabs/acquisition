# acquisition-search

## 1. Verdict

- **Fit: partial, and different in each part.** The query language, the corpus cache and the trade tables already have the first layer the proposal describes. In those parts the change would mostly move things around, not delete them. Evaluation and the answer is the semantic core: about 21,400 lines of hand-counted cases there are the only check on what an answer *means*. The proposal cannot remove them until a trial shows what the coarse layer misses.
- **The one number:** the corpus-layout rewrite changed about 9,000 source lines across five commits (`ab40880f5`, `7c8b1fa7b`, `8ecd55129`, `ca690ac3d`, `0f2379cdb`) and needed only **185 lines of test edits**. The tests here do not lock the design much. What this crate costs is **time (242 s summed, the most of any crate) and volume (45,000 lines)**, not lock.
- **Main risk:** every generated check in the crate compares two ways of saying the same thing. They cannot see a fault that every spelling shares, and the files say so themselves. Remove the hand-counted cases and a consistently wrong answer passes green.

## 2. What the first layer would be

Most of it exists already, and it is good:

1. **A reference implementation under every test (keep as is).** All tests ask the crate through one door, `tests/common/mod.rs` (`answered`, `read_back`, `on_workers`). `clippy.toml` refuses any other route. Every answer is compared whole, as JSON, with `answer_afresh`: the same answer computed without the readings cache. Every corpus a test loads goes through `held_to_fresh`. That function compares the corpus with `Corpus::derived_fresh` (derived from scratch), then loads it again from what was kept, again through a reopened file, and again advanced from the last corpus. It also checks that the kept bytes round-trip, the id index, and `cut_reads_nothing`. This is a differential oracle (each result checked against an independent computation), and it rides on every one of the ~490 integration tests.
2. **Nine generated property families** (proptest, about 2,700 lines in `generated_*.rs` plus the 3,029-line generator `common/generated.rs`):
   - equivalence: rewrites and reorderings, plus several workers against one pass;
   - completion: C93, an item with holes answers the same under every way of filling them;
   - routes: every count leads to exactly its members;
   - rows;
   - explain;
   - cross-checks: two parts of an answer agree, and doubled evidence moves only what the rule says;
   - in `language.rs`: tree to text to JSON round-trips, and any text is either a query or a structured error;
   - in `kept.rs`: generated sequences of ingests with a reader that skips steps.

   Each run takes a fresh seed and prints it. Failures shrink to a minimal case.
3. **External oracles (the best kind of detector):**
   - captures of what the trade site actually answered: `search/pseudo-stats/data/captures.json` (18.8 MB) and `bodies.json` (11.7 MB);
   - hand-worked expected-answer CSVs for category, percentile and ranged (2.9 MB);
   - the trade-translate fixtures (1,934 lines of TOML);
   - the language corpus (`language.toml`, 1,044 lines).
4. **A golden:** only one, `goldens/panel/mock_items.txt`.

**What is missing for a thin layer in evaluation and the answer:**

- **A scenario table:** named fixture stashes × query text → expected ids and the four counts per term. It would replace hand-written Rust assertions, the way `language.toml` already does for the parser.
- **A whole-answer golden** for the worked example and a few rich queries, to cover the hundreds of field-by-field `assert_eq!` lines.

Rough size: 3,000–6,000 lines of table and fixtures, in place of some unknown share of 21,400 lines of Rust. The trial below would measure the share.

**By part:**

| Part | Test lines / tests | First layer today | Fit |
| --- | --- | --- | --- |
| Query language (`language`, `depth`, `refusal`, `explain`, `against`, `build_name`, `generated_equivalence`, `generated_explain`) | 3,887 / 62 | table corpus, round-trip and equivalence properties | **strong**: already a first layer |
| Deriver and reference tables (`derive`, `class`, `category`, `properties`, `sockets`, `panel`, `moved_world`, `unread`) | 6,573 / 85 | CSV expected answers, captured bodies, the completion property | **partial** |
| Evaluation and answer (`answer`, `rows`, `pseudo`, `ranged`, `percentile`, `counts`, `next`, `membership`, `price`, `tabs`, `offers`, `seat_faults`, `surface_faults`, `acceptance`, four `generated_*`) | 24,100 / 285 (2,693 of the lines generated) | metamorphic properties plus the reference implementation | **poor to partial**: the meaning lives in the hand cases |
| Corpus and kept form (`kept`) | 1,553 / 16 | differential against `derived_fresh` | **strong as built; must stay** |
| Trade (`trade_*`) | 4,565 / 50 | the site's own captures | **strong as built; must stay** |
| Shared (`common/mod.rs`, `common/generated.rs`, `main.rs`) | 4,062 | the oracle and generators themselves | stays |
| Unit tests in `src/` (`#[cfg(test)]`) | 65 tests in 18 files | — | mostly must stay (codec corruption, loaders, exact arithmetic) |

## 3. What could go (enumerated)

Little can go by deletion with confidence. Here is what I can name:

- **Duplicate at two layers (C122):** `src/pseudo.rs` `dps_and_pdps_read_the_displayed_properties`, about 40 lines. It reaches privates (`value`, `evidence`, `Named::Derived`) to pin the 91.875 that `tests/pseudo.rs` `c101_dps_and_pdps_read_the_displayed_properties` already pins through the boundary, and `trade_dps.rs` against the site. Held by those.
- **Out of the per-change gate, kept in CI and run when their inputs change** (a trigger, not a deletion). These are first-layer assets that re-check fixed data on every change. They only move when `reference/`, `src/trade/`, `src/derive.rs` or the captures move:
  - `trade_forms.rs` `the_choice_before_7e_every_captured_line_is_met_by_its_ids_presence` (28.9 s);
  - `trade_oracle.rs` `c113_every_item_the_site_returned_is_matched_or_a_named_row` (28.5 s);
  - `ranged.rs` `c94_every_row_of_the_ranged_expected_answers_is_answered_as_the_row_says` (7.1 s);
  - the percentile and category CSV row tests (not timed in the numbers file).

  That is **about 65 s of the 242 s summed** off every change.
- **Candidates for conversion to a scenario table, which deletes the Rust:** the hand-counted files of evaluation and the answer, 21,407 lines and about 265 tests. **How much converts is unknown.** I sampled `answer.rs` (the worked example and the workers test), `rows.rs` (`c95_a_number_two_alternatives_read_is_added_once`) and `seat_faults.rs` (`v8_the_undecided_block…`). Their shape is "fixture, then ask a text, then assert ids, counts, reasons", which a table holds. But many also assert wording (`"a refresh will not help; a reference update may"`) and routes followed back. Reading the 265 one by one would settle it.
- **`seat_faults.rs` (2,229 lines, 28 tests) and `surface_faults.rs` (962 lines, 17 tests)** are ledgers of incidents, which C153 discourages. They are the first rows to move into a scenario table, but each pins a fault that the generators did not reach. Their *content* must stay; only their form can change.

Measured so far: **about 40 lines removable outright; about 65 s movable to a trigger; about 21,400 lines unknown.**

## 4. What must stay, and why (the misses, named)

1. **A consistently wrong meaning.**
   - `generated_routes.rs` says it in its own doc: "an evaluator and its routes can agree on a wrong classification". `generated_equivalence.rs`: "What this cannot see: a fault every spelling shares". `generated_explain.rs` inherits whatever the evaluator does wrong. `answer_afresh` shares the evaluator with `answer`.
   - Only the hand counts and the external captures can catch such a fault:
     - `answer.rs` `c100_the_worked_example_whole_counts_as_printed_there` (every count worked by hand);
     - `rows.rs` (a mod over several rows is one occurrence);
     - `pseudo.rs` `v6_a_total_counts_what_the_sites_pseudo_counts` and `c94_a_reduced_line_counts_below_nothing`;
     - `ranged.rs`, `percentile.rs` and `category.rs` with their CSV expected answers.
2. **A cache that masks a fault: the kept form (C98).** A stale derivation kept beside the facts gives a plausible answer, which is C48's failure. Must stay:
   - in `kept.rs`: `a_tab_whose_public_flips_prices_its_items_anew_and_leaves_the_others`, `a_tab_renamed_names_its_items_anew_and_leaves_the_others`, `a_location_whose_digest_is_not_settled_is_derived_at_every_load_and_never_kept`, `kept_bytes_that_cannot_be_read_and_a_file_that_cannot_be_opened_are_misses`, `every_load_over_a_moving_store_is_the_reference_whatever_was_kept`;
   - corruption in `src/corpus/form/block/tests.rs`: `bytes_cut_short_or_run_long_are_a_miss`, `any_bytes_decode_without_a_panic`, `a_block_with_bytes_changed_is_a_miss_or_reads_whole`;
   - in `src/kept.rs`: `a_count_past_the_bytes_left_is_refused_before_anything_is_made`, `a_byte_no_encoder_writes_is_refused`.

   A boundary detector over a fresh store never has a stale or corrupt kept file.
3. **Absence claimed where something was unread (C93).** Real captured items rarely have unread fields, so no external oracle meets this. Held by:
   - `generated_completion.rs` (the completion property);
   - `unread.rs`, e.g. `c93_an_unread_flag_never_erases_the_known_no_beside_it`;
   - `price.rs` `review_an_unread_note_the_index_cannot_see_decides_nothing`;
   - `derive.rs` `no_body_panics_the_deriver`.
4. **Exact numbers a user relies on:**
   - `src/exact.rs` (6 tests: decimal sums in any order, an exact half rounds up, ten whole digits and four decimals);
   - `properties.rs` `s26_the_q20_rule_rounds_a_fraction_half_up` and `s26_the_q20_fields_are_within_one_of_every_captured_figure`;
   - `surface_faults.rs` `c92_a_sum_of_decimals_is_exact_and_no_order_of_occurrences_changes_it`.
5. **Absence of effects:** `answer.rs` `invariant_6_a_search_writes_nothing` dumps every SQLite table before and after a search.
6. **Rare paths no shipped input reaches.** The shipped tables always load, so a boundary run never meets these:
   - the table loaders' refusals: `the_loader_refuses_what_a_reviewer_would` in `src/class.rs`, `src/defences.rs`, `src/totals.rs` (two) and `src/category.rs`; `c113_the_catalogue_loader_refuses_…`, `c113_the_stat_table_loader_refuses_…` and `the_forms_table_loader_refuses_…`;
   - malformed input: `c47_every_malformed_input_is_a_structured_error` in `trade_decode.rs`.
7. **Concurrency and races:**
   - `src/places.rs` `a_write_between_the_listing_and_the_check_reads_both_again`;
   - several workers against one pass: `answer.rs` `an_answer_on_several_workers_is_the_one_pass_over_any_scope` (empty scope, places between runs) and `trade_translate.rs` `c119_an_other_reading_on_several_workers_is_the_one_pass`.
8. **The trade site oracle sees missed matches only** (its doc says so). Excess matches are held only by the hand fixtures in `trade-translate.toml` and `c113_every_fixture_translates_as_worked_by_hand`.
9. **Intent lives in these tests, not in the registry.** Fifteen search and trade rulings (C90–C96, C104, C105, C109, C118, C119, C141, C142, plus C125 in tools) were *retired into* test files. Their reasons now sit as comments in 14 test files and 2 source files (`decisions/search.md` and `trade.md`, "Retired"). The proposal assumes intent lives in the registry. Here it is the other way round, so deleting a holder deletes a ruling's text unless it is moved back first.

## 5. Stakes

- Search is a pure read (invariant 6). It sends nothing to GGG (C89's edges are refused by `tools/arch-check.sh`), and it reads intent without writing it. None of the five invariants lives here, and no irreplaceable data does either.
- It writes one thing to disk: the kept form, a cache that is keyed by build and digest and misses on corruption. It is recoverable.
- The outward stake is a person's in-game decision. Each of these can mislead silently:
  - an answer that says an item is *lacked* when the item was unread (they conclude they don't own something);
  - a trade search labelled *exact* when it is not;
  - a wrong `priced` value or total.

  The code can be fixed later; a sale or a vendored item cannot be undone. Medium stakes.

## 6. Diagnosability

Good. Failures carry:

- a whole JSON diff from `held_afresh` (large but complete);
- the first differing item from `Reference::unlike`;
- a printed proptest seed and a shrunk minimal case;
- the row and the item from the capture oracles.

Everything is deterministic except the fresh proptest seed, which is printed and can be replayed. The weak spot is the spread: one boundary detector covers parse, bind, eval, readings, answer and corpus, about 30,000 source lines. The hand cases, with comments that work each count ("r2 holds 20 and 75: failed…"), are what point at the cause today.

## 7. Churn and lock

- Over the last three months (the whole history at this path; the crate moved on 2026-10-12): source +66,054/−13,466 lines; tests +53,775/−5,248. Most of the test churn is new tests, not edits.
- **Lock is low.** The corpus-layout rewrite (layout-3/4, about 9,000 source lines) needed 185 test lines. 14 commits in 3 months had test churn more than 4× source churn and over 150 lines. Almost all of them added tests or captures (the oracle at `34a99e389`, the sitting at `2acda56a3`), not edits forced by a small change.
- **Mechanism pins exist but are few:**
  - `kept.rs` asserts `Split` counters (`rows_read`, `locations_derived`; 13 uses);
  - `held_to_fresh` asserts a second live load reads 0 rows;
  - the 65 unit tests in `src/`.

## 8. The trial that would settle it

1. Mutation-score the first layer alone against the evaluation core: the generated properties, `held_to_fresh`, `language.toml`, the capture oracles and the worked example. Use cargo-mutants on `src/eval.rs`, `src/readings.rs`, `src/group.rs`, `src/pseudo.rs` and `src/exact.rs`.
2. Run the full suite on the same mutants and compare.
3. Each mutant only the hand cases kill names a hand test that must stay. A hand test that kills nothing unique is free to convert or delete.
4. Convert one file, `counts.rs` (1,548 lines), into a scenario table and measure what is left.

About one working day: the mutation run is roughly 2–3 hours on 4 cores if the property tests run at their local case counts; the rest is reading.

## 9. What was read, sampled, and not opened

- **Read whole:** `src/lib.rs`; `Cargo.toml`; `clippy.toml`; `tests/main.rs`; the helpers in `tests/common/mod.rs` (lines 1–470); the head and config of `tests/common/generated.rs`; the doc headers of all `generated_*.rs`, `kept.rs` and `trade_oracle.rs`; `decisions/search.md`; `decisions/trade.md`.
- **Sampled:**
  - the names of every test in all 44 test files and all 65 unit tests;
  - `answer.rs`: worked example, invariant 6, the workers test;
  - `rows.rs`: one test;
  - `seat_faults.rs`: one test;
  - `pseudo.rs`: the dps test, beside its unit twin;
  - `trade_forms.rs`: the slowest test.
- **Not opened:** the bodies of most of the ~265 hand-counted tests in evaluation and the answer; most of `src/` beyond `lib.rs` and the doors named above; `search/` beyond file sizes.
