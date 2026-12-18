# acquisition-daemon, the core half (everything except the rate limiter)

Scope: `src/daemon.rs` and `src/daemon/`, with `src/daemon/tests/` (20 files, the door and the scenario harness), `src/auth.rs`, `src/mockggg.rs`, `src/provider.rs`, `src/artifact.rs`, `src/frame.rs`, `src/news.rs`, `src/main.rs`, and `tests/`.

## 1. Verdict

- **Fit: partial.** A first layer already exists here and carries most of the mass: the door (a deterministic, virtual-time, in-process scenario runner over the protocol) and four journal checks that run on every test's journal. What is missing is a generator and goldens, not a layer.
- **The number that matters:** of about **28,750 test lines (291 tests)** in my part, I can name about **2,100 lines (33 tests)** that could go, and the wire table (about 2,100 lines of hand-written rows) could shrink, by an amount I could not measure, if its rows became timeline goldens. About **17,000 lines must stay**, because they hold invariants 3 and 5, the never-send-twice rules, and account isolation. The rest is **unknown**.
- **Main risk:** the door cannot see what kills this daemon in real life: several threads contending for one lock, a process that panics or is killed, a keyring prompt that blocks, a disk that refuses a write. Those faults are caught today only by hand-written component tests that stage them. A generator over the door would not reach them.

## 2. What the first layer would be

**What exists already, and how good it is:**

- **The door** (`door.rs`, about 1,800 lines of infrastructure). A scenario enters only through protocol requests, on a clock that moves by hand or when nothing can run. Every send goes to an in-process transport, so nothing is real I/O. When a wait can never be answered it fails at once, saying what it waited for (C160), so the "hang with no message" seen in the pacing crate cannot happen here. It is deterministic in practice, but four `select!`s in production code are not `biased` (dispatch, login, start, choke point), so a seeded generator would first have to make them so.
- **The four journal oracles** (`harness.rs`, 1,980 lines), run by `finish_with` on every journal any harness daemon writes:
  1. the journal equals what the server received;
  2. a send is a HEAD exactly when its route is unopened, and HEADs are uncounted;
  3. the pacing replay (`assert_paced`), which refuses any start the limiter or the ladder would refuse;
  4. against the counting mock, no 429 and no window over its limit.

  Their weakness: the pacing replay judges the daemon with the daemon's own limiter and ladder. It is circular for the limiter, and it checks only that no send left too early, never that none left too late.
- **Tables through the door:**
  - the wire table (`dispatch.rs`, 42 named rows, many expanded by loops over block shapes and statuses);
  - the token table (`refresh.rs`, 13 rows);
  - the admission table (`queue.rs`);
  - the lifecycle table (`exit.rs`, C157);
  - the pacing oracle's self-test (`harness.rs`, 31 rows).

  These are scripted scenarios with literal expectations. They are first-layer assets, but they are hand-written, not generated, and their wording is asserted by fragments, not goldens. The daemon has no goldens at all.
- **The census tool.** `tools/daemon-tests-census.py`, which only reads files, classes the 264 tests in `daemon/tests` as follows:
  - **136 through the door** (9,881 lines of test bodies);
  - **86 that name another boundary** (4,651 lines): 60 that call a function or stage internal state, 13 that need several workers, 9 that drive the clock by hand, 2 that start a child process, 2 that use a real socket;
  - **37 that only say in their docs that they are component tests** (1,767 lines);
  - **5 that do neither** (754 lines).

**What a thin first layer would add:**

1. **One seeded generator over the existing door.** It would draw:
   - one to three accounts, with submits, cancels and reprioritisations;
   - answers drawn from 200, GGG's 429 with a drawn `Retry-After`, 401, 403 and 503, Cloudflare's 1015, a challenge and its 5xx, silent, late and truncated bodies, and 3xx;
   - clock moves, lid closes and restarts (`DoorBuilder::restore`).

   No generator exists in my part today. The one stress test (`stress.rs`) is a single fixed script.
2. **New universal oracles in `finish_with`**, each lifted from a hand-written test that holds it for one case today:
   - planted tokens appear in no file of the world, and not in the log or the journal (from `a_login_and_a_refresh_leave_no_token_in_any_file_of_the_world`);
   - no request carries a bearer after that bearer's 401 has landed, judged at the server (from `rejected_access_token_is_not_dispatched_*`);
   - a job a block answered appears exactly once on the wire;
   - at quiescence, every job is terminal or waiting for a stated reason;
   - `list` agrees with each job's `status` (from `list_matches_the_per_job_walk_on_a_mixed_queue`);
   - a result reads the same after its tree leaves memory and after a restart;
   - cost counts: no 401 the script did not cause, and no token POST beyond one per expiry.
3. **An independent pacing model in place of the circular replay.** This belongs to the rate-limit analyst, but this harness depends on it.
4. **Timeline goldens for the wire and token tables.** The journal, the job ends, the closures and the log lines would be rendered as one text block, regenerated with `ACQ_UPDATE_FIXTURES=1`.

**Rough size:** a generator and its oracles of 1,000 to 1,500 lines (an estimate; nothing like it exists here to measure against), plus a renderer of about 300 lines.

## 3. What could go (enumerated; each was opened at least as far as its doc and what it reaches)

Each assumes the generator and oracles above exist. The numbers are lines of test body including its doc.

- **`evict.rs` whole: 3 tests, 223 lines.** They pin memory eviction. Its protocol-visible half becomes the "same answer after leaving memory" oracle.
- **`parents.rs`, 5 tests that stage state by hand, 169 lines:**
  - `a_finished_parent_is_never_finished_again`
  - `a_cancelled_parent_cannot_gain_children`
  - `a_parent_cancelled_after_its_last_child_is_not_a_success`
  - `cancelled_children_do_not_make_a_parent_successful`
  - `a_cancellation_pending_at_finish_wins_the_terminal_state`

  They become properties over generated cancel and finish orders.
- **`dispatch.rs`, 13 tests, about 960 lines.** These are progress and cancel scenarios, whose properties become liveness and cancel oracles:
  - `dispatcher_auth_waits_do_not_cap_independent_job_progress`
  - `dispatcher_rate_waits_do_not_cap_independent_job_progress`
  - `c225_a_job_is_waiting_through_its_refresh_and_running_from_its_own_request`
  - `c225_a_cancel_during_its_routes_head_ends_the_job_at_once_and_sends_no_get`
  - `c225_a_job_waiting_for_its_lane_is_cancelled_or_outranked_with_nothing_to_undo`
  - `c226_a_waiting_job_costs_no_wake`
  - `c226_a_lid_closed_past_a_closures_end_lets_its_trial_go_on_waking`
  - `a_cancel_reaches_a_job_waiting_on_the_token_route`
  - `c226_a_refresh_waiting_at_its_start_leaves_at_a_cancel_or_the_exit`
  - `a_cancel_during_the_refresh_turns_the_jobs_send_away`
  - `a_cancel_after_admission_leaves_the_send_landed`
  - `a_cancel_of_one_job_on_a_shared_refresh_keeps_it_for_the_other`
  - the three `c165_*` failure-kind tests, which become golden rows
- **`queue.rs`, 6 tests, about 395 lines:**
  - `a_second_end_and_a_second_write_change_nothing`: it stages a state its own doc says no path reaches.
  - `a_restored_tree_leaves_memory_and_the_list_skips_the_rows_between`
  - `c165_a_requeued_job_keeps_its_first_start`: it calls `Entry::start` by hand, and a 429 row of the wire table can carry the same assertion.
  - `c127_every_kind_the_protocol_names_is_a_row_of_the_table`: an enum would hold it.
  - `the_account_bait_records_a_request_it_cannot_read`: it tests a fixture.
  - `the_queue_and_results_survive_a_daemon_restart`: the restart oracle holds it.
- **`list.rs`, 6 of its 9 tests, about 340 lines:**
  - `list_of_twenty_thousand_jobs_answers`, which asserts nothing;
  - `c166_no_row_past_a_page_is_built`, which counts internal row builds;
  - the three `a_waiting_job_*` estimate tests, which become goldens of the list answer;
  - `list_matches_the_per_job_walk_on_a_mixed_queue`, which becomes an oracle.
- **`idle.rs`, `the_protocols_idle_doc_says_the_daemons_default`, 13 lines.** It greps a doc comment.
- **`exit.rs`, 2 tests, 27 lines:** `a_second_begin_exit_returns_at_once`, which reads a private deadline, and `every_row_of_the_lifecycle_table_is_named_once`.

**Total: about 2,125 lines in 34 tests.**

Beyond those, the **wire table's machinery** (the `Row`/`Job`/`Step` types and the fragment lists, about 2,100 lines, plus its 333-line runner) would become golden files and a renderer. I could not measure the net change without rendering a few rows.

Two things to note. Retiring a test under C154 needs a named holder for its property, and for most of the above the holder is an oracle that does not exist yet. So nothing here can go before the generator lands. And C7's pin `c7_params_read_back_from_list_status_and_the_restored_ledger_as_submitted` is named in a ruling, so I left it to stay.

## 4. What must stay, and why (the misses)

These are faults a boundary detector (the door plus the oracles plus a generator) would not plausibly see. Each is named.

- **Faults a retry or a fallback masks** (the job still ends `done`, so an end-state check is blind; only a hand-written count catches them):
  - `c226_a_token_that_expires_while_its_job_waits_out_a_window_costs_no_401`: a wasted 401 spends GGG's invalid-request budget;
  - `a_restored_session_sends_no_refresh_before_expiry` and `a_restored_session_refreshes_within_the_margin_of_expiry`: an extra token POST;
  - `expired_token_after_laptop_sleep_is_refreshed_before_any_send`;
  - `c226_a_refresh_granting_no_more_than_a_sends_deadline_fails_its_job_unsent`: a refresh loop.

  The cost-count oracle in section 2 could absorb the first two. Until it exists, they stay.
- **Invariant 3 on paths a generator rarely draws:**
  - the token route, `rails.rs` `a_blocked_token_post_fails_its_job_for_good`;
  - the login's code exchange, `login.rs` `a_cloudflare_block_on_the_code_exchange_is_no_rejected_grant` and `a_login_is_refused_under_a_closure_and_goes_as_its_trial_after_it`;
  - a 401 that Cloudflare gave, `bearer.rs` `a_cloudflare_401_on_the_get_keeps_the_access_token`;
  - the HEAD, `c223_a_heads_block_fails_its_job_and_the_next_job_opens_the_route`;
  - the closures' file across a crash: `c217_a_start_over_a_trial_out_sends_nothing_until_the_closure_has_run_again`, `c217_a_trial_whose_write_fails_starts_no_transport`, `c217_over_a_file_that_cannot_be_read_the_daemon_logs_and_sends` and `a_cloudflare_blocks_closure_on_disk_keeps_no_page_or_header`;
  - `responses.rs` whole (8 tests, 287 lines), which pins the no-retry rule in `kinds.rs` and is where the weekly mutation run's catches are pinned.

  The mock never serves a block (TESTING-NOTES says so), so any mock-based detector is blind to all of these.
- **Never sending twice after a crash or a disk fault** (a request already sent cannot be taken back):
  - `c225_a_restore_fails_a_running_send_and_finishes_a_parent_whose_children_are_done`
  - `c225_a_row_that_cannot_be_written_running_starts_no_send`
  - `c225_a_row_left_waiting_by_a_kill_during_its_head_is_sent_head_first`
  - `a_transition_that_cannot_persist_does_not_run`
  - `a_failed_queue_write_refuses_new_jobs_and_stops_dispatch`
  - `c6_the_queue_file_failing_through_the_door`
  - the `c47_*` restore tables (one is 462 lines)
  - the C134 fault markers: `a_fault_marker_fails_its_job_once`, `a_fault_marker_outlives_a_failure_the_queue_could_not_write`, `a_marker_naming_a_row_this_daemon_cannot_read_fails_no_job`, and `a_panic_is_logged_marks_its_job_and_ends_the_process`, which needs a child process

  A generator would have to plant a disk fault or a process kill at an exact point. The door can do neither.
- **Absence of secrets (invariant 5 and C144):**
  - `a_login_and_a_refresh_leave_no_token_in_any_file_of_the_world`, until it becomes the universal oracle;
  - `c205_a_run_against_the_mock_is_issued_one_session_and_keeps_it_out_of_every_file`;
  - `log.rs` whole (8 tests): tokens echoed in error bodies, 3xx targets and over-cap headers kept out of the log;
  - `a_token_3xx_keeps_its_target_out_of_the_daemon_log` and `a_get_3xx_keeps_its_target_out_of_the_daemon_log`;
  - `auth.rs`'s 11 inline tests (422 lines): no `Serialize`, redacted `Debug`, C224 ownership;
  - `tests/environment.rs`: `ACQ_NO_KEYRING`;
  - `refresh.rs` `a_bare_harness_daemon_saves_a_rotated_token_into_the_test_store`.

  The keyring-failure tests are absence properties too: a stale token left behind, or a logout reported as done when it was not:
  - `c144_a_failed_save_clears_the_entry_it_would_have_replaced`
  - `c144_a_re_login_whose_save_fails_clears_the_previous_entry`
  - `c144_a_logout_whose_keyring_clear_fails_says_so_on_the_wire`
  - `c144_forget_clears_an_unmarked_entry_and_reports_a_failed_clear`
  - `c144_a_logout_with_the_keyring_off_says_nothing_was_cleared`
  - `c144_a_login_cannot_land_between_a_forgets_clear_and_its_mark`
  - `c144_a_logout_where_a_refresh_releases_the_lock_keeps_its_mark`
- **Concurrency the door cannot show:**
  - `credentials.rs` whole (12 tests, 962 lines; C148: a keyring prompt holding the lock must not freeze `hello` or the dispatcher);
  - `exit.rs` `the_bound_ends_the_exit_though_every_worker_is_blocked` and `c133_a_signal_stops_admission_while_shared_is_held`;
  - `sessions.rs`'s refresh single-flight tests: `abandoned_refresh_owner_*`, `logout_during_refresh_rejects_stale_completion_in_memory_and_keyring` and `reauthentication_during_refresh_keeps_new_session_and_rejects_old_completion`.

  The door runs on one thread, and its own docs say several workers stay off it.
- **Account isolation** (a send under the wrong identity):
  - `c210_two_accounts_under_one_name_each_send_as_themselves`
  - the `c224_*` tests
  - `at_a_rename_every_job_of_the_account_is_sent_once_under_its_one_key`
  - the `c211_*` tests
  - `a_token_is_refused_once_the_session_no_longer_matches_the_job`
  - `a_response_is_filed_under_the_job_account_not_the_session`

  A generator with one account per name would never meet these.
- **Steering a send off its route** (C127): `c127_a_rendered_path_param_is_one_encoded_segment_or_no_url`, `c127_rows_that_never_passed_the_door_fail_in_its_words` and `c127_admission_through_the_door`. These are already tables.
- **Sends spent on tabs already gone** (C227; 404s spend GGG's invalid-request budget): the `c227_*` and `c164_*` scenarios (about 1,000 lines). A generator would need to draw store states as well as wire answers. Whether that is worth building is unknown.
- **The rare paths of the socket and the login callback:** `a_listener_error_is_served_through`, `a_run_of_listener_errors_logs_a_bounded_number_of_lines`, `a_callback_connection_that_sends_nothing_does_not_block_the_login` and `a_callback_read_past_its_bound_is_dropped_and_the_flow_waits`.

Also staying as infrastructure: `door.rs`, `harness.rs`, their self-tests (the four `c160_*` tests, `the_pacing_oracle_reads_an_answer_as_the_verdict_does`, `the_parking_clock_wakes_each_sleeper_at_its_own_deadline`), `frame.rs`'s proptest (already a generated workload over the socket's framing), and `artifact.rs` (C84).

## 5. Stakes

Invariant 3 (blocks), invariant 5 (refresh tokens on disk), the user-agent check (invariant 4, enforced by the mock's `answer` on every mock-facing test), and the never-send-twice rules (C225, C134) all live here. So do the keyring, the account index and the job ledger.

The worst bug that could go unnoticed is any of these, and none can be undone:

- a job re-sent through a block, or after a crash;
- a token written into the queue or the log;
- one account's bearer sent for another.

A lost rotated refresh token costs only a new login, which can be undone. A deadlock behind a keyring prompt is a hang a restart clears.

## 6. Diagnosability

Good:

- Every door run is in-process, on virtual time, and each test is sub-second (the daemon crate's 396 tests sum to 16 s; the slowest is `c127_admission_through_the_door` at 7.3 s).
- Every run leaves a journal, one line per send with its start, when it was heard, its status, its rate headers and its wait.
- A stuck wait fails at the park and names what it waited for.

So when a coarse detector fires, an agent has a full trace. A generator would add a seed and would need shrinking. It would also need the four unbiased `select!`s made `biased`, or the runtime seeded, before its seeds reproduce. A wire row failing today names its row, and a golden diff would show more.

The weak spot is how much code sits under one detector. A pacing-replay failure points at the limiter, the ladder, the dispatcher or the choke point equally.

## 7. Churn and lock

**Churn in the last three months, on my paths:** source +32,377/−17,936 and tests +46,395/−18,741. The source figure includes the inline tests in `auth.rs`, `mockggg.rs` and `frame.rs`. Most of the test churn is the test estate reworking itself: about a dozen "daemon tests … through the door" commits with 0 to 9 source lines changed and 600 to 1,600 test lines each (for example `771eb616e`, `971d76421`, `4d548fd60`).

**Lock examples, where a small source change dragged a large test change:**

| Commit | Source lines on my paths | Test lines |
| --- | ---: | ---: |
| `a05194491` (lanes-2b, one step starts each send) | 82 | 1,235 |
| `db369b44f` (the pacing oracle's fix round) | 2 | 1,158 |
| `c27557eaa` (transport seam) | 111 | 1,101 |
| `665e72033` (the lifecycle driver) | 85 | 810 |

**Mechanism pins:**

- `harness.rs`'s `held` and `wait_terminal` read `daemon.shared.jobs` and `choke.in_flight()`, and every component test leans on them.
- 128 test-side reads of `.shared` across the files.
- About 43 `#[cfg(test)]` doors in my production files (19 in `daemon.rs` alone).
- `c226_a_send_reaches_the_transport_in_the_pass_that_hands_it_off` calls the dispatcher's loop body by hand.

## 8. The trial that would settle it

1. Build the seeded generator over the door, with the extra oracles of section 2. It should take two or three days of agent work.
2. Add `daemon/dispatch.rs`, `queue.rs`, `refresh.rs`, `login.rs` and `daemon.rs` to a one-off cargo-mutants run. Today the run examines only `kinds.rs`, `provider.rs` and `auth.rs` from my half.
3. Score the generator, its oracles and the tables alone against the full suite, and list what each misses.
4. Separately, render five wire rows as timeline goldens and measure the lines saved.

That is about a week including machine time; the mutation config notes that a run takes hours. If the generator's misses fall inside the "must stay" list of section 4, delete section 3's list. If it misses faults in the progress and cancel scenarios, keep those too.

## 9. What was read, sampled, and not opened

- **Read whole:** `harness.rs`, `TESTING-NOTES.md`, `decisions/daemon.md` and `decisions/network.md` (headlines), `tests/main.rs`, the head of `tests/environment.rs`, the census tool's rules, and `door.rs`'s module doc and API list.
- **Read every test's doc and size:** all 264 tests in `daemon/tests`, with the census class of each.
- **Sampled bodies:**
  - `dispatch.rs`: the wire-table types and runner, rows 2306 to 2800 in outline;
  - `queue.rs` 3240 to 3420;
  - `login.rs` 2180 to 2263;
  - `sessions.rs` 560 to 680;
  - `stress.rs`, and the head of `log.rs`;
  - `auth.rs`'s test list.
- **Not opened:** the bodies of most door scenarios in `login.rs`, `refresh.rs`, `queue.rs` (C164/C227) and `bearer.rs`; the production files (`daemon.rs`, `server.rs`, `queue.rs` and the rest), beyond grep counts; and `mockggg.rs`'s test bodies (8 tests, 441 lines, judged by their names as fixture self-tests).

Whether those mockggg tests could go is **unknown**. So is whether the C227/C164 scenarios and the refresh-flight races could be generated; settling that needs the trial above.
