# acquisition-mcp (`acq-mcp`)

## 1. Verdict

- **Fit: strong for most of the tests, poor for one named group of about a dozen.** The crate is a translator: an agent's tool call goes in, and the same functions the CLI calls answer it. The CLI is therefore a built-in oracle, and most tests here already check "the tool's answer is what `acq --json` prints". A table of tool calls, each paired with its CLI command, run by one runner, can replace those tests.
- **The number that matters: about 3,460 of 8,773 test lines** (40%, about 50 of 95 integration tests) are parity checks or adapter-only answer checks that such a table could hold. A further 199 lines (10 tests) repeat what other crates or a golden already hold, and could go with nothing in their place. About 4,300 lines must stay as they are.
- **Main risk:** where the MCP is deliberately *not* the CLI (a write that names no revision is refused, C52; undo and offer round-trips; the MCP's own spelling of refusals), parity has nothing to compare against. Those rows fall back to a recorded golden, and a golden that is regenerated without being read can approve a change that clobbers a user's prices or policy.

**Why tests outweigh source three to one.** The crate is about 3,100 source lines. Five causes add up to the 3:1 ratio, and only the last is the adapter's own work:
1. **Re-pinned shared rules.** The parity tests also re-assert shared rules with hand-worked numbers (ten listed, twelve in total, two left out), and those numbers belong to the plan and search crates. Examples: "ten by default, then `expand`" is pinned in `acquisition-plan`'s `listing.rs`, again in the CLI's `price_json.rs`, and a third time here (106 lines). C149 (one JSON object) is pinned in verbs, CLI and MCP. C115 (key order) and C164 (refusing an unlisted tab) are each pinned in three crates. This breaks C122 (pin each behaviour once, at the lowest crate).
2. **The counted-tasks file.** `counted_tasks.rs` (1,676 lines, 13.6 s, 41% of the crate's test time) is a usability instrument. It counts what ten tasks cost a reader through *both* doors, the CLI and the MCP. It is not a correctness test of this crate.
3. **The per-test process harness.** Each test spawns a server and builds its own world.
4. **Tests of the test machinery.** Ten tests (about 200 lines) check the detectors themselves (the counted-tasks reader, and the harness rule that no answer may name a CLI command or flag, C143).
5. **Adapter-only rules.** The rest is real adapter work: the C52 strict writes, offers and undos sent back as printed, the stdio transport, and C143 spelling.

**Could a transcript of tool calls and answers be the whole first layer? No, but it could be most of it.** A transcript runner can cover most rows if it can do three things: compare each row against its CLI twin, change the world between steps, and send raw lines. What it cannot cover is process lifecycle, the environment at start-up, real mode, back-pressure, and the generated walks over `tools/list`. Those stay.

## 2. What the first layer would be

The thin layer would be one transcript runner over a few seeded worlds. It needs about 400 lines of runner code plus the transcript data. It reuses the existing harness (`tests/harness/mod.rs`, shared with the client crate) and the seeded worlds.

- **Steps a transcript can hold:**
  - a tool call, with an optional CLI twin; the runner checks the pair with the existing `assert_spoken_as`, so the answers must be the same document apart from the MCP's spelling after " — here, ";
  - a world step: write facts through the store crate mid-session, hold the annotation lock, remove or corrupt the facts file;
  - a raw stdin line.
- **Rules the runner applies to every answer:**
  - It speaks no CLI command or flag. This is C143, already `c143_a_text_speaks_no_frontend` in the harness.
  - It is one JSON object (C149). Today only `search_tools.rs`'s `Seat::call` checks this.
  - Every `offers[].request` in a refusal, sent back as printed, is answered.
  - Every receipt's `undo`, sent back, brings back the read taken before the write. This is a generic oracle that replaces six hand-written undo and offer tests.
  - No daemon appeared, where the world has none.
- **Output:** where a row has a CLI twin, parity is the oracle and nothing is recorded. Where the MCP is on its own (C52 refusals, the MCP's own `describe` sections pricing, daemon and store, receipts with `undo`), the answer is recorded to a golden. Ages and scratch paths are normalised by the `timeless` and `pathless` functions that already exist in `counted_tasks.rs`.
- **What exists already, and how good it is:**
  - Parity tables already exist inside `each_pricing_read_is_the_document_the_cli_prints` (a tuple table of tool, arguments, CLI argv) and its saved-search twin.
  - The harness turns a hang into a named failure: a 30 s bound on every answer, and the server is killed on drop.
  - Every assertion prints the whole document.
  - Everything is deterministic, apart from the wall-clock ages that the normalisers already handle.
- **Missing:**
  - the runner itself;
  - a golden for the MCP's own `describe` sections (about 22 KB);
  - the generic undo oracle;
  - a search-crate golden for the trade section's text. Today that text is held only by phrase checks here.

## 3. What could go (enumerated)

**Go outright, held elsewhere: 199 lines, 10 tests.**
- `search_tools.rs`, 7 tests that check phrases in `describe`'s text (119 lines):
  - `a_trade_fidelity_is_never_said_to_be_the_sites_items`
  - `the_never_fetched_count_says_what_it_counts_and_what_no_answer_sees`
  - `a_terms_counts_and_resolved_values_are_said_to_be_over_the_scope`
  - `show_names_a_terms_outcomes_and_a_groups`
  - `the_search_tools_words_name_site_every_fidelity_and_a_sums_sources`
  - `the_scope_counts_the_never_fetched_by_tab_type_and_names_the_list`
  - `the_status_counts_entry_reads_alone`

  Most of these phrases already sit in the CLI goldens `search_json/describe_at_a_terminal.txt` and `web/describe.txt`. The trade phrases do not: they need a search-crate golden first (C153: one golden per wording).
- `pricing_tools.rs`, 2 tests (33 lines): `the_price_write_tools_say_a_clear_takes_a_revision` and `the_pricing_model_says_the_most_specific_statement_decides`. These would be held by the new golden of the own sections.
- `search_tools.rs`, `c149_every_answer_the_step_wrapped_is_one_object` (47 lines). C149 is also pinned in verbs and in the CLI. The MCP's share becomes the runner's object rule.
- Outside the 8,773 test-file lines: `src/transport.rs`, the five tests of the line classifier (about 90 lines). They pin a mechanism (the `Line` enum), and the process-level tests in `tool_refusals.rs` already drive the same lines. Keep `a_host_that_reads_no_reply_stops_the_reader_reading` (see section 4).

**Convert into transcript rows: about 3,460 lines, about 50 tests.** These go as code and come back as data rows:
- **`pricing_tools.rs`** (1,060 lines):
  - `each_pricing_read_is_the_document_the_cli_prints` (338)
  - `each_pricing_write_is_the_receipt_the_cli_prints` (151)
  - `the_shop_document_bounds_what_it_leaves_out_alike_on_both_surfaces` (108)
  - `price_list_and_price_show_list_ten_and_expand_returns_every_item_past_ten` (106; a three-layer pin)
  - `every_receipts_undo_sent_back_as_printed_puts_the_prior_back` (98)
  - `a_policy_receipts_undo_sent_back_as_printed_puts_the_prior_back` (78)
  - `a_price_conflict_offers_the_write_at_the_revision_it_names` (76)
  - `a_pricing_refusal_names_each_argument_in_the_requests_words` (42)
  - `a_conflicts_current_is_the_row_price_show_prints_verbatim` (35)
  - `a_price_set_in_a_substash_says_the_shop_blocks_it` (28)
- **`saved_tools.rs`**, all seven tests (730 lines).
- **`search_tools.rs`** (829 lines):
  - `tabs_counts_first_and_lists_the_ten_with_the_most_items` (130)
  - `the_leagues_tool_reads_the_stored_list_and_each_one_league_tool_says_what_else_is_held` (120)
  - `item_events_reads_back_its_hours_and_defaults_to_a_day` (74; the 24-hour default is the adapter's, so it becomes a row)
  - `describe_is_the_clis_and_reads_no_store` (66)
  - `the_answers_text_leads_with_its_total_never_with_its_terms` (54; the key order is held by recording the text verbatim)
  - `tabs_lists_the_never_fetched_of_one_type` (51)
  - `describe_slices_by_pattern_as_the_cli_does` (46)
  - `the_search_tool_is_acq_search_request` (41)
  - `describe_answers_the_pricing_model_and_the_daemon_by_name` (41)
  - `an_own_sections_entry_answers_to_its_name` (41)
  - `the_totals_fetch_span_reaches_the_tool_whole` (38)
  - `the_requests_account_selects_the_store` (36)
  - `a_site_search_is_a_query_and_its_report_stands_in_the_answer` (33)
  - `a_missing_store_names_the_directory_it_looked_in` (32)
  - `arguments_a_tool_does_not_take_are_refused_as_a_document` (30)
  - `a_rows_place_carries_when_its_location_was_fetched` (25)
  - `a_malformed_against_is_refused_as_a_tree` (23)
  - `an_authoring_error_is_a_result_with_its_kind_and_readings` (19)
  - `aq3_show_forwards_against_and_says_why_not` (16)
  - `aq4_show_with_its_body_is_the_clis` (13)
- **`tool_refusals.rs`** (490 lines):
  - `a_tool_refusal_is_a_result_marked_is_error_with_its_kind` (194)
  - `every_offer_a_refusal_makes_is_answered_as_sent_back` (122)
  - `c164_a_stash_job_for_a_tab_the_stored_listing_does_not_name_is_refused_at_submit` (92; C164 is also pinned in the daemon and the CLI)
  - `a_continuation_offered_as_another_account_is_its_request_from_its_start` (56)
  - `a_search_offered_again_as_another_account_keeps_its_route` (26)
- **`spoken.rs`**, both tests (127 lines); the sweep becomes the runner's C143 rule.
- **`persisted_queue.rs`** (104 lines).
- **`daemon_status.rs`** (118 lines): `a_job_tool_with_no_daemon_names_the_command_that_starts_one` and `the_no_daemon_remedy_names_the_provider_and_store_the_server_runs_with`.

The transcript scripts that replace these would be hand-written at an estimated 600–900 lines. The recorded answers would be generated, not hand-written. The trial in section 8 settles the real figure.

## 4. What must stay, and why (the misses)

These are faults a coarse transcript would not plausibly see, or that parity cannot judge:

1. **`a_blind_replace_and_a_blind_clear_are_refused_naming_the_current_revision`** (pricing, 72 lines; C52). The MCP is deliberately stricter than the CLI, so a parity row would *require* the bug. It guards irreplaceable intent (C35). Keep it as a named test. Its golden rows alone are not enough, because a blind regeneration would accept a clobber.
2. **`a_held_corpus_is_loaded_again_when_a_tab_or_a_price_is_written`** (search, 57 lines; C98). This is a cache that masks faults. A transcript that starts a fresh server per row, or never writes facts from outside during a session, cannot see a stale corpus. A stale result taken for current truth is exactly the failure C48 names. It can become a transcript only if the runner has world steps. Either way, it must exist.
3. **`c14_in_real_mode_a_spending_tool_starts_the_daemon_and_the_daemon_is_the_gate`** (`ggg_door.rs`, 113 lines). This is the only run of `acq-mcp` with provider `ggg`, under `ACQ_MAX_SENDS=0`. It sits next to invariant 1.
4. **`c84_daemon_status_reports_the_identity_and_the_sibling_it_is_judged_against`** (70 lines). Its last line checks that a server wanting another provider *never replaces* the daemon, which may be a person's live run (C13). This is an absence property. **Gap found:** no MCP test checks that a *spending* tool under a provider mismatch does not replace the daemon. Only `daemon_status` is checked. The client crate's door table holds "an autonomous door never replaces". The MCP's choice of that door is one line in `main.rs` (`Frontend::agent`), and nothing above `daemon_status` would notice if it were changed.
5. **`a_host_that_reads_no_reply_stops_the_reader_reading`** (unit test in `src/transport.rs`). It checks that memory stays bounded when the host stops reading. No transcript sees memory.
6. **`a_reply_queued_before_initialisation_reaches_stdout_when_stdin_closes`** (14 lines). A shutdown-order race. The answer is lost only at exit.
7. **`c88_the_server_refuses_the_retired_knob_and_an_unknown_provider_at_start`** (`provider_default.rs`, 30 lines). Exit code 2 before serving: a runner that starts with `initialize` sees only a failure, with no diagnosis.
8. **`a_busy_intent_file_is_refused_in_the_clis_sentence`** (45 lines). Lock contention on the intent file, and "nothing written".
9. **`a_clear_lands_alike_on_both_surfaces_without_the_facts`** (83 lines). A rare world shape: the facts file is gone, or is not a database. Plus an absence property: "the file is left as it was".
10. **`every_tool_refuses_an_argument_it_does_not_take`** and **`submit_jobs_kind_names_the_kinds_the_daemons_refusal_lists`** (64 lines). Both are generated over `tools/list`. A hand-written transcript would miss a newly added tool, so these must stay generators.
11. **`two_accounts_of_one_name_are_each_offered_by_what_picks_it_alone`** (145 lines; issue #479). A world shape (two accounts with one name) that no ordinary transcript has. Keep it as a scenario, or as a dedicated world.
12. **`a_query_nested_too_deep_is_refused_and_the_server_answers_the_next_call`** and the two raw-line process tests in `tool_refusals.rs` (104 lines). A resident server killed by a stack overflow leaves every later call unanswered. These can be raw-line transcript rows, but the rows must exist.
13. **Goldens and bounds:** `surface_size.rs` (283 lines) holds the first turn's byte budget, which is the owner's ruling. `mcp_reference.rs` (159 lines) keeps `MCP-REFERENCE.md` equal to the server. Both are already first-layer assets.
14. **Scenarios:** `journey.rs` (238 lines) holds the send journal through the tools. `plan_loop.rs` (383 lines, its own binary) holds the C52, C36, C42 and C44 gates, and the offline claim (C41) checked at the socket.
15. **`counted_tasks.rs`** (1,676 lines) and its 167-line golden. This is a usability instrument and stays as such. Its eight tests of the reader itself, and the two harness-rule tests in `tool_refusals.rs`, check that the detectors are not blind. Keep them: they are cheap, and they are exactly what lesson 3 asks for.
16. **`src/told.rs`'s two tests** (a table over every fault's remedy) stay.

## 5. Stakes

- **Talking to GGG:** the MCP sends nothing itself. It reaches GGG only through the daemon (C14). The worst outward fault is an agent spending requests through the daemon's own limits: a wrong `apply_plan` mapping, or a C164 refusal lost so that a 404 is spent. The daemon's gate still holds the rate limit, so the cost is wasted requests, not a broken invariant.
- **Irreplaceable data:** the price and policy writes (C35 intent) go through this adapter. The worst silent bug: the C52 strictness lost, so an agent replaces a price row or a sync policy it never read. The undo exists only if the receipt carries it, so that loss can be undone only while the agent still holds the receipt.
- **The user's live run:** replacing a daemon that is a person's real-mode run (C13). It cannot be undone mid-run.
- **Trade decisions:** prices shown to an agent come from the plan crate. The adapter can only misroute them: the wrong account (C121, #479), or a stale corpus (C98).

## 6. Diagnosability

Diagnosis is good today and would stay good:
- Every assertion prints the whole document.
- The harness bounds every answer at 30 s and names the method that went silent. The costly kind of failure seen in pacing, a hang with no message, is already designed out.
- The parity oracle *locates* as well as detects. If the MCP differs from the CLI, the fault is in the adapter's roughly 3,100 lines. If both differ from the golden, the fault is in the shared crates.
- `assert_spoken_as` names the JSON path of the first difference.
- Under one transcript row sits one tool function in `server.rs` (about 20–50 lines) plus the shared verb. An agent can find the cause from the diff alone.
- Time-dependent text is the one source of noise, and normalisers for it already exist.

## 7. Churn and lock

**Over the last three months:**
- 338 commits touched the crate: 147 changed both source and tests, 94 source only, 97 tests only.
- Lines changed: source 14,309 (9,559 of them in `main.rs`, mostly its split into `server.rs`, `told.rs` and `params.rs`); tests 18,668.
- The heaviest test churn: `search_tools.rs` 5,221, `counted_tasks.rs` 2,942, `pricing_tools.rs` 2,348.

**Examples of the lock:**
- `7b2bdfb46` (price list: ten by default): 9 source lines in the MCP and 107 test lines in `pricing_tools.rs`, for a rule the plan crate and the CLI's `price_json.rs` also pinned in the same commit.
- `6934d92c5` (the sizes `describe`'s text states): 2 source lines and 138 test lines. `describe_is_as_large_as_its_text_says` mirrors byte counts typed into prose, so every resize edits the test.
- `d80425f68` (a verbs refusal change) edited three MCP test files (63 lines) for a change made in the verbs crate.

**Tests that pin a mechanism:**
- the five classifier unit tests in `transport.rs`;
- `keys_in_order`, a hand-written JSON key scanner inside `search_tools.rs`;
- `describe_is_as_large_as_its_text_says`, which pins kilobyte figures.

## 8. The trial that would settle it

1. Build the runner, and convert `pricing_tools.rs` and `saved_tools.rs` (1,790 lines) into rows, adding the generic undo and offer oracle. Estimated 1–2 days of agent work.
2. Mutation-score the MCP's source (`server.rs`, `told.rs`, `params.rs`, `transport.rs`; the crate is not in `.cargo/mutants.toml` today) twice:
   - with today's suite;
   - with the runner plus the must-stay tests of section 4.
   
   An estimated 300 mutants at about a minute each is about 5 hours on four cores.
3. **Success:** the runner catches as many viable mutants in the converted tools as the tests it replaces did, and the hand-written rows come to under half the deleted lines.
4. **Then:** add the missing test for a spending tool under a provider mismatch (gap 4), whatever the outcome.

**Time today:** 33 s summed. `counted_tasks` takes 13.6 s, the journey 6.3 s and `plan_loop` 2.0 s. The rest is about 10 s over roughly 90 tests, each spawning a server. A runner holding one server per world would bring that 10 s down to an estimated 3–5 s. This crate is not where the gate's time goes. Its cost is lock and duplication.

## 9. What was read, sampled, and not opened

- **Read whole:**
  - source: `src/main.rs`, `src/transport.rs`;
  - tests: `tests/harness/mod.rs`, `ggg_door.rs`, `provider_default.rs`, `persisted_queue.rs`, `spoken.rs`, `main.rs`, `search_tools.rs`;
  - the head of the counted-tasks golden.
- **Read in part:**
  - `counted_tasks.rs` (its rules and the list of its functions);
  - `surface_size.rs`, `mcp_reference.rs`, `journey.rs` and `plan_loop.rs` (heads);
  - `daemon_status.rs` (one test whole, the others by their doc comments);
  - `pricing_tools.rs` (one test's table, and the doc comments of all 15 tests);
  - `saved_tools.rs` and `tool_refusals.rs` (the doc comment and line count of every test);
  - `src/server.rs`, `src/told.rs`, `src/params.rs` (outline only);
  - the client crate's door table (the never-replace row);
  - the rulings' *Pinned:* lines for C13, C52, C115, C143, C149 and C164.
- **Not opened:**
  - the bodies of `tool_refusals.rs` and `saved_tools.rs` tests beyond their doc comments;
  - `describe.rs`;
  - the shared client harness files.
- **Unknown:**
  - how far `plan_loop.rs` and `journey.rs` overlap. Settled by reading both against the CLI's `apply_loop.rs`.
  - whether the 194-line `a_tool_refusal_is_a_result_marked_is_error_with_its_kind` is wholly a table. Settled by reading it.
  - the real size of the replacement transcripts. Settled by the trial.
