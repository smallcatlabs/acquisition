# acquisition-cli (`acq`, `acq web`)

## 1. Verdict

- **Fit: partial.** This crate is already the workspace's first layer: about 290 of its 305 integration tests drive the real `acq` binary (and often a real `acqd` over the mock) and judge what it prints. The concept would not change its shape much. It would fold many small boundary tests into a few long transcripts and one shared check.
- **The one number:** about **4,300–5,100 of ~35,000 test lines (12–15%)** could fold away, all of it named below. About **9,000 lines must stay**. Most of `web.rs` (~5,500 body lines) is **unknown**.
- **Main risk:** goldens mask exactly the values a user acts on (ages, waits, job ids, pids). Also, the faults that cost the most here are absences: nothing sent twice, nothing written, no raw HTML, no wrong account. A transcript diff shows those only if someone planted the scenario that would provoke them.

## 2. What the first layer would be

Most of the layer exists today, and it is good:

- **The transcript golden** (`Transcript` + `golden()` in `tests/harness/mod.rs`). Each command is recorded with `# holds` facts that are checked raw before normalising. A golden with no facts is refused. A failure prints a line diff and the exact command that regenerates it. 76 tests use it, writing 69 golden files (~9,350 lines) under `tests/goldens/`.
- **Whole-session scenarios:**
  - `journey.rs`: one first session from login to `daemon stop`, plus the send-journal invariants, plus every verb checked against the README tour.
  - `new_league.rs` (launch morning).
  - `apply_loop.rs`.
  - `the_refresh_loop_runs_through_the_pages` in `web.rs`.
- **Page goldens and page invariants** in `web.rs`: `every_search_page_is_a_wording_golden`, `the_ways_no_seeded_page_reaches_are_a_wording_golden`, `every_leaving_request_lands_with_the_way_back_to_its_page`. `Pages::page` refuses any raw drawing of the seeded hostile row.
- **Doc goldens:** `cli_reference.rs` (CLI-REFERENCE.md equals `--help`) and `readme_tour.rs`.
- **The seeded world** (`acquisition-client/tests/harness/seeded.rs`), shared with the MCP.

What is missing, and what the layer would add:

1. **Four or five long transcripts over the seeded worlds** in place of the 54 offline seat-fault tests: one each for pricing, search text, store/tabs answers and accounts/twin. Each would carry the same `# holds` facts the separate tests check today, and its `--json` fields would be checked by field. Rough size: 600–900 lines plus goldens.
2. **One oracle: "every printed command runs".** The harness would re-run every `acq …` line that any golden transcript prints, in the same world with a twin account planted, and require that none is refused as usage, an unknown account or a scope error. About 20 tests now hold this property one scenario at a time.
3. **One table-driven "query → text" golden for search rows and `--describe`**, like the web's page golden. It would replace the "at a terminal" step tests.
4. **A crawler for `acq web`** (optional; its value is unknown). It would follow every link and submit every form from the seeded world, and check per-page invariants: a token on every link and form, no CORS, the hostile row escaped, the basis line being the document's own, no command line on a page, and a way back. Much of this already exists as separate tests, so the gain is unproven.
5. **Mutation runs over the CLI's text renderers.** Today `.cargo/mutants.toml` does not examine this crate at all.

## 3. What could go (enumerated, body lines of the test functions)

**A. Seat faults, the 54 tests that start no daemon** (`tests/seat_faults.rs`, 3,284 body lines, 22 of them with a golden of their own). These would fold into item 1 above, so ~2,400 lines go. Examples: `tabs_says_its_counts_first_…`, `every_total_says_what_was_never_fetched_…`, `the_scope_line_names_the_never_fetched_…`, `cli4_…`, `cli10_…`, `cli13_…`, `a_count_of_none_says_which_none_and_what_to_do`, `an_answer_about_one_league_says_what_else_the_store_holds`, `price_lists_columns_are_named_by_a_header_line`, `a_long_term_path_never_runs_into_its_term`, `the_locations_view_is_gone_since_tabs_is_the_list`, and the other offline cases. The file's own header calls it "the faults seats found, each held by the test named for it". That is the incident ledger C153 was written against.

**B. "A printed command runs" tests outside seat_faults** (would be held by oracle 2; ~1,620 lines, of which 800–1,600 go):
- `plan_json.rs`: `a_policy_receipts_undo_runs_as_printed_and_so_does_a_clears` (137)
- `price_json.rs`: `every_printed_price_command_carries_its_scope_and_runs_as_printed` (281), `every_offer_a_refusal_prints_runs_as_printed` (338), `every_json_receipts_undo_runs_as_printed_…` (176), `a_rows_refusal_names_the_account_…_runs_with_two_known` (45), `a_folders_child_asked_as_a_substash_is_offered_what_runs` (31)
- `saved_json.rs`: `every_command_a_saved_receipt_or_refusal_prints_runs_as_printed` (69), `the_printed_run_carries_the_account_…` (99), `c194_…_runs_with_its_report` (59)
- `search_json.rs`: `rule_5_every_command_printed_runs_with_a_second_account_known` (113), `rule_5_every_command_a_translated_answer_prints_runs` (125), `a_printed_count_command_names_the_keys_it_was_printed_for` (71)
- `store_answers.rs`: `a_backup_into_a_directory_opening_with_a_hyphen_prints_a_restore_that_runs` (30)
- `error_kind.rs`: `c144_the_printed_logout_command_runs_as_printed` (50)

The scenarios these tests set up (another league, a substash, a retired currency, a hyphen directory) must reappear as steps in the transcripts. That is why the range is wide.

**C. Search "at a terminal" tests** (`search_json.rs`, 945 lines, ~800 go). These would become one query→text golden. They also re-assert values the search crate already holds (19.375 chaos DPS, "defence_pct 90", item ids), which C122 says should not be pinned twice:
- `step_9c3_…` (89), `step_9c4_…` (86), `step_9d_category_…` (73), `every_pick_of_a_category_term_is_printed_at_a_terminal` (34)
- `step_9d_c_…` (64), `step_9d_a_…` (47), `the_chaos_damage_per_second_at_a_terminal` (84), `values_on_rows_at_a_terminal` (75)
- `membership_removed_at_a_terminal` (77), `step_10_membership_all_at_a_terminal` (151), `describe_at_a_terminal` (82), `describe_trade_is_the_catalogue` (68), `show_against_takes_a_query_that_starts_with_a_not` (15)

**D. Price offers** (`price_json.rs`, 198 lines, ~150 go). These would become transcript rows: `a_route_offered_as_another_account_…` (43), `a_continuation_offered_as_another_account_…` (48), `a_request_offered_again_…` (49), `a_request_read_whole_is_offered_as_itself_…` (58).

**E. Web parity tests** (`web.rs`, 224 lines, ~160 go). These would become one page-equals-CLI table: `the_fold_answers_as_acq_search_trade_does`, `the_count_answers_as_acq_search_at_limit_zero_does`, `a_refused_form_s_count_is_its_search_s_refusal`, `a_trade_url_in_the_box_…`, `a_trade_id_in_the_box_…`, `a_trade_url_runs_in_its_own_realm_…`, `the_language_on_a_page_answers_as_acq_search_describe`.

**Total that could go: roughly 4,300–5,100 body lines**, plus their share of helper code and ~25 golden files that would merge into fewer. Nothing in the in-source unit tests (63 tests, ~3,900 lines) is proposed to go. They render hand-built documents to text in milliseconds, which makes them the cheapest build-time feedback the crate has.

## 4. What must stay, and why (the misses)

A scenario transcript would not plausibly reach any of these:

1. **World and lock edges** (`world.rs`, 10 tests, 766 lines): a second daemon on one world, the real-mode per-user lock under moved TMP/HOME/XDG variables, a socket path over the cap, a non-UTF-8 runtime directory, an unreadable queue that must refuse to start rather than reuse ids. These are rare, platform-shaped paths that no session walks.
2. **Process lifecycle** (`daemon_signal_exit.rs`: SIGTERM drains and checkpoints, a second SIGTERM exits at once; `daemon_stop_checkpoint.rs`; `daemon_idle_exit.rs`; `daemon_stalled.rs`; `login_guard.rs`; `watch_recovery.rs`, which reads again after the watch lags). These are crash and concurrency paths.
3. **The development build reaches the mock, not GGG** (`provider_default.rs`, `c88_a_development_build_wants_the_mock_…`). A fault here turns a bare `acq` into a live run. It must stay dense, with the other three tests in that file (a lazily started daemon survives a hangup or Ctrl-C, holds no pipe, and is gone when `stop` returns).
4. **No double sends to GGG** (C111, absences): `a_plan_file_applied_twice_sends_nothing_the_second_time`, `an_apply_behind_a_waiting_stash_fetch_does_not_queue_it_again` (a cross-door bug: `"sub": null` against an omitted `sub`), `an_apply_retried_while_its_requests_wait_queues_nothing_more`, and in `apply_loop.rs` `c190_an_apply_over_a_route_closed_at_the_cap_waits_…` and `an_apply_under_a_halted_daemon_…`. A golden shows "nothing to do" but not the absent request; only the job list or the journal does.
5. **Restart after a mid-send crash** (`persisted_queue.rs`, `c225_a_job_found_mid_send_…`). It plants a running row in the ledger.
6. **Irreplaceable intent and history:**
   - `price_story.rs`: `c35_two_blind_writers_on_one_row_never_clobber_…` (two real processes racing; the store's own tests cannot race two binaries) and `c35_a_stale_revision_conflicts_and_changes_nothing`.
   - `store_answers.rs`: `a_store_whose_files_are_gone_is_logged_into_and_restored` (a backup taken during a live ingest, and a restore refused under a live daemon) and `backup_and_restore_say_…`.
7. **The 17 seat-fault tests that start a daemon** (1,098 lines), for the reasons in items 4 and 5 and for account selection: `an_account_that_cannot_be_picked_…`, `a_twins_refresh_plan_prints_an_apply_that_runs_as_its_account`, `every_printed_next_runs_as_printed_with_a_store_only_account_known`. A command that runs as the wrong account writes or fetches for someone else.
8. **Web security, all absences** (`web.rs`):
   - `c138_the_listener_answers_its_own_pages_alone` (token, Host, Origin, GET on a mutating route, no CORS)
   - `c195_…sends_no_referrer`
   - `c16_no_served_script_names_a_storage_cookie_or_history_api`
   - `the_hostile_row_is_drawn_escaped_…`
   - `a_from_is_a_place_of_this_server_read_once_and_never_carried_on` (open redirect)
   - the four `c168_` tests (a stale page is refused; a malformed write writes nothing)
   - `a_selection_submits_as_the_served_account_whatever_the_daemon_holds`

   A crawler could hold some of these, but only with these exact attacks as its inputs.
9. **Shell quoting on real shells** (`error_kind.rs`, the three `c156_…through_each_shell` tests). This is platform-dependent, and goldens normalise it away.
10. **The normaliser's own tests** (`normaliser.rs`, 14 tests). A normaliser that masks too much silently blinds every golden. `normalising_a_committed_golden_changes_nothing` is the guard on the oracle itself.
11. **Browser behaviour** (`browser.rs`, 17 tests; C187 is pinned there). Only a real browser sees the page's script. These tests are already scenario-style detectors.
12. **Masked numbers.** Goldens rewrite ages to `<age>`, waits, job ids and pids. A wrong "fetched 3h ago" passes every golden. Today the age arithmetic is held by `acquisition-store/unit/tests/age.rs`, and by JSON field asserts such as the timestamps in `cli172_store_status_and_tabs_say_how_old_their_facts_are`. Those field asserts must survive any folding.

**Are C122 and C153 followed already?**

- **C122 (pin once, at the lowest crate): mostly yes.** Commit `cafd1e46a` moved tests down into search, verbs, store and plan. Tests say outright "the rule is the daemon's / the verbs'; here, the words" (`c225_…`, the C111 seat tests, the search percentile test).
  - Remaining duplicates: the search value checks in group C.
  - Some rulings are pinned *only* here although the property is the daemon's: C8 (`watch_recovery.rs`), C10 (`daemon_observe.rs`) and C83 (`world.rs`). They belong here only because they need two processes. A daemon-crate test that starts `acqd` would hold them lower.
- **C153 (one golden per wording): only half.**
  - `seat_faults.rs` is a per-incident ledger: 71 tests, each named for a fault.
  - 168 of the 305 integration tests (~13,100 body lines) assert text by substring with no golden at all. `web.rs` alone has 281 `contains(` calls, and only 13 of its 55 tests use a golden.
  - Some of those substrings are structure or absence checks, which a golden cannot hold. How many are plain wording held outside a golden is unknown; reading each would settle it.

## 5. Stakes

- **GGG traffic:** the CLI submits jobs and applies plans. The rate limit is the daemon's, but duplicate submissions (C111) and wrong-account submissions begin here.
- **User data:** the CLI writes price intent, sync policy and saved searches through the verbs, and runs backup and restore. The worst unnoticed bug is a restore or backup that silently drops history or intent (C35, C201). It cannot be undone: there is no server to fetch intent from again.
- **Money:** prices feed `shop render`, which a user pastes into a forum shop. A printed undo that runs as the other account, or in the wrong league, writes a wrong price. That is undoable from receipts if noticed.
- **The browser:** `acq web` holds a token that can write intent and start fetches. A forged POST from another site, or a raw hostile string, would let a web page act as the user.
- **Live run:** C88. A tree build that reached the real provider would be a live run nobody chose.

## 6. Diagnosability

- **Failures are good.** A golden failure is a line diff with the regeneration command and the missing `# holds` fact named. A phrase found in the diff leads straight to its rendering type through `git grep` (the method `AGENTS.md` gives). Field asserts print the whole JSON document.
- **Determinism:** seeded worlds set their own timestamps. Real-time mock runs are normalised (`fetched_live`). The two-writer race is nondeterministic by design but checks properties that hold either way. nextest never retries.
- **Weak spots:**
  - Under one process transcript sit clap, the CLI renderer, verbs, the daemon, the mock, store ingest and search.
  - In a long transcript (the journey golden is 276 lines) an early fault echoes through every later step. The first hunk is the place to start.
  - A hang waits out the harness's 120 s ceiling and nextest's kill at 120 s. In the pacing crate the hang was the costly failure, and it would be here too. Daemon logs and the journal stay under the scratch world, which helps.

## 7. Churn and lock

The crate has existed since the root swap (2026-10-12), so the 3-month window covers its whole life:

| | lines added | lines removed |
| --- | --- | --- |
| Source | 49,561 | 22,268 |
| Test code | 44,599 | 9,608 |
| Goldens | 17,475 | 7,970 |

- Across the repository, 609 commits touched these tests:
  - 123 of them changed no CLI source, only other crates' source: 6,865 test lines dragged by changes elsewhere.
  - 89 changed no source anywhere: 11,264 lines of harness rework and consolidation.
- **Drag example:** `886ab35be` raised the facts schema from v10 to v11 in the store and edited **31 CLI goldens**, each only for "facts v11". The normaliser does not mask the facts version. Masking it would end that class of churn.
- **Example of tests locked to a mechanism:** `persisted_queue.rs` and `world.rs` plant rows in the job ledger directly (`acquisition_store::jobs::JobDb`), so the ledger's row format is tied to CLI tests.
- Most CLI tests seed facts through `FactsWriter`, the store's public ingest. That is coupling to GGG's response shape, which is stable.
- The tests mostly lock wording and flow, not internals. The cost is many edits per wording change, which goldens already turned into regeneration plus reading the diff.

## 8. Time

- 221 summed seconds. The five slowest tests take 64.6 s together: `new_league` 19.0, the restore test 16.9, the apply loop 16.1, the journey 6.3, the web refresh loop 6.3. All of them are daemon scenarios, and all of them stay.
- About 75 of the 305 integration tests start a daemon.
- The 54 offline seat tests that would fold are cheap process runs, so folding saves little: perhaps 10–30 summed seconds, and wall time barely moves. Merging daemon tests into one long session would make the gate *slower* in wall time, because it loses parallelism.
- Per-test timings beyond the top five are unknown. A nextest JUnit report would settle it.

## 9. The trial that would settle it

1. Mutation-score the text renderers against today's tests: `plan_cmd.rs`, `price_cmd.rs`, `search_cmd.rs` text functions, and `store_cmd.rs`.
2. On a branch, delete groups A, B and C. In their place write the four or five seeded transcripts, the printed-command oracle and the query→text golden.
3. Re-score the same mutants and compare the caught sets. For every mutant only the old tests caught, name the step the transcripts lack.
4. Record test lines and summed seconds before and after.

This takes two to three days of agent work, plus a mutation run of a few hours to overnight: each mutant relinks `acq`, so restrict the run to the render functions (on the order of 150 mutants). If the folded layer catches at least what the old one caught, extend the trial to `web.rs` with the crawler.

## 10. What was read, sampled, and not opened

- **Read whole or nearly whole:**
  - `AGENTS.md`
  - `tests/main.rs`, `journey.rs` (and the head of its golden), `persisted_queue.rs` (`c225`)
  - the heads of `no_ids.rs`, `normaliser.rs`, `readme_tour.rs`, `cli_reference.rs`
  - `Transcript` and `golden()` in `tests/harness/mod.rs`
  - the Pinned lines of 30 rulings cited here
- **Sampled:**
  - `seat_faults.rs`: its head, the keyring test, the three C111 tests, `cli172_…`
  - `web.rs`: its head and seed, `a_head_orders_…`, the start of `the_refresh_loop_…`, the doc comments of `c138_…` and of the hostile row test
  - `search_json.rs`: its head, the percentile and chaos DPS tests
  - `world.rs` and `store_answers.rs`: doc comments
  - `price_story.rs`: the `c35_` doc comments
  - the in-source test module of `plan_cmd.rs`
  - commits `886ab35be`, `cafd1e46a`, `e9c118860`
- **Counted by script but not opened:** every test's name, length, whether it starts a daemon, whether it uses a golden, and its count of `contains(` calls, in all 33 test files.
- **Not opened:** the bodies of most `web.rs` and `browser.rs` tests, `plan_json.rs`, `shop_json.rs`, `saved_json.rs` beyond names, `diagnose.rs`, `characters_wire.rs`, `realm_wire.rs`, `reference_currency.rs`, `error_kind.rs` bodies, the golden files beyond the journey's, and the CLI's source beyond function lists.
