# The rate-limit kernel: pacing, transport, and the daemon's rate-limit half

The conclusion first. This is the one part of the workspace that already works the way the proposal describes, and has been moving that way for a month. The pacing crate's tests *are* a first layer: a seeded simulation judged by a model of GGG written from the claims, an exhaustive search, and drawn timelines. The daemon's rate-limit tests are what that layer cannot see. Two rounds of retiring, driven by mutation testing (commits `c4f323e03`, 15 rows; `1b44abc64`, 4 tests), have already taken out what the simulation provably holds.

What remains is mostly a correct "must stay", for a reason the brief does not name. Since the interlock (C235), the code that decides a start has two judges. A boundary detector over the whole daemon cannot see a fault in either judge while the other one is right. So a fault in the second judge is masked by the first: exactly the silent miss the brief warns of. About 1,000 to 1,200 lines could still go or shrink, all on the daemon side and each with a condition. Nothing in the pacing crate or the transport crate should go.

Line counts below are by test span: from a test's attribute to the next one, helpers included. They are measured, not estimated.

---

## 1. `acquisition-pacing` (1,853 source lines, 5,072 test lines, 59 tests)

### Verdict
- **Fit: strong. The crate already is the first layer.** Keep it whole.
- **The number:** 0 of 5,072 test lines go. 1,875 of them (interlock.rs 677, search.rs 1,198) are dense tests of the irreversible guard. The other 3,197 are the first layer itself.
- **Main risk:** the simulation never calls the estimates or the status reads. 28 of the 31 mutants it missed on `limiter.rs` sit there (`1b44abc64`). And it generates only well-formed headers, so the grammar's malformed-input faults are invisible to it (49 grammar mutants, `c4f323e03`).

### What the first layer would be
It exists already:
- **`tests/sim/`** (1,747 lines, 11 tests). 1,000 seeds per gate run and 100,000 weekly. Checkers: spacing, one send per lane, no foreseeable 429, the limiter's verdict on the headers, every job ends, no stuck queue. One run under the limiter with the interlock's veto, and four adversary batches that test the interlock alone.
- **`tests/model/`** (1,057 lines, 17 tests): the oracle, GGG's server written from the numbered claims. Its tests compare its answers to strings GGG actually sent.
- **`tests/search.rs`** (1,198 lines, 1 test): every ordering of events in eight small worlds, judging the interlock.
- **`tests/timeline.rs`** (386 lines, 5 tests): golden text drawings of runs.

**What it lacks, and could gain cheaply:** a checker in the simulation that the ETA a lane predicted equals the wait it then gave, and that `is_live` is false only when every lane is free. That is roughly 60 to 100 lines. It would make the simulation reach the 19 estimate and liveness mutants it misses today. It is what lets section 3's ETA tests go.

### What could go
Nothing here. The 25 `rule_` tests in `interlock.rs` are, by the concept, locators rather than detectors. But they are the named pin of C235, cost 0 s, and guard the one judge no daemon-level detector sees (section 3).

### What must stay, and why
- **The adversary batches** (`the_eager_…`, `the_random_…`, each in both worlds) **and the exhaustive search.** They are the only place the interlock is tried with the limiter out of the way. In the running daemon a correct limiter hides any interlock fault.
- **`rule_8_what_is_held_is_no_more_after_100_000_events_than_after_10_000`**: a memory bound no run would notice.
- **`a_report_the_grammar_would_not_read_fails_closed`**: the generator makes only well-formed reports, so this fail-closed rule is seen nowhere else.
- **Known-defect pins `the_mixed_scope_defect_is_on_record` (#593) and `a_fresher_report_of_an_older_request_is_dropped_on_record` (rule 7).** Each fails when its defect changes, which no "everything holds" detector does.
- **The kept seed 1329** (a HEAD's report replacing a count). It is a fault no seed under 1,000 reaches.

### Stakes
The limiter decides when a request to GGG starts (invariants 1 and 2). C235's own *Why* says that since the interlock, a limiter fault "costs a wait where it could cost the registration". The limiter's tests now guard waiting time, except where the interlock admits it holds nothing: another tool's hits, and a reshape. The interlock's faults are not undoable. Sends over the limit get 429s, and repeated violations revoke the app (N10).

### Diagnosability
Excellent. A failing seed prints itself. `SIM_SEED=<n>` replays it with a full trace, and `a_seed_run_twice_gives_one_trace` holds that replays are identical. Timelines fail as a text diff. The search prints the world, the state and the excuse. The code under one detector is about 1,800 lines (limiter, interlock, grammar).

### Churn and lock
The crate was created on 2026-12-17, so there is no history of its own. Since the split, its tests touch the public API only (`Limiter`, `Interlock`, `Policy::parse`), with no test doors (0 `#[cfg(test)]` in its source). Lock is low.

### Time
This crate is the slow part of the kernel: 42 s summed. The four adversary batches and the search take about 33 s of that (8.3, 7.4, 6.5, 5.8 and 5.3 s). The first layer is the cost, so a thin approach would not be faster here.

The lever is the seed count. Run about 200 adversary seeds in the gate and 1,000 or more weekly, as `ACQ_CASES` already does for the proptests. That would save roughly 25 s summed per gate run. It is not tested here.

### The trial that would settle it
Add the ETA and liveness checker to `tests/sim/`. Re-run cargo-mutants on `limiter.rs` with the pacing crate's tests alone, the command in `c4f323e03`. Success means the 19 estimate and liveness mutants are caught, leaving only the two already listed as missed by everything. About a day of work and about an hour of mutants.

### What was read, sampled, and not opened
- **Read whole:** `src/lib.rs`, `tests/main.rs`, `tests/sim/seeds.rs`.
- **Read the module docs and every test name:** `tests/sim/mod.rs` (first 140 lines), `tests/interlock.rs` (first 95 lines and the test list), `tests/search.rs` (first 60 lines), `tests/timeline.rs`, `tests/model/mod.rs` and `tests/model/tests.rs`, and `src/limiter.rs` (doc and function list).
- **Not opened:** the bodies of `src/policy.rs` and `src/interlock.rs`, `tests/sim/generate.rs`, `tests/model/world.rs`, and the timeline goldens.

---

## 2. `acquisition-transport` (240 lines; one test, 71 lines, inline)

### Verdict
- **Fit: not applicable.** There is nothing to thin.
- **The number:** 71 test lines, all of which stay.
- **Main risk:** none here. This crate's behaviour (deadlines, no redirect, truncated bodies) is tested from the daemon's spec over real TCP. Those tests must stay there (section 3).

### What the first layer would be
It is already a wire test: a real TCP listener reads the request as it arrives.

### What could go
Nothing.

### What must stay, and why
**`the_production_transport_sends_the_prepared_user_agent_not_its_default`** (invariant 4).

The choke point writes the same user-agent in two places: on the request, and as the client's default. reqwest sends the default on an HTTPS proxy's `CONNECT` request. So no daemon-level detector can tell which one reached the wire. Only a test that makes the two differ can. A boundary detector cannot see this miss by construction.

### Stakes
This is the one HTTP client. Invariant 4 says the user-agent stays continuous with the registration. C130 (no redirect) and C169 (the TLS stack) also live here. C150 (proxy variables) is pinned by nothing.

### Diagnosability
Trivial: 240 lines.

### Churn and lock
339 lines added and 73 deleted in 3 months. The source change "the client without timeouts" (`038651378`, 71 source lines) dragged 881 test lines in the daemon: every TCP test gained an outer hang ceiling. That is the one clear case here of tests locked to a mechanism (who owns the timeout).

### The trial that would settle it
None needed.

### What was read, sampled, and not opened
Read: the module doc and the tests whole. Not opened: lines 60 to 165, the client builder.

---

## 3. The daemon's rate-limit half (about 8,250 test lines)

The test files in this part:

| File | Lines | Tests | Kind |
| --- | --- | --- | --- |
| `ratelimit/tests/spec.rs` | 4,602 | 60 | tables, one proptest, choke-point component tests |
| `tests/ladder.rs` | 994 | 21 | component tests of the closures and their file |
| `tests/transport.rs` | 1,303 | 8 | test fixtures (about 820 lines) plus tests of the fixtures |
| `tests/testing.rs` | 307 | 0 | the parking clock (support) |
| `tests/generated.rs` | 46 | 0 | proptest config (support) |
| `rails.rs` inline tests | about 910 | 15 | block-shape tables, ceiling, journal, rails state |
| `ratelimit/session.rs` inline tests | about 95 | 2 | tables of cookie and destination |

Source in scope: `choke.rs` 1,511, `ladder.rs` 803, `rails.rs` about 765, `ratelimit.rs` 211, `policy.rs` 171, `session.rs` about 130. The test doors are `with_transport`, `carried_by`, `check`, `opened`, `Rails::disabled`/`with_config`, `Ladder::holding`, and a test that resets the limiter behind the choke point (`forgetting`).

### Verdict
- **Fit: partial.** The argument for dense tests "where a mistake cannot be undone" covers most of this code. It does not cover the estimates, which invariant 2's pins name.
- **The number:** about 965 lines could go, with conditions, and about 440 could shrink to a table of about 200. That is roughly 1,200 of 8,250, or 15%. About 3,400 lines are dense tests of irreversible properties. About 2,000 are already first-layer-shaped tables or generated tests, which stay. About 1,600 are support code.
- **Main risk:** a fault masked by redundancy (interlock and limiter, fixture and test), or one that only appears on a rare path (silent body, unreadable closure file, a second host). No end-to-end scenario sees these.

### What the first layer would be
For invariant 1 at the process boundary it already exists, in the other analyst's harness: `assert_paced` replays every journal through the limiter and ladder, alongside `assert_never_over_the_limit` and `assert_wire_contract`. Together with the pacing simulation, that is the coarse layer.

What it does not have:
- the ETA and liveness checker (section 1);
- a single table of **answer shape → (failure kind, journal fields, lane held or freed)** to replace eight separate classification tests.

### What could go (enumerated, each with its condition)
1. **The estimate and liveness tests on the limiter in `spec.rs`, 9 tests, about 576 lines**, *if* the simulation gains the ETA and liveness checker: `eta_simulates_the_pacing_rule_forward`, `eta_counts_reported_hits_the_local_history_never_saw`, `eta_follows_a_lower_reported_count_down`, `etas_for_is_eta_for_at_every_position`, `etas_for_is_eta_for_over_fuzzed_event_orders` (with the `SplitMix` and fuzz helpers), `c219_the_eta_of_a_lane_no_report_has_reached_waits_its_minute`, `c219_the_eta_lets_a_below_limit_count_expire_before_a_simulated_send`, `the_eta_frees_a_full_window_at_its_report_time_plus_period_and_margin`, and `c219_is_live_while_a_wait_runs_or_a_send_is_unanswered`.
   - ETAs are shown to users and never decide a send.
   - **Two of these are named as invariant 2's pins in `AGENTS.md`, so the owner's file must change first.**
   - This is where "dense because irreversible" is claimed and does not hold.
2. **`account_rules_are_paced_per_account`, 58 lines.** `1b44abc64` measured it as redundant with the simulation. It was kept only because it is C31's named pin, which is the owner's call.
3. **The tests of the test fixtures in `tests/transport.rs`, about 331 lines:** `the_scripted_transport_answers_its_forms_and_records_each_request`, `the_scripted_transports_delayed_form_answers_on_its_clock_holding_nothing`, `a_form_is_received_as_encoded_and_a_refusal_records_nothing`, `the_account_transport_answers_by_account_and_holds_the_named_request`, `the_token_transports_hold_or_answer_their_refreshes`.
   - A broken fixture of this kind fails the scenarios that use it.
   - **Condition:** check that each form is used by a scenario that would fail. Unknown; a grep of the daemon's tests for each form settles it.
4. **Shrink to one table:** about 442 lines across `retryable_429_records_before_classification_despite_bad_policy`, `response_classification_precedence_is_status_network_then_protocol`, `full_200_with_truncated_body_is_network_after_observing_policy`, `a_heads_record_names_a_protocol_failure_only_on_a_2xx`, `malformed_200_with_truncated_body_is_network_and_preserves_policy`, `truncated_429_and_500_keep_status_and_record_transfer_evidence`, `a_journaled_location_keeps_its_origin_and_path_and_marks_the_rest`, and `c161_a_silent_body_after_a_500_keeps_its_status`.
   - Each sets up its own server for what is one function of an answer. A table of about 200 lines would hold them all.
   - Net saving: about 240 lines.
5. **Unknown:** whether `every_landed_429_with_an_unusable_retry_after_is_terminal` (C26) duplicates the wire table's row `a_get_429_without_a_usable_retry_after_closes_its_lane` in `daemon/tests/dispatch.rs`. C122 would keep one. Reading that row settles it.

### What must stay, and why (the misses, named)
1. **A fault in the interlock's wiring, masked by a correct limiter.**
   - Tests: `c235_a_full_window_holds_a_send_the_limiter_would_start`, `c235_the_spacing_holds_a_send_the_limiter_would_start`, `c235_an_open_send_holds_its_lane_against_a_send_the_limiter_would_start`.
   - Each resets the limiter behind the choke point (`forgetting`) and expects the interlock alone to hold.
   - If the step stopped asking the interlock, every journal oracle and every daemon scenario would still pass. This is the clearest silent miss in the workspace. Invariant 1 names these tests.
2. **Sends that never finish: hangs and cuts.**
   - Tests: `c161_each_send_is_cut_at_its_deadline_and_frees_its_lane`, `c161_a_dropped_send_releases_its_hold_its_lane_and_its_deadline`, `c161_the_deadline_closes_the_production_transports_connection` (real TCP), `c222_each_send_holds_its_lane_until_its_body_completes`, `c223_a_heads_report_holds_its_lane_until_its_body_ends`.
   - A mock that always answers never makes a silent body. When it was broken, the brief's costly failure, the hang, carried no message.
3. **Credentials going where they must not.** These are absence properties, and a leak cannot be undone.
   - Tests: `c128_a_bearer_goes_only_to_the_api_origin_and_nothing_reaches_either_server`, `c205_the_session_goes_to_the_api_and_the_token_endpoint_alone`, `a_bearer_that_is_no_header_value_fails_at_the_send_in_the_daemons_words`, `a_3xx_is_one_send_one_journal_line_and_no_second_request` (C130: a followed 307 re-sends the refresh token), and the two tables in `session.rs`.
   - A scenario with one mock origin cannot see a send to a second host.
4. **Malformed headers from GGG**: the grammar tables (about 320 lines), `observe_and_wait_for_are_total_at_and_above_deadline_bounds`, and the proptest `a_generated_header_set_parses_within_its_caps_and_the_limiter_survives_it` (about 347 lines).
   - The simulation's model emits only well-formed headers.
   - These are the only holders of 49 grammar mutants (`c4f323e03`). A panic on input from GGG is a crash loop (C47).
   - They are tables already, the form the proposal wants. They could move into the pacing crate, beside the grammar they test. That changes where they live, not how many lines there are.
5. **`pacing_table`**: the only holder of one boundary of `window_at` (`<` against `<=`). Invariant 2 names it.
6. **Invariant 3's closures surviving restarts and damage** (`tests/ladder.rs`, nearly whole).
   - Tests: `c217_a_file_that_cannot_be_read_is_logged_and_read_as_holding_none` (empty, truncated, foreign, unwritable directory), `a_clock_set_back_between_two_readings_starts_no_trial_early`, `an_end_moved_whose_write_failed_is_written_at_the_next_read`, `c217_a_trial_whose_write_fails_does_not_start_and_an_answers_is_logged`, `an_end_read_is_at_most_the_cap_from_now`, `a_trial_answered_the_same_closes_for_twice_as_long_up_to_an_hour` (invariant 3's pin), and the C216 table.
   - Crash recovery, file corruption and clock steps. No scenario reaches them by chance.
7. **Recognising a Cloudflare block** (`rails.rs`): `block_shape_separates_cloudflare_from_origin`, `a_block_is_a_4xx_that_is_not_gggs`, `an_unreachable_origin_is_cloudflares_5xx_status_or_page`.
   - These are tables of exact bodies and headers ("CloudflareFan" in GGG's own JSON is not a block). A scenario sees only the shapes its mock was written with.
8. **The live-run ceiling** (`c218_under_a_ceiling_the_first_429_or_block_meets_it`, `zero_ceiling_refuses_before_the_first_send`, `the_ceiling_counts_every_method_and_halts_at_its_number`) **and `journal_writes_one_flushed_line_without_secrets`** (an absence property).
9. **Faithful fixtures:** `the_hold_spans_a_withheld_body_and_goes_on_a_drop`, `a_send_is_recorded_and_held_in_its_first_poll_until_its_body_ends`, `the_mocks_in_process_face_answers_as_its_tcp_face`.
   - If the hold fixture released early, the lane-holding tests in item 2 would pass without testing anything: a fixture masking a fault.

**How far the "irreversible" argument reaches, in lines:**

| Group | Lines |
| --- | --- |
| Invariant 1 start gating at the choke point (c161 cut, c222, c235, c225, the c219 and c223 choke tests, transport failure counted, spaced behind a block, the two ceiling tests) | about 1,085 |
| Credentials | about 610 |
| Invariant 4 on the wire | about 230 |
| Ladder | 994 |
| Rails block shape and ceiling | about 480 |
| **Total** | **about 3,400** |

The limiter-only arithmetic left in `spec.rs` stands on a weaker footing. It covers `pacing_table`, `mixed_scope…`, `a_declared_policyless_route…` and `c219_the_rules_age…`, about 380 lines. Since C235 it guards waiting time, except for another tool's hits and a reshape, which the interlock does not hold.

### Stakes
Everything outward lives here:
- every request to GGG (invariants 1 and 2);
- never retrying through Cloudflare (invariant 3);
- the user-agent (invariant 4);
- where the bearer and the session cookie go.

The worst unnoticed bug is a path where a send skips the interlock (say, the token refresh or the opening HEAD), hidden while the limiter is right. A later limiter change then produces repeated 429s, and repeated violations revoke the registration. That cannot be undone, and only the c235 tests and the adversary batches would catch it beforehand. The next worst is a bearer sent to a non-API host.

### Diagnosability
The choke-point tests run on a parking clock, so they are deterministic and their waits are exact to the millisecond. A failure names the requests the server got. A daemon scenario that fails its journal oracle sits over about 4,500 lines (choke point, limiter, interlock, ladder, dispatcher). The journal shows the offending send, and the pacing simulation can usually reproduce it as a seed.

The weak spot is hangs. `within_hang` ends the wait at a 120 s ceiling and says which test, but nothing about the state. A dump of the choke point's lanes and closures at the ceiling would fix that, and it is an addition worth making.

### Churn and lock
Last 3 months, at current paths:

| | Added | Deleted |
| --- | --- | --- |
| Source (includes moving the limiter out to pacing, and rails' inline tests) | 13,536 | 8,937 |
| Tests | 11,478 | 4,226 |

Most test churn is new infrastructure: the in-process transports, 1,051 lines (`05fcb1d97`); the simulation and the model, which moved to pacing; the generated headers, 624 lines (`8e3542ad0`). Then come deliberate retirements: `c4f323e03` took `spec.rs` from 5,475 to 4,959 lines.

Lock appears where tests build the choke point through test-only constructors. The transport seam's steps rewrote 440 to 881 test lines for small source changes (`c27557eaa`, `038651378`). That is lock to how the choke point is built, not to what it does. A single builder helper would soften it, with no change to coverage.

### Time
The daemon's slice is cheap. The whole daemon is 16 s summed, and this half's slowest tests are `etas_for_is_eta_for_over_fuzzed_event_orders` at 1.3 s and the generated headers at 0.6 s. Removing item 1 saves about 1.5 s. Time is not the reason to change anything here.

### The trial that would settle it
Run cargo-mutants over `ratelimit/choke.rs`, `ladder.rs` and `rails.rs`. Test them with the pacing crate's tests plus the daemon's scenario tests (`daemon/tests/`, which carry the journal oracles), and leave out `spec.rs`, `tests/ladder.rs` and the inline tests in `rails.rs`.

The survivors are the exact list of what the coarse layer misses. They will include, predicted and checkable, the interlock-wiring mutants and the deadline and hold mutants. Every stored test that kills a survivor stays. Any other is a candidate under C154.

The weekly run covers 427 mutants over invariants 1 and 2 in about 133 minutes across four shards. This subset would be about half a day on one machine. That workflow currently fails on any missed mutant (`test ! -s missed.txt`), and that rule is what has kept these tests dense. The trial measures how much of that density the coarse layer would carry.

### What was read, sampled, and not opened
- **Read whole:** `ratelimit.rs`; the tests in `ratelimit/session.rs`; the test list and spans of `spec.rs` (every test, measured).
- **Read in part:** `spec.rs` lines 1 to 80, 588 to 870, 3,537 to 3,620 and 4,170 to 4,300; `tests/ladder.rs` lines 1 to 40 and 670 to 760; the heads of `tests/transport.rs` and `tests/testing.rs`; `rails.rs` lines 767 to 860 and 1,326 to 1,345; the test-door lines in `choke.rs`, `ladder.rs` and `rails.rs`; `.cargo/mutants.toml`; `weekly.yml`; the retirement commits `c4f323e03` and `1b44abc64`.
- **Classified by name, doc comment and the helpers they call, bodies not read:** most of `spec.rs`'s choke-point tests and most of the ladder and rails tests.
- **Not opened:** the bodies of `choke.rs`, `ladder.rs` and the rails source. `daemon/tests/dispatch.rs` and `daemon/tests/harness.rs` belong to the other analyst; only their test names were searched.
