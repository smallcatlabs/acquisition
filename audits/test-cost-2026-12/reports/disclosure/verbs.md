# acquisition-verbs

## 1. Verdict

- **Fit: partial.** Its tests are already the layer the CLI, MCP server and desktop window lean on. Its document tests can thin out. Its account, world, backup, intent and redaction tests cannot.
- **The number that matters:** about **1,350 test lines (22 tests) could go** once one missing golden exists. About **1,700 more (37 tests)** could fold into goldens and a scenario that already half-exist. About **7,000 lines must stay dense**.
- **Main risk:** this crate decides *which world*, *which account* and *which files* a frontend touches. A coarse detector run over one happy world cannot see a wrong-world or wrong-account fault, a leak in a bug report, or a restore that overwrites history.

Counts: 151 tests = 121 in `tests/` (49 in `daemon.rs`, 72 in `documents.rs`) + 30 unit tests in `src/`. Test code: 10,637 lines in `tests/` and about 1,210 in `src/` test modules. Line figures per test are spans from each test to the next function, so treat them as ±10%.

## 2. What the first layer would be

**The boundary.** The crate is a function-call boundary. Typed inputs go in and typed documents come out, serialised as JSON, which each frontend renders. 263 references in the three frontends' source call it. "End to end" here means a document produced over a scratch world, or a mock daemon process for anything that submits a job.

**Assets that already exist, and their quality:**

- **`populated()`** (`tests/documents.rs`, about 1,000 lines). A world built by hand that yields about 24 named documents from every verb. It is deterministic and in-process, and runs in under a second. Today it feeds only two invariant checks:
  - `c163_every_time_of_the_inventory_has_its_words`
  - `c163_no_document_carries_a_time_without_its_words`

  A failure prints each bare time with its document and path. This is a good generator with no golden oracle.
- **`c149_every_document_a_verb_returns_is_one_json_object`.** An invariant over every document.
- **`the_rounds_document_at_each_state`** (`tests/daemon.rs`). A real golden (`tests/fixtures/round.txt`, regenerated with `ACQ_UPDATE_FIXTURES`) over a mock daemon: submitted, landed, open, spent, stopped. A failure shows a text diff. It costs 3.1 s.
- **Two refusal tables:**
  - `every_refusal_is_one_shape_from_one_function`
  - `c165_a_failures_way_on_follows_its_kind`

**What the thin layer would be:**

1. **A document gallery golden.** Write `populated()`'s documents, with times normalised, to one fixture file. It also renders each one through the shared words (the `Plain` surface the tests already use). About 60 lines of code plus the golden file. This is the one missing piece.
2. **A scripted scenario over the mock daemon**, extending the round golden into a transcript. Steps:
   - quote with no daemon and with one
   - apply
   - apply again (spent)
   - plan held by a queued job
   - cancel
   - stop the daemon, then read the job, the queue and the round from the ledger
   - diagnosis with a daemon running

   Perhaps 250–400 lines that replace 15 tests.
3. **The checks that stay:** the c163/c149 invariants and the two refusal tables, as they are.
4. **Mutation testing.** The crate is not in `.cargo/mutants.toml` today, so its first layer has never been mutation-scored.

## 3. What could go (enumerated)

**Goes outright once the gallery golden (item 1) exists: 22 tests, about 1,350 lines.** Each pins a document's shape, a count beside ten rows, an age's words or a sentence. The gallery and the c163/c149 checks over the same world would hold all of these.

`tests/documents.rs` (18 tests, about 1,170 lines):
- `a_faults_kind_and_fields_are_the_protocols_words` (86)
- `c53_an_account_row_says_its_last_login_as_an_age` (28)
- `c53_the_plan_note_and_its_wrapper_measure_the_character_listing_alike` (64)
- `the_spent_phrase_names_the_jobs_holding_a_request` (33)
- `a_quote_notes_sentence_is_its_cause_in_words` (34)
- `the_absent_documents_say_running_false_beside_what_the_ledger_holds` (52)
- `a_daemons_report_is_flat_whether_it_is_this_clients_or_another` (110)
- `a_job_result_is_the_outcome_with_its_id_and_account` (59)
- `a_plain_failure_serialises_without_failed_children` (33)
- `c149_events_are_one_document_ten_by_default_with_the_limit_said` (58)
- `c53_the_events_the_refused_bodies_and_the_policy_shown_say_their_ages` (120), which the c163 inventory already holds
- `c149_the_job_list_counts_every_job_beside_ten_open_and_ten_finished` (126)
- `c149_the_accounts_are_counted_beside_ten` (37)
- `leagues_held_says_each_league_of_the_realm_beside_the_policys_word` (109)
- `twelve_leagues_held_list_ten_with_the_one_read_first` (41)
- `the_stored_league_list_reads_beside_the_policy_and_the_store` (114)
- `a_receipt_keeps_its_documents_key_order_and_its_undo_after_it` (26)
- `c167_eleven_rows_of_one_name_answer_ten_with_their_counts` (40)

`src/` unit tests (4 tests, 178 lines):
- `characters.rs`, both: `c149_characters_are_counted_whole_beside_ten_rows` and `c53_a_listed_character_says_its_listing_and_fetch_as_ages`
- `events.rs`, both: `c149_ten_moves_…` and `c53_a_listed_location_…`

**Fold into goldens or the scenario: 37 tests, about 1,720 lines gross, roughly 1,200–1,400 net.** The scenario and gallery that absorb them would add back some lines.

- `src/words.rs` test module, all 13 tests (545 lines). They are sentence literals on private functions, for example `store_changes_render_nonzero_kinds_only` and `what_is_left_is_said_with_its_command_and_with_none`. C153 already asks that a wording be held by one golden, and these sentences reach the round golden and the CLI goldens.
- `tests/daemon.rs`, 15 tests (about 685 lines), into the scenario:
  - `a_quote_with_no_daemon_is_the_one_note`
  - `a_running_daemon_quotes_the_plan`
  - `with_no_daemon_a_job_is_answered_from_the_ledger`
  - `with_no_daemon_the_queue_and_its_counts_are_the_ledgers`
  - `a_plan_applied_twice_is_spent_the_second_time`
  - `a_plan_held_whole_by_a_queued_job_has_no_remaining_count`
  - `a_round_over_a_read_only_account_lands`
  - `a_second_round_while_the_first_holds_its_requests_is_spent_and_stops_nothing`
  - `a_stopped_round_ends_cancelled_and_one_stopped_after_its_end_says_its_end`
  - `a_round_whose_daemon_stopped_says_the_ledgers_words_until_one_runs_again`
  - `a_round_whose_job_ended_before_its_daemon_stopped_reads_its_end_from_the_ledger`
  - `a_round_refuses_a_word_that_names_no_realm`
  - `a_cancel_is_one_document_and_a_finished_jobs_is_refused`
  - `a_diagnosis_with_the_daemon_running_reads_its_report`
  - `over_the_seeded_world_each_place_counts_what_its_request_matches`
- `tests/documents.rs`, 9 tests (about 490 lines), as extra gallery worlds:
  - `a_policy_plan_counts_the_leagues_tabs_outside_the_policy`
  - `an_account_with_no_policy_compiles_to_no_sync_policy_naming_it`
  - `an_empty_plan_is_nothing_with_its_skipped_and_no_daemon`
  - `a_plans_spans_say_what_each_derivation_said_over_every_edge`
  - `c167_a_creates_realm_is_named_or_resolved_as_a_search_resolves_one`
  - `c167_a_create_among_several_accounts_settles_its_realm_over_the_world`
  - `c167_a_padded_name_opens_by_its_trimmed_spelling`
  - `c167_a_name_none_holds_and_a_cleared_id_are_not_found`
  - `c167_two_rows_of_one_name_are_both_listed_and_refused_only_when_opened_by_the_name`

**The frontends: almost nothing more to let go because of this crate.** The C122 work has already been done. I read the headers of 12 frontend test files. Each says the semantics are pinned once in this crate and pins only what its adapter adds: exit codes, text, printed commands that run as printed, `isError`, stdout. Those files are:

- `saved_json.rs`, `apply_loop.rs`, `diagnose.rs`, `plan_json.rs`, `persisted_queue.rs` (both), `store_answers.rs`, `error_kind.rs`, `world.rs`
- MCP: `saved_tools.rs`, `plan_loop.rs`, `tool_refusals.rs`

I opened three `seat_faults.rs` tests that overlap this crate:
- `a_plan_file_applied_twice_sends_nothing_the_second_time`
- `a_finished_jobs_result_is_answered_from_disk_with_no_daemon`
- `an_account_that_cannot_be_picked_says_which_failure_and_lists_the_accounts`

Each is already "one case through the binary" plus a golden. Their remaining weight is adapter testing. Whether that can become frontend transcripts is the frontends' question, not this crate's. Overlap I did not check: CLI `price_json.rs`, `search_json.rs`, `web.rs`, and the desktop tests (unknown). Those lean on the plan and search crates more than on this one.

## 4. What must stay, and why (the misses)

About 92 tests stay. Excluding the first-layer assets above (about 1,800 lines), about 7,000 dense lines stay. By kind:

**Wrong world.** A coarse run happens inside one world, so it cannot notice that another was touched.
- `c147_a_frontend_over_another_world_acts_in_its_world_not_the_environments` (147). A frontend built over world B, with the environment naming A, must spawn, read and write only in B, and A is never created.
- `c147_the_printed_start_command_names_the_default_world_too` (103). A printed command that drops the world could send a person's shell at the real provider (C88).

**Wrong account (C51, C121, C210).** Two accounts can share one name, and a single-account gallery world never sees the twin.
- `c51_every_way_naming_an_account_resolves_to_the_one_of_two_of_one_name_it_was_made_for` (344)
- `several_to_pick_from_is_ambiguous_with_each_accounts_row` (86)
- `a_request_is_the_selected_accounts_where_the_index_resolves_its_words_to_it` (155)
- `an_accounts_facts_that_record_another_account_are_refused_at_the_open` (74)
- `c51_a_job_names_its_account_picked_at_the_door` (48), which is named in the Pinned lines of C3, C51 and C210
- `a_selector_matching_none_is_unknown_account_with_the_known`
- `an_entry_without_a_uuid_asked_for_intent_is_refused`
- `no_index_file_is_not_logged_in_with_an_empty_list`
- `an_account_that_cannot_be_picked_offers_the_request_as_each_name`
- `a_request_read_whole_is_repeated_as_another_account_by_one_rule`

The miss: a job or a write lands on the other account's intent.

**Absence: nothing leaks into a bug report.** A person pastes the diagnosis into a public issue, so a leak cannot be taken back. A golden of a clean world passes when nothing is planted, so it cannot see a new leak.
- `a_diagnosis_with_no_daemon_reads_every_section_and_holds_nothing_planted` (200). It plants six tokens, account names, a twin's uuid, the home directory and the store root.
- `c152_a_journal_the_daemon_could_not_open_is_redacted_from_another_shell` (98)
- `c152_a_journal_an_earlier_daemon_logged_is_redacted_by_this_shells_knob` (164)
- `a_daemon_logging_elsewhere_has_its_reported_paths_replaced` (71)
- `with_no_daemon_the_journal_read_is_the_one_acq_journal_names` (57)
- The five redactor unit tests in `src/diagnose.rs` (173 lines), for example `a_hyphenated_word_holding_an_account_name_stays_whole` and `a_token_after_its_mark_is_numbered_by_value`.

**Absence: the read-only door writes nothing.**
- `c124_the_read_only_door_reads_and_writes_makes_and_migrates_nothing` (112) compares every file's bytes before and after.

**Irreplaceable data: backup, restore and the facts door (C35, C193, C201).** 13 tests, about 840 lines, in `tests/daemon.rs`:
- `c193_the_facts_are_read_made_migrated_or_refused_by_what_the_file_is_and_who_holds_the_world`
- `c201_a_backup_puts_back_the_facts_history_with_the_intent`
- `c201_a_backup_an_earlier_build_made_restores_with_its_history_and_is_left_as_made`
- `c201_a_renamed_accounts_backup_round_trips_its_history`
- `a_backup_whose_facts_file_lacks_a_table_is_refused_and_nothing_is_put_back`
- `a_file_the_store_lacks_is_none_in_the_backup_and_none_is_made`
- `a_mixed_restore_puts_back_what_lacks_and_names_what_stands`
- `a_lacking_file_beside_its_own_log_stands_and_nothing_is_written`
- `a_backup_refuses_a_directory_that_exists_and_a_restore_one_that_is_no_backup`
- `c193_a_restore_under_a_held_world_lock_refuses_and_writes_nothing`
- `c193_a_rebuild_under_a_held_world_lock_refuses_and_leaves_the_file`
- `a_row_the_verbs_cannot_read_is_counted_apart_never_as_absence`
- `a_format_1_manifest_this_build_wrote_still_reads`

These cover version skew, a held lock and a half-present store. A clean scenario never stages any of them. A wrong restore destroys history that nothing can fetch again.

**Intent writes under compare-and-swap (C35, C52, C167, C194).**
- `a_blind_policy_write_over_a_stored_row_this_build_cannot_read_is_refused`
- `a_policy_write_is_validated_and_compares_its_revision`
- `a_policy_write_refused_for_its_revision_is_a_conflict_with_the_row`
- `a_policy_receipt_carries_its_prior_checked_at_the_revision_it_names_and_its_undo` (266)
- The other c167/c194 tests (about 700 lines), in particular:
  - `…a_write_naming_a_moved_revision_conflicts…`
  - `…a_later_versions_row_is_named_refused…`
  - `…a_minted_id_meeting_one_standing_mints_once_more_and_never_a_third_time`
  - `…a_user_file_holding_account_facts_is_refused…`
  - `…a_source_is_read_before_the_file_and_again_as_it_lands`
  - `…a_text_is_stored_canonical_and_a_refused_text_touches_no_file`
  - `…a_clears_undo_lands_over_the_tombstone`
  - `…a_recovery_write_is_offered_only_where_it_would_pass`

  These cover races and newer-build rows that a single-writer world never meets.

**Plan authorization (C38, C44).**
- `one_reader_takes_the_plan_document_or_its_envelope_alone` (149)
- `the_reader_knows_every_member_a_plan_document_writes`
- `c53_a_plans_ages_stand_beside_an_envelope_that_round_trips_unchanged`
- `a_plan_whose_policy_revision_moved_is_refused_before_any_daemon`
- `a_budgeted_plan_whose_policy_moved_offers_its_plan_again_under_the_budget`
- `a_plan_the_facts_have_spent_is_spent_with_its_remaining_count`
- `two_applies_in_one_second_do_not_count_each_others_events`, an exact count in a same-second race

**Hangs and stalls.** The pacing trial's costly failure was a hang with no message, and a scenario that hits one of these hangs the same way.
- `a_wedged_daemon_cannot_block_the_offline_plan` (87): a socket that accepts and never answers.
- `a_rounds_reading_whose_daemon_stalls_on_its_status_says_the_stall`
- `a_peer_that_answers_hello_and_not_its_status_leaves_the_rest_to_the_disk`
- `an_index_entry_with_an_empty_uuid_does_not_stall_the_diagnosis`
- In `src/jobs.rs`: `a_job_is_stranded_when_nothing_in_its_tree_runs`, `a_wait_ends_on_a_halt_read_twice_in_a_row` and `a_round_ends_on_a_halt_read_twice_a_poll_apart_and_never_closer`. These pin a private state machine, so they are mechanism tests, but the property is a race that no boundary run will reliably hit.

**Ordering and lifecycle races.**
- `a_daemon_exits_idle_while_a_round_that_is_over_is_read` (C3)
- `a_wait_draws_the_last_line_before_a_result_request_that_fails`
- `the_wait_hands_its_callback_the_terminal_reading_before_its_end`
- `a_window_from_before_an_update_replaces_nothing` (145, named in C233's Pinned line). An old window must not replace a newer daemon.

**Failure paths a happy scenario never takes.** A fault here would read as success.
- `a_parent_whose_child_failed_carries_its_childrens_tally`
- `a_failed_childs_unreadable_result_says_why_and_absence_alone_is_no_result`
- `a_failed_child_the_daemon_does_not_know_is_no_result_live`
- `skipped_children_past_the_bound_are_counted_whole_and_detailed_to_it`

**Corruption and version skew.**
- `a_malformed_policy_row_is_unreadable_on_every_answer_that_carries_its_word`
- `a_facts_file_this_build_cannot_read_leaves_the_policy_shown_and_its_leagues_unknown`
- `a_ledger_row_maps_to_the_live_shape_and_an_unknown_state_is_a_fault`

**Bounds and cost.** A golden does not measure size or cost.
- `an_events_window_is_bounded_where_both_frontends_read_it`
- `what_one_reading_of_a_large_refresh_costs`
- `a_pricing_refusals_ways_on_are_offers_never_commands_in_its_words`. This is an absence check: an offer is never phrased as a command an agent would run.

## 5. Stakes

The crate sends nothing to GGG itself. It submits jobs to the daemon, which is the choke point. The invariants live below it.

Its outward stakes:
- **World choice (C88, C147).** A wrong world reaches the owner's store or, from a tree build, the real provider.
- **Account choice (C51).** A job or a write can land on the wrong account.
- **The only backup and restore of irreplaceable history (C201) and intent (C35).**
- **Every write to intent:** the sync policy and saved searches (C167).
- **The diagnosis**, which is pasted into public issues.
- **The apply loop.** Applying twice wasted a round of GGG requests and a 292 s hold in a seat run. Waste can be recovered; a ban cannot, but the daemon's choke point stands between this crate and a ban.

**The worst unnoticed bug:** a restore that overwrites standing history, or a diagnosis that carries a token into a public issue. Neither can be undone. A coarse layer would let both through.

## 6. Diagnosability

- **`documents.rs`.** In-process and deterministic, with no daemon. Each assert prints the whole document, and the c163 walk prints every bare path.
- **A gallery golden.** One failure would show a diff naming the document. Each document maps to one module (`events.rs`, `leagues.rs`, `jobs.rs`, …), so finding the cause is quick: about 8,000 source lines sit under the detector, but the diff points at a single module.
- **`daemon.rs`.** Real `acqd` processes over the mock, one session each, shared harness. Failures show the document and the job outcome. The daemon's log is in the session's world.
- **The scenario's weak point.** One transcript over a daemon means a mid-scenario hang would stop with no message, which is the costly case from pacing. The scenario needs a deadline on every step that names the step.

## 7. Churn and lock

The crate is young: its first commit was 2026-10-21, so the three-month window is its whole life.

- **Changes in that window:** source +16,055/−3,844 lines; tests +12,542/−1,798, across 240 commits.
- **Test churn follows source.** Feature commits add tests roughly in step:
  - `39f3b7dca` saved search: 1,078 source / 868 test
  - `f034cf2dd` round: 488 / 613
  - `fd7fc5fb1` back out the main account: 777 / 286
- **Only four commits changed far more test than source:**
  - `06a3f6507` (65 / 1,000) built the c163 inventory, which is first-layer work, not lock.
  - `b55c8359d`, `cafd1e46a` and `53b50fed8` changed tests only (0 source lines): a harness and layering pass.
- **The mechanism pins** are the `src/jobs.rs` Strand and Watch tests, the `src/words.rs` sentence literals on private functions, and `src/refresh.rs` `a_round_and_its_calls_are_send`. `words.rs` was moved into this crate twice in December (`c0529cbc8`, `e5ead4d1f`), and its literals moved with it.
- **Lock is modest here.** Its tests pin public documents, not internals, because every field is public by design.

## 8. The trial that would settle it

1. **Add the gallery golden** over `populated()` (about 60 lines plus the fixture). Half a day.
2. **Mutation-score the first layer alone**, without the 22 "go" tests and without `src/words.rs`'s tests, against the document modules:
   - `events.rs`, `characters.rs`, `leagues.rs`, `refused.rs`, `receipt.rs`, `ways.rs`, `words.rs`
   - the document half of `jobs.rs` and `daemon.rs`

   That is about 4,500 source lines, plausibly 400–600 mutants at tens of seconds each on four cores: roughly 4–6 hours. Score the full current suite on the same modules for comparison.
3. **Decide.** If the gallery catches what the 22 tests catch (missing no more than a handful, each explained), delete them, with a `retired X; held by Y` line per test (C154).
4. **Leave the rest alone.** Do not run the scenario trial for `daemon.rs` until the gallery result is in. It saves less time: process tests, about 25 of the 32 summed seconds, fold together but still spawn daemons.

**Time.** About 32 s summed today. The gallery saves under a second. The scenario might save about 10 s summed by sharing a daemon across 15 tests (unknown: per-test timings beyond the top five were not available). The first layer would not be slower.

## 9. What was read, sampled, and not opened

- **Read whole:**
  - `src/lib.rs`, `Cargo.toml`, `tests/fixtures/round.txt` (head)
  - the module docs of both test files
  - the complete test lists of both test files and of the eight `src/` test modules
  - the C-ruling Pinned lines for C3, C51, C121, C149, C167, C193, C194, C201, C210, C233
- **Sampled** (bodies read):
  - In `tests/documents.rs`: `a_faults_kind_and_fields_are_the_protocols_words`, `no_index_file_…`, `c149_every_document_…`, the c163 pair and the start of `populated()`.
  - In `tests/daemon.rs`: `a_plan_applied_twice_…`, `the_rounds_document_at_each_state`, `a_wedged_daemon_…`, the start of `c147_a_frontend_over_another_world_…`, and the doc of the diagnosis test.
  - In `src/`: the Strand and Watch tests in `jobs.rs` and two `words.rs` tests.
  - In the frontends: the headers of 12 test files and three `seat_faults.rs` tests.
- **Classified from name and doc only:** the remaining tests. Their go/stay call rests on the name, the module doc and the ruling cited.
- **Not opened:** the logic of `saved.rs`, `backup.rs`, `frontend.rs`, `refresh.rs` and `diagnose.rs`; most of `populated()`; the shared harness; and the desktop's, `price_json.rs`'s, `search_json.rs`'s and `web.rs`'s overlap with this crate.
