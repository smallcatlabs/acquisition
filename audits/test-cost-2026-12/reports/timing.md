# Acquisition workspace — build and test timing report

Machine: 4 cores, 15 GB RAM, Linux, rustc/cargo 1.99.0 (toolchain pinned), cargo-nextest 0.9.154
(prebuilt binary from GitHub releases). HEAD `cc7541aba`. Linker in use by default: **rust-lld**
(`readelf -p .comment target/debug/acqd` → `Linker: LLD 23.1.1`), so "switch to lld" is already done.
All runs sequential, one cargo at a time. Working tree left clean (`git status --short` empty).

Raw data next to this file:
- `per-test-timings.csv` — every test, baseline profile (opt-level 1 workspace), seconds, sorted.
- `per-test-timings-opt0.csv`, `per-test-timings-hybrid.csv` — same under the two experiments.
- `t/measure.tsv` — every timed command (label, wall s, rc, units compiled, executables relinked, nextest summary, which).
- `t/run2.jsonl` (baseline libtest-json-plus stream), `t/gate.out`, `t/gate-store.out`, `t/*.err` logs.
- `measure.sh`, `scenario.sh`, `exp.sh`, `py/*.py` — the scripts that produced the numbers.

## Environment caveats (read first)

- The session runs as **root**. Chromium refuses to start as root without `--no-sandbox`; the browser
  tests were run with `ACQ_TEST_BROWSER=<scratch>/bin/chrome`, a two-line wrapper that execs
  `/opt/pw-browsers/chromium-1243/chrome-linux64/chrome --no-sandbox "$@"`.
- Root also ignores file permissions, so **11 tests fail here for environmental reasons** (9 daemon
  "unwritable index / unreadable file" tests, `cli browser::a_scratch_held_a_moment…`,
  `cli error_kind::c144_the_printed_logout_command_runs_as_printed`). They fail in ~10 ms–0.6 s, so they do not
  distort the timings. The gate's `test` stage is therefore red here; the timings are still valid.
- No poe1 clone, so `trade` stage skipped 4 checks (as designed, C198).
- Without `/usr/bin/time`, CPU time is bash `time` user+sys (counts reaped children) plus `vmstat 1`.

## 1. Cold build

| Command (empty `target/`, deps pre-fetched) | Wall | user+sys CPU | Avg cores busy |
|---|---|---|---|
| `cargo build --workspace --timings` | **6m00s** | 16m07s + 37s | 2.8 / 4 |
| then `cargo nextest run --workspace --all-targets --no-run --timings` | **3m45s** | 13m24s + 36s | 3.7 / 4 |
| **total cold to first test** | **~9m45s** | | |
| `cargo check --workspace --all-targets` (deps' build scripts already built) | 53s | | |

The plain build has 350 units: 1007 unit-s in dependencies, 370 unit-s in workspace crates.
Top units of the cold **build** (unit-seconds, rustc wall per unit):

| s | unit | note |
|---|---|---|
| **146.9** | `acquisition-search` lib | 24 s frontend, **122 s codegen** at opt-level 1; on the critical path (starts at 162 s) |
| 57.6 | `libsqlite3-sys` build script | bundled SQLite C compile |
| 50.5 | `darling_core` | proc-macro dep compiled at **opt-level 2** (see below) |
| 48.5 / 45.5 | `zbus` / `zbus_macros` | keyring → secret-service → zbus (Linux) |
| 40.7 | `acquisition-cli` bin `acq` | |
| 40.3 | `acquisition-plan` lib | 34 s codegen |
| 38.2 | `rustls` | |
| 31.8 / 31.0 | `syn` 3.0.10 and `syn` 2.0.119 | two major versions of syn, both at opt-level 2 |
| 30.6 | `acquisition-daemon` lib | |
| 30.5 | `rmcp` | |
| 30.4 | `acquisition-store` lib | |
| 26.4, 23.3, 20.6, 18.7, 17.5, 17.3, 15.9, 14.1 | async-trait, serde_derive, zerofrom-derive, yoke-derive, clap_derive, schemars_derive, tracing-attributes, thiserror-impl | proc macros |

Observation: `[profile.dev.package."*"] opt-level = 2` also applies to **proc macros and build-script
dependencies** (package overrides beat `build-override`), so syn ×2, darling, zbus_macros and every
derive crate are compiled optimised: roughly 300 unit-s of the 1007 dep unit-s are proc-macro/syn work.
A `[profile.dev.build-override]` alone would not change it (the `"*"` override takes precedence);
it would take per-package overrides. Cold-build-only cost; not measured as an experiment.

Top units of the cold **test-binary** build (847 unit-s, 833 of them workspace):

| s | unit | lines compiled into it |
|---|---|---|
| **173.3** | `acquisition-daemon` lib (test) | whole daemon, 55.9k lines, of which 35.6k are `src/**/tests/` |
| **152.9** | `acquisition-search` `tests/main.rs` | 44.7k lines of integration tests |
| **103.2** | `acquisition-search` lib (test) | 52.6k lines |
| 63.9 | `acquisition-plan` lib (test) | 9.9k |
| 59.7 | `acquisition-store` lib (test) | 12.2k |
| 38.4 | `acquisition-cli` `tests/main.rs` | 35.0k |
| 24.2 | `acquisition-cli` bin `acq` (test) | 26.7k |
| 23.3 | `acquisition-mcp` `tests/main.rs` | 8.8k |
| 21.2, 18.4 | `acquisition-verbs` `daemon`, `documents` test binaries | |
| 17.2 | `acquisition-window` `tests/main.rs` | |
| 16.3, 16.2 | `acquisition-client` contract, lib (test) | |

### Test binaries

`cargo nextest list --workspace --all-targets`: **43 binaries** for 13 crates, 2154 tests listed
(2151 run). 1006 MB of test executables. 13 of the 43 are `examples/` built as test targets with 0
tests (7.2 MB each, ~0.2–0.6 s each to build) and `acqd`'s bin target (0 tests).

| MB | tests | binary |
|---|---|---|
| **214.0** | 491 | `acquisition-search::main` |
| 58.1 | 413 | `acquisition-daemon` (lib) |
| 55.9 | 63 | `acquisition-cli::bin/acq` |
| 46.6 | 303 | `acquisition-cli::main` |
| 43.8 / 42.6 | 72 / 49 | `acquisition-verbs::documents` / `::daemon` |
| 38.6 | 45 | `acquisition-window::main` |
| 35.6 | 65 | `acquisition-search` (lib) |
| 33.2 | 94 | `acquisition-mcp::main` |
| 29.3 … 7.2 | | the other 34 |

The 214 MB search test binary has a 153 MB `.rodata`: **the same JSON fixtures are `include_str!`ed
by several test modules and land in the binary once per module** — `captures.json` (18.8 MB) ×5,
`bodies.json` (11.7 MB) ×3, `stats-2026-11-17.json` (2.1 MB) ×4 (counted by searching the binary for a
200-byte slice of each file). ~138 MB of duplicated fixture bytes, rewritten on every relink of that
binary and parsed again by every test process that touches it.

Linking: cargo's timings do not separate link time. Measured indirectly: switching the linker from
rust-lld to mold (§6) changed nothing measurable, so linking is not a major share of any scenario.

## 2. Full test run

`ACQ_TEST_BROWSER=… NEXTEST_EXPERIMENTAL_LIBTEST_JSON=1 cargo nextest run --workspace --all-targets --message-format libtest-json-plus`
(binaries already built):

| | value |
|---|---|
| wall | **3m14.6s** (nextest summary 193.9 s); a second run inside the gate: 192 s |
| user + sys CPU | 7m24s + 1m00s = 504 s → 2.6 of 4 cores by bash `time` |
| vmstat mean idle | 21 % (first ~80 s: 25–45 % idle; middle: 0–5 % idle) |
| sum of per-test wall | 773.8 test-seconds (→ ideal 4-core wall ≈ 194 s, i.e. the run is ~fully packed) |

So the run is mostly CPU-bound with a wait-bound component (Chromium and real-time daemon tests
early in the run). The three longest tests (36, 35, 30 s) set a floor on the tail.

Distribution:

| duration | tests | test-seconds | share |
|---|---|---|---|
| < 0.05 s | 1260 | 18.0 | 2.3 % |
| 0.05–0.1 | 154 | 11.3 | 1.5 % |
| 0.1–0.25 | 338 | 55.9 | 7.2 % |
| 0.25–0.5 | 178 | 63.6 | 8.2 % |
| 0.5–1 | 68 | 45.3 | 5.9 % |
| 1–2 | 63 | 91.4 | 11.8 % |
| 2–5 | 67 | 208.8 | 27.0 % |
| 5–10 | 14 | 88.2 | 11.4 % |
| 10–30 | 6 | 89.3 | 11.5 % |
| ≥ 30 | 3 | 102.0 | 13.2 % |

**153 tests (7 %) take ≥ 1 s and account for 580 s = 75 % of all test time.** 1260 tests (59 %)
finish under 50 ms.

By binary (test-seconds): search::main 285.7 (490 tests), cli::main 227.1 (303), desktop::main 124.5
(40), verbs::daemon 33.0, mcp::main 31.5, window::main 16.3, daemon lib 12.9 (412 tests!), store lib
11.6, client::contract 7.2, cli bin 6.3, search lib 6.0, plan lib 4.1, rest < 2 each.

### By cause (classification by binary/module; ratio = same test at opt-level 0 ÷ opt-level 1)

| class | tests | test-s | ≥1 s tests / s | opt0÷opt1 | why slow |
|---|---|---|---|---|---|
| process e2e (spawns `acqd`, `acq`, `acq-mcp`; cli::main, mcp::main, verbs::daemon, client::contract, …) | 452 | 272.5 (35 %) | 65 / 200 | **1.54**; the slowest ones **≈1.0** | real processes, sockets, the mock on the **system clock with GGG's real rate-limit windows** (`ACQ_MOCK_WINDOW_DIVISOR` is never set by the harness), 200 ms send spacing, start/stop/idle deadlines. Wait-bound: `new_league` 19.0 s → 18.0 s at opt0, `store_answers` 16.9 → 17.3, `apply_loop` 16.7 → 16.9 |
| search corpus replay (trade_forms, trade_oracle, kept, ranged, percentile, …) | 133 | 157.4 (20 %) | 14 / 136 | 2.39 | CPU: parse 12–19 MB captured JSON, build a SQLite store per league, translate and match every stat id over the corpus, all in opt-level-1 workspace code. Top 3 tests of the suite: 36.5, 35.5, 30.0 s |
| headless browser (desktop::main, cli `browser::`) | 57 | 154.4 (20 %) | 47 / 151 | 2.01 | starts Chromium per test, drives the page; also `acqd` behind it |
| search generated/property (`generated_*`, `properties::`) | 33 | 69.2 (9 %) | 18 / 65 | 2.34 | proptest-style generated cases; `ACQ_CASES` unset = a reduced count (CI sets `ACQ_CASES=full`) |
| search other integration | 324 | 59.1 (8 %) | 3 / 8 | 2.12 | mostly fast |
| in-process lib/unit (daemon lib on a manual clock, store, plan, protocol, …) | 1152 | 61.2 (8 %) | 6 / 20 | 2.92 | fast: the daemon's 412 in-process tests total 12.9 s |

Top 40 slowest (baseline):

```
 36.46 search::main  trade_forms::the_choice_before_7e_every_captured_line_is_met_by_its_ids_presence
 35.48 search::main  trade_oracle::c113_every_item_the_site_returned_is_matched_or_a_named_row
 30.04 search::main  kept::every_load_over_a_moving_store_is_the_reference_whatever_was_kept
 19.00 cli::main     new_league::a_new_league_starts_empty_beside_standard_and_a_typo_is_named
 16.92 cli::main     store_answers::a_store_whose_files_are_gone_is_logged_into_and_restored
 16.74 cli::main     apply_loop::the_plan_apply_replan_loop_closes_against_the_mock
 13.56 mcp::main     counted_tasks::counted_tasks_through_both_doors
 12.49 search::main  generated_explain::explain_is_the_transformed_query_asked_at_every_path_and_in_every_spelling
 10.61 desktop::main window::searches_are_added_switched_named_and_closed_by_their_tabs_and_kept_through_a_reload
  9.66 desktop::main launch::the_window_ends_when_its_page_has_gone_and_not_at_a_reload
  8.22 desktop::main window::a_click_refreshes_the_league_shown_and_no_older_answer_of_the_round_is_drawn
  7.16 desktop::main launch::a_browser_that_does_not_end_when_asked_is_ended_all_the_same
  6.43 cli::main     web::the_refresh_loop_runs_through_the_pages
  6.37 cli::main     journey::a_first_session_reads_as_a_user_meets_it_and_the_journal_holds
  6.36 search::main  ranged::c94_every_row_of_the_ranged_expected_answers_is_answered_as_the_row_says
  6.02 desktop::main window::the_refresh_draws_the_rounds_lines_and_its_button_is_stop_while_the_round_is_open
  5.74 desktop::main window::a_refused_form_keeps_its_rows_and_says_the_refusals_words
  5.72 cli::main     browser::two_stat_groups_one_weighted_are_made_edited_and_run_from_the_page
  5.67 cli::main     seat_faults::an_apply_ends_by_saying_what_a_new_plan_would_still_fetch
  5.49 verbs::daemon a_daemon_exits_idle_while_a_round_that_is_over_is_read
  5.24 mcp::main     journey::a_first_session_through_the_tools_holds_the_journeys_facts
  5.14 desktop::main launch::the_window_opens_in_the_browser_named_and_ends_with_it_leaving_no_profile
  5.01 search::main  percentile::c101_every_row_of_the_percentile_expected_answers_is_answered_as_the_row_says
  4.93 search::main  answer::c204_a_scope_of_places_answers_what_their_terms_select_before_the_query
  4.71 search::main  generated_cross_checks::two_parts_of_an_answer_agree_and_a_copy_moves_only_what_the_rule_says_3
  4.61 search::main  generated_cross_checks::…_2
  4.52 search::main  generated_equivalence::invariant_7_a_rewrite_that_changes_no_meaning_changes_no_answer
  4.50 search::main  generated_completion::c93_what_is_decided_on_the_stored_item_is_decided_so_under_every_completion
  4.47 cli::main     apply_loop::c231_an_apply_whose_stored_facts_dropped_a_tab_and_a_substash_ends_done_naming_them
  4.42 store lib     digest::tests::every_commit_leaves_each_locations_digest_settled_and_its_own
  4.39 search::main  generated_cross_checks::…_4
  4.39 desktop::main window::a_switch_of_search_lets_go_all_the_page_held_of_the_one_before
  4.27 cli::main     browser::the_count_beside_search_says_how_many_clauses_would_not_run
  4.26 cli::main     seat_faults::every_printed_next_runs_as_printed_with_a_store_only_account_known
  4.17 search::main  generated_rows::c90_a_row_named_answers_as_the_row_alone
  4.17 cli::main     seat_faults::an_applied_plan_says_its_listings_before_the_plan_and_its_own_age_now
  4.12 search::main  generated_cross_checks::…_1
  3.88 search lib    show::tests::a_lines_value_is_the_translations_for_every_stat_it_displays_as
  3.80 desktop::main window::a_stat_is_picked_by_the_finder_bounded_grouped_and_kept_through_a_reload
  3.79 cli bin acq   web::fill::tests::the_fill_parts_every_captured_site_search_into_what_the_form_sends_and_what_it_names
```

Knobs found: `ACQ_CASES` (`full` in CI; unset = reduced, e.g. "a sixteenth" in trade_translate),
`PROPTEST_RNG_SEED`, `ACQ_MOCK_WINDOW_DIVISOR` (divides the mock's windows; **not** used by the test
harnesses), `ACQ_TEST_BROWSER`, `ACQ_UPDATE_FIXTURES`, nextest profile `ci` (slow-timeout 60 s).

## 3. Incremental loop

Method (`scenario.sh`): before each scenario every artifact set is brought up to date ("settle":
`nextest --workspace --no-run`, `nextest -p <pkg> --no-run`, `check --workspace --all-targets`); then
a one-line statement `let _ = std::hint::black_box(N);` is inserted at the top of one function, and each
measured command sees exactly one edit of that file since its own last run. Then `git checkout` and
settle. (A first pass without settling double-counted the previous scenario's revert; those rows are
kept in `t/measure.tsv` under the first header and are not used here.)

| touched file | (a) rebuild **all** test binaries `nextest --workspace --all-targets --no-run` | (b) rebuild + run that crate `nextest -p <crate> --all-targets` | (c) `cargo check --workspace --all-targets` | what relinks |
|---|---|---|---|---|
| store `src/age.rs` | **74–95 s** (5 runs: 94.7, 75.3, 74.2, 74.2, 72.3) | 7.4 s (run 3.7 s) | 7.5 s | 34 executables: every workspace unit but loopback/transport; daemon lib-test alone is 72 s of it |
| protocol `src/job.rs` | **96 s** | 5.7 s (run 0.03 s) | 7.9 s | 33 executables, same fan-out |
| daemon `src/ladder.rs` | 32.5 s | 36.1 s (run 4.1 s) | 1.9 s | acqd ×2, daemon lib-test, 2 daemon integration binaries |
| daemon test `src/daemon/tests/dispatch.rs` | 35.7 s | 39.7 s (run 4.1 s) | 2.5 s | daemon lib-test only |
| search `src/eval.rs` | 49.0 s | **126 s** (build ~35 s, run 82 s) | 6.8 s | 22 executables (verbs, window, cli, mcp, desktop) |
| cli `src/leagues_cmd.rs` | 8.3 s | 65 s (run 57 s) | 1.2 s | `acq` ×2 |
| cli test `tests/new_league.rs` | 11.4 s | 68.5 s (run 57 s) | 1.2 s | cli `main` only |

Two traps found while measuring:

1. **`-p` changes the feature graph.** The first `cargo nextest run -p <crate>` after `--workspace`
   builds recompiles shared dependencies with that package's own feature set (resolver 2):
   `-p acquisition-store` 48 s (17 units incl. serde, syn, rusqlite, proptest), `-p acquisition-daemon`
   113 s (28 units), `-p acquisition-search` 153 s, `-p acquisition-cli` 34 s. Both sets then coexist
   in `target/` (warm afterwards), but each `-p` set doubles that part of the disk and incremental dirs.
2. **Edits that shift lines cost about twice edits that do not** at the current opt-level 1 + debug 1:
   editing a literal in place in the daemon test file → 17.1–17.8 s to result (5 runs); inserting or
   removing a line → 35.7–46.3 s. Line shifts change the span/line info (debuginfo, panic
   `Location`s) of every later function in the file, invalidating far more of the incremental cache.

### (vii) the inner-loop number: edit a daemon test file → one test's result

`cargo nextest run -p acquisition-daemon --lib dispatch` (40 tests, 0.24 s to run):

| edit | latency |
|---|---|
| a realistic edit (adds/removes a line) | **36–46 s** |
| a same-position edit (literal changed) | 17–18 s |
| `cargo test -p acquisition-daemon --lib dispatch` instead of nextest | 17.4 s (same; the runner is not the cost) |

The cost is entirely rustc re-compiling the daemon's lib-test unit (55.9k lines incl. 35.6k of tests,
one compilation unit, at opt-level 1). Single CLI journey test after a cli test edit: 21.6–29.9 s,
of which the test itself is 18.9 s (wait-bound). Search src edit → 8 `answer::c204` tests: 33 s (3.8 s run).

## 4. The full gate

`tools/gate.sh` (with `ACQ_TEST_BROWSER` set; red only because of the 11 root-environment failures):

| stage | warm tree, nothing changed | after one store touch | cold winclippy/clippy |
|---|---|---|---|
| build | 4 | 21 | |
| test | 192 | **232** (test-binary rebuild + run) | |
| clippy | 0 (warm) | 11 | 30 (first run) |
| winclippy | 1 (warm) | 9 | **103** (first run) |
| doc | 0–3 | 5 | |
| fmt | 4 | 4 | |
| diff, docs, arch, trade, bothy, features, artifacts, tree | 0, 2, 5, 6, 0–1, 2–3, 2, 0 | same | |
| **total wall** | **5m54s** (incl. first-time clippy/winclippy) | **4m59s** | |

The gate's cost is the `test` stage (≈80 % of it); everything else is ≈ 40 s after a touch.
`tools/gate.sh --docs` (diff, docs, arch, trade, bothy) ≈ 13–14 s and builds no Rust.

## 5. Structural causes

- **Fan-out from the bottom crates.** A store or protocol edit recompiles 11 workspace crates and
  relinks 34 executables; the critical path is the daemon's lib-test unit (72 s in the store-touch
  `--timings`), then search, then cli `main`. C1's layering is good for linking but the store and the
  protocol sit under everything, and the daemon's 35.6k lines of `#[cfg(test)]` modules inside `src/`
  mean the daemon's tests are recompiled whenever *anything* under the daemon changes, even a store
  helper the tests never call.
- **Three giant compilation units dominate:** daemon lib-test (56k lines, 173 s cold), search
  `tests/main.rs` (44.7k lines, 153 s cold), search lib (52.6k lines, 147 s cold for the plain lib,
  103 s for its test unit). Rust compiles a crate as one unit: test-binary merging (C122) cut link
  count but made each edit of a test file recompile the whole 35–45k-line test crate.
- **opt-level 1 on workspace code** (Cargo.toml `[profile.dev] opt-level = 1`) is the single biggest
  build-time knob in the loop (see §6: 74 s → 27 s, 38 s → 7 s), and it only pays for itself in a few
  CPU-heavy crates (search, store, plan).
- **Real time in process tests.** The e2e harness runs the mock on the system clock with GGG's real
  windows; the slowest e2e tests do not get faster with optimisation at all.
- **Fixtures**: ~30 MB of JSON fixtures embedded 3–5 times each in one binary (138 MB duplicated
  `.rodata`), and parsed again in every test process (nextest is process-per-test).
- **43 test binaries**, 13 of which are examples built as test targets with 0 tests and `acqd`'s bin
  target with 0 tests; cheap individually (0.2–0.6 s each) but each relinks on every store touch.
- **Proc macros at opt-level 2** via `package."*"` (cold build only): syn ×2 versions (31 s each),
  darling 50 s, zbus_macros 45 s, async-trait 26 s, serde_derive 23 s …
- Dependency weight: zbus/secret-service (keyring, Linux), rustls, rmcp, libsqlite3-sys (58 s build
  script, compiled twice: once per feature set: search's dev-dep asks for `bundled`, `hooks`).
- Process count: every test in a separate process (nextest), and ~450 tests spawn `acqd`/`acq`/
  `acq-mcp`, 57 also start Chromium.

## 6. Experiments

Scenarios: **S1** = insert a line in `acquisition-store/src/age.rs`, then
`cargo nextest run --workspace --all-targets --no-run` (and S1-revert, the `git checkout`); **S2** =
insert a line in `acquisition-daemon/src/daemon/tests/dispatch.rs`, then
`cargo nextest run -p acquisition-daemon --lib dispatch` (build + 40 tests). Settings applied by env
(`exp.sh <label> VAR=value`), never by editing tracked files; the "hybrid" one used a temporary
`/home/user/.cargo/config.toml` (an ancestor of the repo, outside it; removed afterwards).

| experiment | how | S1 store→all test bins | S2 daemon-test edit→result | full test run (wall) | switch-over rebuild |
|---|---|---|---|---|---|
| baseline (main target) | — | 74.2 / 74.2 s | 39.4 / 37.7 / 37.6 s | 194 s | — |
| baseline (copied target) | — | 72.3 / 72.2 | 37.5 / 39.8 / 41.8 | | |
| split-debuginfo off (Linux default; repo sets `packed`, which writes `.dwo`+`.dwp`) | `CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off` | 71.5 / 72.4 | 37.5 / 36.5 / 35.9 | not run | 449 s (all 284 units) |
| mold instead of rust-lld | `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=` a `cc … -fuse-ld=mold` wrapper (verified in `.comment`) | 77.7 / 77.6 | 38.9 / 37.9 / 37.6 | not run | 188 s |
| debug = 0 for workspace crates | `CARGO_PROFILE_DEV_DEBUG=0` | 97.3* / 60.7 | **28.0 / 27.8 / 27.6** | not run | 503 s |
| **opt-level 0 for workspace crates** | `CARGO_PROFILE_DEV_OPT_LEVEL=0` | **28.4 / 26.5** | **8.2 / 7.6 / 6.9** | **402 s** (2.07×) | 86 s (workspace only) |
| **hybrid: opt 0, but search/store/plan at opt 1** | `CARGO_PROFILE_DEV_OPT_LEVEL=0` + `[profile.dev.package.acquisition-{search,store,plan}] opt-level = 1` | **35.2 / 32.9** | **7.7 / 6.9 / 6.8** | **201 s** (+3.5 %) | — |

\* first measurement after a profile switch; the revert number is the representative one.

Readings:
- **Linker and split-debuginfo: no effect** (within noise). Linking is not the bottleneck; rustc is.
- **debug = 0**: −26 % on S2, uncertain on S1. Costs backtraces' line numbers.
- **opt-level 0**: S1 −62 %, S2 −80 %, but the full run doubles (every class slows 1.5–2.9×; the corpus
  replay and generated tests 2.3–2.4×).
- **Hybrid**: keeps almost all of opt0's build win (S1 −55 %, S2 −82 %) **and** the run time of
  opt1 (201 s vs 194 s), because the run's CPU is spent in search/store/plan code and in
  dependencies (already opt 2). Its test-time profile is nearly identical to baseline (783 vs 774
  test-s); daemon lib tests 12.9 → 19.8 s (still trivial). This is a two-line Cargo.toml change
  (`opt-level = 0` under `[profile.dev]`, `opt-level = 1` for three packages) — an owner's ruling,
  since the current setting is one.
- Thread tuning: the run is already ~full on 4 cores (sum of test time ÷ 4 ≈ wall), so
  `--test-threads` above 4 would only help the wait-bound e2e/browser phase; not measured.
- Splitting/merging binaries: not measured directly; the data says the opposite pressure now
  dominates — each merged test crate (daemon lib-test, search main, cli main) is recompiled whole
  for any edit in it (11–40 s), whereas linking separate binaries is cheap with lld.

## 7. Fast paths and a tiered loop

What exists today:
- `tools/gate.sh --docs`: ≈14 s, no Rust.
- `cargo check --workspace --all-targets` after an edit: **1–10 s** (fastest Rust signal; type errors
  in tests included).
- `cargo nextest run -p <crate> <filter>`: 7 s (store) to 40 s (daemon) per edit at the current
  profile; much more for search (35 s build + 82 s run) and cli (57 s run) unless filtered.
- No documented fast path between `check` and the full gate; and `-p` silently pays a one-time
  feature-graph rebuild (34–153 s) the first time.

Tiered loop implied by the numbers (current profile → with hybrid opt-levels):

| tier | command | now | hybrid |
|---|---|---|---|
| seconds | `cargo check --workspace --all-targets` | 1–10 s | ~same |
| inner test | `cargo nextest run -p <crate> --lib <filter>` / `--test main <filter>` | 17–46 s (daemon), 7 s (store) | ~7 s (daemon) |
| crate | `cargo nextest run -p <crate>` excluding e2e/browser/corpus | — (no such filter set exists) | |
| full | `tools/gate.sh` | 5–6 min after a bottom-crate edit | ≈ −40 s build share |

A nextest filterset profile that excludes the three slow classes (process e2e, browser, corpus
replay; 153 tests ≥1 s = 75 % of test time) would make a "fast full run" of ~1 300+ tests possible
in well under a minute of test time; not built or measured here.

## Not measured, and why

- Exact link time per binary (stable rustc has no `-Z time-passes`; inferred from the mold experiment).
- A clean cold build under the hybrid profile (only the switch-over rebuild).
- `debug = "line-tables-only"` (time budget; debug = 0 bounds it).
- Thread-count tuning of nextest, and test-binary split/merge variants.
- The 11 permission-dependent tests' timings as non-root (they fail fast here).
- CI-equivalent `ACQ_CASES=full` run time.
