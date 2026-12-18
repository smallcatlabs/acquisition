# acquisition-store

## 1. Verdict

- **Fit: partial.** It fits the store's handling of what can be fetched again: what an account holds now, and the snapshot and corpus reads. It is a poor fit for the user's intent, the facts' history, migration, backup, the locks and the world's state files, where a mistake cannot be undone.
- **The number that matters:** about **3,900 of 11,788 test lines (81 of 222 tests)** are scripted "record these responses, then read" scenarios. They could become one transcript, re-recordable as a golden, of perhaps 800–1,200 lines of data. About **7,600 lines must stay** as they are. About **180 are unknown**. Time saved: almost none, because the whole crate runs in about 7 summed seconds. The gain is design lock and size, not speed.
- **Main risk:** an ingest bug that writes a wrong history event is permanent (C201). A transcript only catches it if some scenario takes that path, and today's 30 hand-written scenarios are exactly the record of which paths were thought of. Converting them carelessly drops a case without anyone noticing.

## 2. What the first layer would be

**The boundary.** The store is a library, not a process. Its "end to end" is a function call that writes SQLite files on disk:
- `FactsWriter::record(endpoint, params, status, body, at)` is the one way facts come in (the daemon calls it).
- Reads come out through `Store` (`status`, `tabs`, `characters`, `item`, `events_since`), the snapshot (planner and pricing), the corpus (search), coverage, and the kept bytes (`derived`).
- Intent goes through `Annotations` and `User`.
- There are also the account index (`accounts.json`), the job ledger (`daemon.db`), the world's paths and locks, and the backup copy.

Nine other crates link it. The search crate alone seeds stores through `record` in about 30 files.

**First-layer assets that already exist:**
- `digest.rs`, `every_commit_leaves_each_locations_digest_settled_and_its_own`. A seeded proptest (128 cases, 2.4 s) over generated ingest sequences: fetches that are the same, changed, shorter or longer; an item taken from another location; listings that retire, revive or rename; `rebuild`; an older build's writer. Its oracle is the test's own digest of the rows, plus "the pricing read equals today's extraction". It is deterministic, and on failure proptest gives a shrunk sequence. This is exactly the concept's first-layer shape.
- Downstream, `acquisition-search/tests/kept.rs`, `every_load_over_a_moving_store_is_the_reference_whatever_was_kept` (26 s) uses the same kind of generator over `record`, against a fresh-read reference. It already sees digest, revision and kept-bytes staleness from outside the store.
- Downstream, the backup and restore runs: `acquisition-verbs/tests/daemon.rs` (the `c201_` backup tests, the mixed restore, the restore under a held lock) and `acquisition-cli/tests/store_answers.rs` (golden `backup_and_restore.txt`, `a_store_whose_files_are_gone_is_logged_into_and_restored`).
- What is missing: **no golden, no transcript and no table exists inside the store.** Every one of its tests is an in-crate unit test (`unit/tests/*.rs` is pulled into `src/` behind `#[cfg(test)]`). About 77 of them reach the private `conn` and run raw SQL.

**What to build:**
1. **An ingest transcript.** A directory of steps, each a `record` call with its JSON body and time. After each step the runner dumps, in one fixed text form:
   - `status`
   - tabs, characters and live items by full coordinate
   - `events_since`, with each event's `replaced` field
   - the corpus header and revision
   - the snapshot basis
   - the refusal kind, if any

   The golden is re-recorded under `ACQ_UPDATE_FIXTURES=1`. Rough size: one runner of about 150 lines, plus about 60–100 scenario steps of JSON. Most of the bulk is JSON bodies, which the current tests already build by hand.
2. **A table for the pure derivations** (coverage, age): rows of input places and the expected output, about 150 lines.
3. **A model oracle for the existing digest proptest.** A small in-memory model of "the items live where, and which events an ingest should write", checked after every step. This turns the generator from a digest check into an ingest check. It is new work, about 200–300 lines.
4. **The store added to `.cargo/mutants.toml`** (it is not there today), over `src/lib.rs` ingest and `snapshot.rs`, judged by the transcript and the must-stay set.

## 3. What could go (enumerated)

"Go" here means the test's code is deleted and its scenario becomes transcript or table rows. Line counts run from the test's `fn` to the next `fn` (doc comments included, ±10).

**`unit/tests/lib.rs`: 30 tests, about 1,700 lines**

League list (6 tests, ~184 lines):
- `the_league_list_is_never_fetched_until_a_fetch_even_one_that_lists_none`
- `a_league_that_left_the_list_is_not_held`
- `the_later_list_is_read_though_its_clock_ran_back`
- `a_list_fetched_empty_is_a_fetched_list`
- `c126_the_list_holds_a_league_in_its_own_realm_and_a_realmless_entry_in_every_one`
- `status_says_the_latest_list_beside_the_union`

Ingest shape (24 tests, ~1,520 lines):
- `stash_items_are_lifted_and_the_envelope_keeps_the_count`
- `move_change_remove_become_events`
- `volatile_fields_are_not_changes`
- `socketed_gems_are_rows_of_their_own`
- `stash_list_and_substashes_fill_the_tabs_table`
- `character_arrays_share_one_location`
- `leagues_profile_characters_list`
- `characters_query_lists_live_rows_with_item_counts`
- `rebuild_reextracts_columns`
- `endpoint_from_job_kinds`
- `a_large_tab_reingested_unchanged_reports_nothing`
- `realms_keep_the_same_league_and_id_apart` (87)
- `the_character_key_is_the_id_and_the_name_is_the_address` (164)
- `container_is_an_ingest_fact_and_moving_between_arrays_is_a_change` (102)
- `an_item_granted_skill_stays_in_place_and_is_not_an_item` (114)
- `an_unknown_item_array_trips_the_drift_counter_without_failing` (108)
- `a_late_fetch_never_revives_a_location_a_listing_retired` (103)
- `the_same_tab_id_under_two_realms_is_two_locations` (91)
- `substash_membership_follows_the_parents_fetch_and_the_parents_fate` (90)
- `removal_events_come_from_the_update_not_the_clock`
- `a_withheld_fetch_is_marked_counted_exactly_and_still_validated`
- `leagues_held_counts_each_leagues_tabs_and_characters_in_one_realm` (80)
- `a_substash_whose_parent_was_retired_is_gone_alike_in_tabs_and_the_facts` (70)
- the helpers they alone use

The retired rulings C29, C54, C56, C57 and C60 name `lib.rs` as their holder. Their *Held by* lines would have to name the transcript instead, under C154.

**`unit/tests/snapshot.rs`: 11 tests, about 770 lines**
- `the_snapshot_names_the_latest_listing_and_the_policy_revision`
- `the_basis_is_per_league_and_absent_when_never_listed`
- `metadata_rides_verbatim_and_removed_tabs_leave_the_snapshot`
- `a_fetch_never_clobbers_the_listed_metadata`
- `two_listings_in_one_second_still_retire_dropped_tabs`
- `two_character_listings_in_one_second_still_retire_dropped_characters`
- `the_basis_and_the_tab_set_are_per_realm`
- `the_character_basis_is_per_realm_and_the_rows_are_per_league_plus_league_less`
- `a_character_fetch_fills_the_body_and_revival_clears_it`
- `body_strings_read_each_field_by_its_json_type_and_never_descend` (as a table)
- `the_pricing_snapshot_carries_notes_and_buyout_rows_verbatim_and_live_items_only` (187; the price goldens in the CLI and plan crates also see it)

**`unit/tests/corpus.rs`: 7 tests, about 520 lines**
- `all_hands_over_the_removed_with_when_each_left_and_live_is_unchanged`
- `a_character_items_league_is_the_listings_and_none_when_the_listing_gave_none`
- `only_live_items_at_live_locations_by_full_coordinate_in_the_scope_asked`
- `the_header_tells_folders_orphans_and_empty_listings_as_they_are`
- `c188_the_header_gives_each_realms_newest_release_its_live_characters_state`
- `c188_a_release_is_a_versions_first_two_numbers`
- `the_read_hands_each_items_note_as_the_pricing_read_does`

**`unit/tests/coverage.rs`, whole: 19 tests, 466 lines → a table of about 150.** These are pure derivations over in-memory rows (C162). Its *Pinned* line would move to the table.

**`unit/tests/age.rs`: 4 of 5 tests, about 100 lines → table rows.** `c53_an_epoch_at_either_end_of_its_range_reads_without_overflow` stays.

**`unit/tests/fact_address.rs`, whole: 1 test, 129 lines → transcript.**

**`unit/tests/derived.rs`: 7 tests, about 160 lines.** The search crate's kept-bytes proptest also holds these:
- `a_value_is_kept_under_its_kind_and_slot_and_replaced_there`
- `the_kept_file_is_beside_the_facts_and_every_door_reads_and_writes_it`
- `nothing_asked_and_nothing_kept_opens_no_file`
- `a_rebuild_drops_what_was_kept`
- `a_kept_file_at_another_version_is_emptied`
- `a_value_is_handed_over_only_to_the_slot_and_key_asked`
- `a_slot_not_asked_is_not_read`

**`unit/tests/digest.rs`: 2 tests, about 62 lines, only if a mutation run shows the proptest catches them.** Its op list already generates both cases:
- `a_row_replaced_onto_an_id_another_location_holds_nulls_both_locations`
- `a_record_makes_every_unmade_rows_note_however_many`

**Total: about 3,900 lines and 81 tests go as code, replaced by roughly 800–1,200 lines of re-recordable data.** About 13 of the `lib.rs` tests that go read raw SQL today. That is lock which the transcript removes.

**Unknown: `unit/tests/jobs.rs`, about 180 lines.** The tests in question:
- `rows_round_trip_and_replace_in_place`
- `listed_reads_name_the_finished_rows_from_an_id_on`
- `open_rows_are_the_queue_and_get_finds_history`
- `prune_keeps_failures_longer_than_successes`

The daemon's restart tests may hold these. Reading `acquisition-daemon/src/daemon/tests/` for prune and listed reads would settle it.

## 4. What must stay, and why (the misses, named)

About 7,600 lines. No coarse run would plausibly reach any of these:

**Races on files that hold irreplaceable data.** A transcript is one thread. These windows are held open by hand:
- in `annotations.rs`:
  - `c35_a_losing_first_opener_waits_for_the_winners_stamp_and_proceeds`
  - `c35_a_foreign_writer_landing_under_the_lock_is_refused_and_left_untouched`
  - `c35_a_create_attempted_between_the_gates_two_reads_cannot_commit_or_cause_a_refusal`
  - `two_connections_conflict_deterministically_never_clobber`
  - `simultaneous_exports_to_one_destination_publish_exactly_one`
- in `lib.rs`:
  - `a_writer_beside_the_ingest_makes_it_wait_never_fail_its_upgrade`
  - `the_gates_two_facts_are_one_snapshot_so_a_create_between_them_cannot_be_refused`
  - `a_documents_reads_are_one_snapshot_whatever_commits_between_them`
  - `a_current_file_opens_while_a_writer_holds_the_lock`
- `corpus.rs`, `a_fetch_landing_mid_read_is_the_next_reads_and_never_this_ones`
- `index.rs`, `c144_two_accounts_saving_at_once_never_tear_the_index`
- `world.rs`, `two_starts_making_one_private_dir_at_once_both_succeed`

**Crashes and corruption** (some use a test-only door, the `saves_left` field behind `#[cfg(test)]` in `index.rs`):
- `index.rs`: `c144_a_crash_between_write_and_rename_leaves_the_index_whole` and `corrupt_index_is_an_error_not_a_reset`. A reset would forget which facts file an account owns after a rename, and with it that account's history.
- `world.rs`, `a_state_file_is_replaced_whole_and_a_failed_write_keeps_the_old_text`. This is the write of `closures.json`, so invariant 3's "a closure outlives the daemon" rests on it.
- `annotations.rs`, `an_unstamped_file_with_content_is_refused_and_an_empty_one_is_created_over`
- `derived.rs`:
  - `a_kept_path_that_is_the_facts_file_is_never_written`
  - `a_kept_path_that_is_anothers_file_is_never_written`
  - `anothers_database_left_mid_write_is_not_recovered_by_a_reader`
  - the two rebuild-cannot-drop tests

  A bug here overwrites the facts file, which holds the history.

**Refusing a file it must not touch:**
- `annotations.rs`:
  - `a_newer_schema_is_refused_not_guessed_at`
  - `c65_a_file_below_the_floor_is_refused_never_migrated`
  - its `c124_` tests
- `lib.rs`:
  - `a_file_this_build_refuses_is_refused_before_its_journal_mode_is_touched` (switching the journal mode changes an older build's file for good)
  - its `c124_` tests
  - `c193_the_look_says_what_a_file_is_and_both_openers_do_as_it_says` (207 lines)
- `jobs.rs`, `the_queue_file_is_stamped_and_a_newer_stamp_is_refused`

**Migration and backup of history (C201, C230):**
- in `lib.rs`:
  - `v8_to_v9_adds_the_live_indexes_and_moves_no_row`
  - `v9_to_v10_fills_the_note_columns_and_settles_every_digest`
  - both `c230_` tests
  - `the_tables_a_backup_is_held_to_are_every_table_a_new_store_has`, an absence property: a new table missing from the backup is noticed only at a restore, when it is too late.
- `jobs.rs`, `c165_a_v1_ledger_reads_with_no_start_or_finish_and_a_daemon_adds_the_columns`

**Malformed input that would poison history.** A wrongly accepted body retires items and writes `removed` events that are never fetched back:
- `an_item_without_an_id_is_malformed_and_poisons_nothing`
- the five `c145_` tests
- `snapshot.rs`, `a_listing_without_a_stashes_array_is_refused_whole`
- the two `malformed_stored_..._json` tests

**Exact numbers and bounds:**
- `a_row_at_the_last_revision_refuses_every_write_and_changes_nothing`
- `events_order.rs`, `a_limit_past_i64_max_binds_as_the_largest`
- `age.rs`, the epoch-overflow test
- the `c137_` tests at a zero wait in `lib.rs`, `jobs.rs` and `annotations.rs` (forced expiry)
- `the_now_knob_...` and the pin tests

**Faults a cache would hide:**
- `digest.rs`, `rows_that_differ_only_in_where_a_text_sits_or_a_null_have_different_digests`. No generator produces these near-collisions; if it missed one, search would quietly serve kept bytes that are out of date.
- `corpus.rs`, `the_revision_moves_with_every_record_and_with_nothing_else`
- `derived_columns_never_reach_the_read_and_a_bad_body_arrives_as_text`

**Locks that keep invariant 1 whole:**
- `world.rs`, all 14 tests. `c83_the_lock_path_reads_no_environment` and `c132_a_home_that_cannot_hold_the_lock_is_refused_by_name` are pinned by C132: two locks would mean two gates against GGG.

**Also stays:**
- `annotations.rs` whole (1,991 lines with `annotations_kinds.rs`; C35, C151, C167, C194). Its 12-property table already runs each property over both intent files.
- `index.rs` whole (C201, C210, C224)
- `snapshot.rs`, `the_snapshot_binds_facts_and_intent_to_one_account` and the pricing-frame "reads no item row" test
- `intent_survives_fact_removal_and_surfaces_as_orphaned`
- the digest proptest itself

**A gap these tests have that the concept would not fix.** Every migration test makes its "older file" by downgrading a current one with SQL (`AS_V9`, `AS_V8`, and a copy of `AS_V9` in `acquisition-verbs/tests/daemon.rs`). No file written by a released build is kept as a fixture. A downgrade script that drifts from what the released build really wrote would pass here and still fail a user's migration. A small stored `.db` from the release would be the right first-layer golden for migration.

## 5. Stakes

**What lives here:**
- the user's annotations (C35) and `user.db` (C167): no server holds them
- the facts' history (C201, C230): first-seen times, events, removed items and replaced values, which nothing can fetch again
- the backup copy and every schema migration
- the account index that ties an account to its facts file across renames
- the closures and rails state files (invariant 3 needs the closure to survive)
- the world lock and the real-mode lock (invariant 1: one daemon, one gate)

**The worst unnoticed bug:** an ingest change that writes wrong or missing events, or a migration or backup that drops a column or table. It looks fine on every read of what is held now, because that part is refetchable and keeps matching GGG. The loss only shows when a user asks "what left this stash" or restores a backup, months later, and **it cannot be undone.** A backup taken after the bug carries the bug.

**What can be undone:** item rows, tabs, characters, snapshots, corpus reads, coverage and digests are rebuilt by a refresh or `rebuild`. A bug there shows a wrong price or list until the next fetch. That costs the user, but it repairs itself.

## 6. Diagnosability

Everything runs in-process on in-memory SQLite or a temp directory. It is deterministic except for the deliberate thread races, and the whole crate runs in about 7 summed seconds.
- A transcript failure would show the step and a diff of the dumped reads. From that an agent can write a scratch test in minutes, because `record` plus a read is the whole surface.
- The proptest prints a shrunk op sequence.
- The hard cases are the races and the crash-injection tests. Without them stored, an agent would have to reconstruct a two-connection hold by hand, and only once something had already been lost. That is the argument for keeping them.

## 7. Churn and lock

- Since the tests moved to `unit/` (2026-10-31, 118 commits), source changed by 6,542 added and 2,610 deleted lines. Tests changed by 6,524 added and 1,326 deleted.
- Tests grow in step with the source and are rarely rewritten. The lock shows up as broad mechanical edits rather than rewrites.
- **Example of API lock:** commit `5c69a099d` (the reader and writer split, C193) changed 56 `Store::open_memory` and 52 `Store::open` calls to `FactsWriter::…` in the store's tests alone, and the same again in other crates' fixtures. A transcript with one runner would have made that one edit.
- **Example of mechanism lock:** about 77 tests read or write the private connection with raw SQL. `envelope_of` reads `responses.envelope` and its `_split` key, `replaced_of` reads `item_events.replaced`, and the digest tests read column lists. C48 says the schema is internal, yet these pin it.
- **Feature commits come with large test additions**, not churn: `e58407893` (facts v10: 469 source lines, 1,001 test lines) and `8de554bf0` (the wait knob: 111 source, 231 test).

## 8. The trial that would settle it

1. Build the transcript runner. Port the 30 `lib.rs` scenarios and the 11 `snapshot.rs` scenarios into it, then delete those tests. Keep the deleted set on a branch.
2. Add `crates/acquisition-store/src/lib.rs` (`record` and its helpers) and `snapshot.rs` to a cargo-mutants run. Score the mutants with (a) today's tests and (b) the transcript plus the must-stay set.
3. Read every mutant that (a) catches and (b) misses, sorting by whether the mutant would change an event (history) or only a current read.

**Pass:** no history-writing mutant is lost, and current-read losses are pinned as new transcript rows.

**Time:** about 2–3 agent days to build and port. The mutation run takes some hours on four cores: compiling each mutant is the cost, since the tests take seconds.

Running the same mutation pass on the race and crash tests is not worth doing. Mutants rarely model a race, which is why those tests stay.

## 9. What was read, sampled and not opened

- **Read whole:** the brief and the numbers file; `AGENTS.md`; `decisions/store.md`; the store lines of `decisions/daemon.md`; C35, C132 and C144 through `bothy.py show`; the module docs of `world.rs`, `index.rs`, `jobs.rs`, `backup.rs` and `coverage.rs`; `.cargo/mutants.toml` (header and globs).
- **Read in part:**
  - `unit/tests/lib.rs`, lines 200–400 and 1,001–1,480 (ingest, events, migrations, backup table)
  - `annotations.rs`, lines 1–330 (the API table), plus every test's doc comment
  - `coverage.rs`, lines 1–60
  - `world.rs`, the state-file test
  - `index.rs`, the crash test
  - `digest.rs`, the proptest header
- **Listed by name and size only:** every test in all 15 files. The classification of tests I did not open rests on their names, their doc comments, and whether they use raw SQL.
- **Downstream, read in part:** the search `kept.rs` proptest header; the verbs `c201_` backup test; the list of commits touching the crate since 2026-10-31.
- **Not opened:** the bodies of most of `snapshot.rs`, `corpus.rs`, `derived.rs`, `jobs.rs` and `world.rs`; the store's `src/` beyond the module docs; the daemon's restart tests (which settle the `jobs.rs` unknown).
- **Count note:** `#[test]` attributes number 200, but 12 properties run twice through the `api_table!` macro. This explains most of the gap to the 222 tests the gate runs; I did not account for the rest.
