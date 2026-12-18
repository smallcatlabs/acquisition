# Progressive disclosure: `acquisition-protocol` and `acquisition-client`

Both crates already have most of their tests as a thin first layer. The protocol's wire goldens are that layer, and nothing else can stand in for them. The client's process-level contract file is the same kind of thing. Neither crate has much to remove. What the client holds beyond that is a set of rare-path pins (races, deadlines, stops). They exist because reviews found bugs there that no happy-path run reached.

---

## 1. `acquisition-protocol`

### Verdict

- **Fit: strong, and already in place.** The wire goldens are the coarse detector the concept asks for. Most of what is left is a few hand-written checks that could become rows in that golden table.
- **The number that matters:** about 200 of 1,306 test lines (1,138 under `tests/`, 168 inside `src/`) could go or be folded away. Everything else stays.
- **Main risk:** the concept's audit tool does not reach this crate. Mutation testing changes function bodies, not serde attributes, so a rename, a dropped `default` or a stricter reader would never be planted. Only a golden sees a fault like that.

### What the first layer would be

It is already there. `tests/wire.rs` holds 15 tests, and seven of them are goldens. Each compares one JSON document per variant against `tests/fixtures/wire/`, which holds 41 files. Those cover the request, response, outcome and bootstrap planes, the error-kind, failure-kind and job-state sets, and the frame bound. The variant lists come from serde's own error message, so a variant cannot go unsampled. Every fixture is also read back and written again, so the reader is pinned as well as the writer. The tests are deterministic, take about 0 s, and a failure prints a unified diff. `ACQ_UPDATE_FIXTURES=1` re-records them.

**Why nothing else can do this job.** The client and the daemon both compile the protocol crate from the same source (C10: single version, a mismatch gets replaced). So any end-to-end test in the workspace moves both ends together. A renamed field passes every process test, the CLI's, the MCP's, the verbs', and the client's `contract.rs` alike. The wire shape still matters in three places that end-to-end runs cannot see:

1. **The bootstrap plane** (`hello`, `daemon_stop`). It has to parse across *any* two versions, so a new client can identify and stop an old daemon (C85).
2. **`daemon.db`.** `Outcome` and `JobState` words are stored there (`daemon/entry.rs:280`) and read back by the *next* daemon version. A row that no longer reads is judged `Unreadable` (`daemon/queue.rs:313-322`) and its job tree fails.
3. **`acq jobs --json`.** It prints `JobInfo` and `Outcome` exactly as they go over the wire (`acquisition-cli/src/jobs_cmd.rs:65,118,165`). Agents and scripts branch on those fields and kinds.

**What is missing:** one table of documents written by *older* builds, each of which must read and then write back unchanged. Today that property is spread over hand-written tests (next section).

### What could go (enumerated)

- **`src/realm.rs` tests, 3 of 4, about 55 lines:**
  - `pc_is_omitted_on_the_wire_and_every_other_realm_is_a_segment`
  - `an_unknown_realm_is_refused_not_defaulted`
  - `acceptance_is_per_family_as_documented`

  They are covered by the daemon's URL table in `acquisition-daemon/src/daemon/tests/queue.rs` (around lines 2330–2380, every realm's path), the refusals in `daemon/tests/sessions.rs:392,405` ("do not take realm poe2", "unknown realm ps5") and `acquisition-cli/tests/realm_wire.rs`. The fourth test, `serializes_as_its_lowercase_name`, is **unknown**: I did not find what else would show Realm's serde form.
- **Folded into an "old documents" fixture table** (the tests are removed and their cases become JSON pairs):
  - `c165_a_jobs_times_are_absent_until_they_happen_and_an_old_record_reads_without_them` (49 lines)
  - `c23_a_failure_without_children_reads_and_writes_without_the_field` (25)
  - `c144_a_failure_with_a_payload_round_trips` (23)
  - `c152_the_rails_status_reads_without_the_journal_path_and_past_an_unknown_key` (29)
  - `c166_a_bare_list_is_the_first_page_of_open_jobs` (40)
  - `c144_the_logout_answer_carries_the_keyring_outcome_as_a_field` (31)

  That is 197 lines, replaced by about 40 lines of driver and roughly a dozen small fixtures, a net cut of about 150 lines. No property is lost. Each case is an input and expected-output pair, and the ruling it serves goes in the fixture's name and in `decisions/`.
- Nothing in the seven goldens.

### What must stay, and why

- **The seven goldens and their 41 fixtures.** They are the only detector of wire renames (see above). A rename that slipped through would strand an old daemon's `daemon.db` rows, or break an agent that reads `--json`.
- **`c85_the_bootstrap_plane_is_pinned_and_read_leniently`, about 170 lines.** It checks hellos from future and past builds: reshaped fields, `client_version`/`daemon_version` from before the split, a partial `artifact` that gets dropped, and an error of an unknown kind. If this plane goes wrong, a new `acq` cannot stop the old daemon that holds the world lock. A user would then have to find and kill it by hand. This is a rare path that no same-build run ever takes.
- **`c85_a_versioned_request_refuses_a_field_it_does_not_know`.** This is an absence property ("no variant reads past an unknown field"). It runs over every variant, so a missing `deny_unknown_fields` is named.
- **`c85_the_error_kind_set_is_closed_and_pinned`, `c165_the_failure_kind_set_is_closed_and_pinned`, `c231_…job_states…`.** These are closed sets that frontends and agents branch on. The `c231` set is also the word stored in the ledger.
- **`line_endings.rs::every_kind_the_digest_reads_is_checked_out_with_lf_everywhere`, 32 lines.** It checks a fault that exists only on Windows: a CRLF checkout gives a different contract revision, so every Windows client would replace a daemon it should use. No Linux run sees that.
- **`provider.rs::c88_the_build_decides_the_default…`, 55 lines.** It is the only test of the *released* default (`real(None, true)`) inside the gate. `tools/release-smoke.sh` runs only in `release.yml`. If a development build defaulted to the real provider, test traffic would reach GGG.
- **`job.rs::target_labels_lead_with_a_non_pc_realm_only`, 43 lines: unknown.** I did not find a golden that shows a non-pc job label. Settled by grepping the CLI and verbs goldens for `xbox/`-style job targets.

### Stakes

- The protocol crate never talks to GGG. Its stakes come from the three places above:
  - A broken bootstrap leaves an unstoppable stale daemon (fixable by hand).
  - A renamed outcome or state fails the previous lifetime's open jobs on upgrade. Resubmitting recovers them, but the user sees failures nobody intended.
  - A renamed `--json` field breaks agent scripts without any error.
- None of this is irreversible in the sense of invariants 1–5. The worst unnoticed bug is a stored outcome that the next release cannot read. It shows up only at a real upgrade and only on a real `daemon.db`.

### Diagnosability

- Excellent. The tests are deterministic, run in about 0 s, and every failure is a unified diff naming the fixture file.
- The pin collects every drifted document before it fails, so one run shows the whole change.

### Churn and lock

- Over the last three months, excluding the commit that created the repository: source +922/−478, `wire.rs` +534/−95, fixtures +384/−271.
- Almost all fixture churn rode along with an intended wire change and was re-recorded. The largest single edit, `7ff7e08cd`, was 211/211 lines across 25 files, from a key-order change, and was mechanical.
- The test code that keeps growing is the hand-written "an old document still reads" test that each additive field brings with it: c144, c152, c165, c166, c23, c231. Folding them into a table stops that growth.
- The goldens themselves cost little lock: you re-record them and read the diff.

### The trial that would settle it

Plant about 12 serde-attribute faults by hand, one at a time:

- a `rename` on a field
- a dropped `#[serde(default)]` on a field older daemons omit
- a dropped `skip_serializing_if`
- `deny_unknown_fields` added to `RailsStatus`
- a stricter `Bootstrap::read`
- a renamed `JobState`
- a reordered `ErrorKind`

For each, run (a) `wire.rs` alone and (b) the whole workspace minus `wire.rs`. The prediction is that (a) catches nearly all of them and (b) almost none. It takes half a day, including the build time. It also shows why mutation testing cannot audit this crate.

### What was read, sampled, and not opened

- **Read whole:** `tests/wire.rs`, `tests/main.rs`, `tests/line_endings.rs`, `build.rs`, `digest.rs`, `src/lib.rs`, and the test modules of `provider.rs`, `realm.rs` and `job.rs`.
- **Sampled:** the module doc of `src/protocol.rs`, the persistence path in the daemon's `queue.rs`/`entry.rs`, and the realm URL table in `queue.rs`.
- **Not opened:** the bodies of `protocol.rs`, `status.rs` and `artifact.rs`, and the fixture JSON contents (I listed them only).

---

## 2. `acquisition-client`

### Verdict

- **Fit: partial.** The black-box `tests/contract.rs` (19 tests: a real daemon process, raw frames, scripted foreign peers) already is the first layer. It changed little when the door was rewritten. The in-source tests are mostly forced interleavings of rare paths, and no boundary run can produce those orderings.
- **The number that matters:** about 70 test lines can go outright and about 120 more by reshaping, out of 6,919. Of those, 3,194 are the shared harness, which is infrastructure rather than tests. About 185 lines are unknown.
- **Main risk:** the client's bugs live in races and deadlines: spawn races, a stop that only looks finished, a read dropped halfway. A coarse layer either never fires on them or fires as a flake, and a flake gives an agent nothing to work from.

### What the first layer would be

- **Keep `tests/contract.rs` as the detector**, 1,734 lines and 19 tests. It is wire-level and process-level, waits on states rather than clocks (C137), and runs in about 9 s summed. That covers the boundary: hello across a contract mismatch, stop across one, foreign and other-world daemons, spawn races, deadlines at zero, malformed and oversize frames, subscription lag and restart, error kinds, and invariant 4.
- **Keep the door table** (`src/door.rs`, 42 named event-script rows in one synchronous test, about 0 s). It is already data: a pure state machine (C157) driven by scripts. As a first-layer asset it is better than any end-to-end run, because each row is one rare path, named.
- **Missing:**
  1. A *generated* workload over the door machine: random event scripts checked against safety invariants. Examples: an observe door never emits Spawn or Stop, an autonomous door never replaces, `ACQ_NO_SPAWN` never spawns, every script ends in exactly one Report. This would catch the paths the 42 rows do not list. It might be 80–120 lines, and it would add coverage without replacing the table.
  2. A transcript golden for `c85_error_kinds_classify_the_domain_failures_a_client_can_stage`: request in, (kind, message) out, re-recordable, in place of 220 lines of hand assertions.

### What could go (enumerated)

- **`src/frame.rs`, two tests, about 25 lines:** `a_line_over_the_bound_is_discarded_through_its_newline` and `an_oversize_line_cut_off_by_the_close_is_a_close`. Both are covered by the property `a_generated_stream_reads_as_its_reference_split_and_decodes_without_panic`. Its generator draws pieces of exactly `max` and `max+1` bytes and unterminated tails, at buffer capacities from 1 to 64, and checks against a reference split.
- **`src/client.rs`, `a_test_that_moves_the_environment_restores_it_before_its_scratch_goes`, about 45 lines.** It tests the test helper `Moved`, not the product. No product test covers it, because it guards test isolation and nothing else.
- **Reshaped:** `contract.rs::c85_error_kinds_classify_the_domain_failures_a_client_can_stage`, 220 lines, becomes a transcript golden of about 60 lines plus a data file, a net cut of about 120. The coverage stays the same, and it fits C153 (one wording, one golden).
- **Unknown, about 185 lines:**
  - `client.rs::c84_a_daemon_of_another_contract_artifact_or_provider_is_not_this_clients` (about 135 lines, a pure verdict matrix)
  - `artifact.rs::c84_a_copy_is_the_same_artifact_and_other_bytes_are_another` (about 50)

  The CLI's `daemon_observe.rs` (`c10_observation_never_spawns_or_replaces…`, `c84_the_artifact_dimension_is…`) may cover each dimension at process level. That is settled by reading those two CLI tests against the matrix's rows.

### What must stay, and why

- **Spawn race and lock** (C147). `contract.rs::c147_a_spawn_race_is_won_however_late_the_winner_starts`, `…lost_the_world_lock_and_finds_no_winner…`, and `client.rs::c147_a_winner_found_on_the_last_poll_is_handshaken`, `c147_a_look_whose_connect_succeeds_after_its_deadline_finds_no_winner` and `c147_a_startup_deadline_armed_after_a_spent_one_is_pending`. Two frontends that start at once are a real situation, but no scripted scenario reaches these orderings. The last three tests inject a clock or a seam to force the order. Several came out of reviews (commits `48b624782`, `6015d64db`, `5b67147c4`, "h3 fixes").
- **A stop means gone.** `client.rs::a_stop_acknowledged_by_a_daemon_that_lingers_is_not_a_daemon_gone`, `a_stop_is_gone_only_once_the_endpoint_it_connected_to_is` (forces the tie at the deadline), `a_look_that_fails_is_no_absence` and `a_stop_the_daemon_did_not_acknowledge_is_not_a_stop`. These are absence properties: a false "gone" tells the user nothing is running while a daemon still holds the world and may still be sending. They came from a daemon-safety review (`1c9a3cca3`, `8d916f953`, `c526a3c37`).
- **Reading a frame that a `select!` cancelled.** `frame.rs::a_read_dropped_midway_resumes_its_line` and `an_oversize_read_dropped_midway_is_still_one_oversize`. A lost half-line would attach a response to the wrong request, and only a cancelled read reaches this path. The property above never cancels.
- **Deadlines at expiry** (C137, C86). The three `c137_` tests in `contract.rs`, `c86_an_unresponsive_report_names…`, and in `client.rs` `c137_the_hello_deadline_keeps_the_default_for_a_value_it_cannot_hold` (a knob of `u64::MAX` once overflowed the `Instant` addition, which is a crash) and `c137_a_hello_reply_is_in_time_only_before_its_deadline`.
- **Adversarial input.** `contract.rs::c127_a_refusal_quoting_a_huge_client_value_fits_the_response_frame` sends a 20 MB value. A refusal larger than the frame was once discarded, and the structured error was lost without a sign. A happy-path run never sends that.
- **The daemon's exit on a shared world.** `c83_a_daemon_on_its_way_out_never_unlinks_a_successors_socket` covers a stop followed within a second by a start, which loses the new daemon's socket. `c193_a_started_daemon_holds_its_builds_lock…`.
- **Invariant 4.** `the_built_daemon_carries_the_registrations_user_agent`, written out where no daemon edit can reach it.
- **The door table**, all 42 rows. It is the enumerated list of rare transitions. Its cost is low: +1,270/−70 lines in three months, almost all from its creation; since then the largest edit was `8e7b1c8a9` at +20/−46.
- **`locator.rs::c82_…`.** Its other holder, `tools/release-smoke.sh`, runs only when a release is cut, never in the gate.

### Stakes

- The client never talks to GGG. It does decide whether to spawn, use, replace or stop a daemon, and whether to report one as gone. C10's own history records that an observer which replaced a daemon once cost a live run.
- **Worst unnoticed bug:** a stop reported as "gone" while the daemon lives on, or a door that replaces a live real-mode daemon in the middle of a run. Either loses a run's work and misleads the user. Neither breaks the invariants directly, because the world lock and the per-user real-mode lock stop two daemons sharing a world.
- **Second worst:** a cancelled frame read that attaches a response to the wrong request.
- Invariant 4's outside check lives here. If it is lost and both copies of the user-agent are edited, a release goes out under the wrong registration string. That is reputational and hard to take back.

### Diagnosability

- **Good:**
  - The tests wait on states, not clocks.
  - A daemon that does not come up prints its stderr (`did_not_come_up`).
  - `Proc` names the executable and pid on panic.
  - The door table names the row that failed.
  - The frame property prints its seed (a fresh seed each run, which can be replayed with `PROPTEST_RNG_SEED`).
- **Bad, and it matters for the concept:**
  - The harness's `Scratch` deletes the test's whole world (daemon log, `daemon.db`, journal) when the test ends, *even when it fails* (`remove_scratch` in `tests/harness/mod.rs:82-101` only switches from panicking to printing). An agent sent to find a cause from the failure alone has lost the trace it most needs.
  - A hang ends at nextest's ceiling with only what the test chose to `eprintln`. That is the same costly case the pacing crate met.
  - The journal is off by default (`ACQ_JOURNAL=0` in `isolation`).

### Churn and lock

- Over three months: source +4,221/−1,371 (including about 1,945 in-source test lines), `contract.rs` +1,307/−785, harness +3,524/−330 (60 commits).
- The biggest internal change, the door turned into a state machine (`a2f674179`), added 1,167 lines to `door.rs` and rewrote `client.rs` (+496/−320). It touched `contract.rs` by only +55/−96, so the boundary file did not lock the design.
- The test churn that did happen was largely test-only rework for flakiness: `371bb1bba` +95/−92 "the test is the peer", `930084f8f`, `6a30b1891` "wait on states, never on a clock", `14ae7051d`. That churn is the price of testing races at all.

### The shared harness: what it costs and gives

- **Gives:**
  - One isolation list that removes every `ACQ_*` variable and forces the mock provider, no keyring and a scratch world. That keeps every process test off GGG and off the owner's store, which is protection for invariant 1 and C88 by structure.
  - Locating and starting `acqd`, a pinned "now" (`ACQ_NOW`), the seeded world written through the store's own ingest, the journey facts, a headless-browser driver, and the golden diff.
  - Above all, a send-journal oracle: `assert_journal_holds` checks no 429, every window at or under its maximum, a HEAD exactly on an unopened route, exact GETs per route and league, and token POSTs. A first layer elsewhere would be built on these pieces.
- **Costs:**
  - 3,194 lines (mod 1,294, browser 1,017, seeded 667, journey 128, diff 76, temp 12), included by `#[path]` into about seven consumer binaries (verbs, CLI, MCP, desktop, window, and `diff.rs` into protocol, pacing and search), so it is compiled again in each.
  - It is the most changed test code in the crate.
  - It needs `cargo build --workspace` first, and each test is its own process with a process-wide lock.
- **To make it a first-layer base:**
  1. Turn the journal on by default and run the generic half of `assert_journal_holds` (no 429, windows at or under maximum, no send from another pid) when each daemon `Proc` is dropped. Every end-to-end test then becomes an invariant-2 detector at no extra cost.
  2. Keep the scratch when a test fails, or copy its `logs/` and journal into a kept folder, so a failure carries its trace.

### The trial that would settle it

Run cargo-mutants over `src/client.rs`, `src/door.rs` and `src/frame.rs` twice:

- (a) with `contract.rs` plus the door table alone
- (b) with everything

The mutants that (a) misses and (b) catches are the true cost of dropping the in-source tests. The prediction is that they cluster in the stop, look and deadline functions. That is the same shape as the pacing crate, where the misses sat in functions the coarse layer never called. Expect a day of machine time (each mutant rebuilds the client's test binaries; `acqd` is not rebuilt, because the daemon does not link the client) and an hour of reading. Separately, flip the harness to keep the scratch on failure and journal by default, and see whether any test changes its result.

### What was read, sampled, and not opened

- **Read whole:** `src/lib.rs`, `src/tests/generated.rs`, the tests in `src/frame.rs`, `src/locator.rs`, and the test-name lists of `src/door.rs` (42 rows) and `src/client.rs` (12 tests).
- **Read in part:**
  - `contract.rs`: lines 1–60, 160–300, 900–1300 and 1440–1734, so 11 of its 19 tests in full.
  - `client.rs`: tests at 2400–2680, 2780–2830, and the openings of 2990 and 3090.
  - `door.rs`: the module doc and the last 120 lines of the table.
  - Harness `mod.rs`: isolation, `Proc`, start, journal oracle and session.
  - The openings of `seeded.rs`, `journey.rs` and `browser.rs`.
- **Not opened:** the driver body of `client.rs` (lines 1–2266), `endpoint.rs`, the body of `artifact.rs`, the rest of `browser.rs` and `seeded.rs`, and these `contract.rs` tests: `c85_a_client_identifies_and_stops_a_foreign_daemon…`, `c83_a_daemon_on_another_world…`, `c137_an_observe_request…`, `c86_…`, and the two subscription tests.
