# Acquisition workspace — measured levers (second measurement round)

Machine as in `report-timing.md`: 4 cores, 15 GB, rustc 1.99.0, cargo-nextest 0.9.154, HEAD `cc7541aba`,
running as root (Chromium via the `--no-sandbox` wrapper in `ACQ_TEST_BROWSER`; the same **11 tests fail for
root-environment reasons in every run below**, never others). All cargo runs sequential. The container
restarted once mid-way (the first baseline pass was lost and re-run; rows before the
`--- restart` marker in `t2/measure.tsv` are not used). The other agent's builds were **not** running for
most of this round (load ≈ my own rustc), so this round's numbers are less noisy than round 1's — but also
not directly comparable to round 1's absolute times: **every comparison below is within this round.**

Raw data: `/tmp/claude-0/s/785317677639/scratchpad/t2/` — `measure.tsv` (every timed command: label, wall s,
rc, units compiled, executables relinked, nextest summary), `pt-*.csv` (per-test timings per full run),
`run-*.jsonl`, `gate-*.out`, `gate-tables.txt`, `timing-cold-*.html`, `hakari-workspace-hack-Cargo.toml`.
Scripts: `exp2.sh` (S1/S2), `fullrun.sh`, `fast.sh`, `edfast.sh`, `exp3.sh`..`exp8.sh`, `exp7s.sh`,
`py/{edit,dedup,divisor,probe,split,ssplit,fastcfg}.py`; profile overrides in `cfg/*.toml` (passed with
`--config <file>`; the gate run used a temporary `/home/user/.cargo/config.toml`, removed afterwards).

Profiles: **base** = the repo's (`[profile.dev] opt-level = 1`, debug 1, deps opt 2). **hybrid** =
`cfg/hybrid.toml`: workspace at opt-level 0 except search, store, plan at opt-level 1.

Scenarios as in round 1: **S1** = insert a line in `acquisition-store/src/age.rs`, then
`cargo nextest run --workspace --all-targets --no-run`; **S2** = insert a line in
`acquisition-daemon/src/daemon/tests/dispatch.rs`, then `cargo nextest run -p acquisition-daemon --lib dispatch`
(build + 40 tests). Incremental caches were wiped at the start (disk) and re-warmed by one unmeasured
insert/revert cycle before measuring; each figure is an insert and its revert, twice.

---

## 1. Hybrid profile — confirmed

| measure | base | hybrid | hybrid + `debug="line-tables-only"` |
|---|---|---|---|
| S1 store edit → all 34 test executables | 82.4 / 92.3 / 79.1 / 74.4 (median **81**) | 39.0 / 38.1 / 34.8 / 38.4 (median **38**) | 39.8 / 41.2 / 40.1 / 36.9 (40) |
| S2 daemon test edit → 40 tests' result | 46.4 / 42.2 / 37.9 / 37.1 (median **40**) | 8.5 / 7.3 / 8.9 / 7.1 (median **7.9**) | 9.0 / 7.3 / 8.2 / 7.5 (7.8) |
| cold: `cargo build --workspace` + `nextest --no-run` (empty target, deps fetched) | 243 + 212 = **455 s** | 212 + 122 = **334 s** (−27 %) | not run |
| full test run, wall (nextest summary) | 206.2; 181.3 (inside gate) | 230.5, 227.6; 198.5, 197.4 (inside gates) | not run |
| sum of per-test seconds | 821 | 921 / 910 (+11–12 %) | |
| pass/fail | 2140 pass, 11 fail, 3 skip | **identical set**, all 4 runs | |
| switch-over (first build after changing profile) | — | 154 s (workspace units only; deps untouched) | 217 s |
| disk | — | each profile's workspace artifacts coexist: ≈ +5 GB per extra profile set | |

- **line-tables-only gives nothing over `debug = 1`** (same numbers within noise); debug = 0 under hybrid not
  measured (round 1: −26 % on S2 at opt 1; at opt 0 the remaining 7–8 s is mostly fixed cost).
- **Full run cost: +5 to +15 %** (means: base 194 s over 4 runs incl. round 1, hybrid 211 s over 5). The
  spread is dominated by one test: `search kept::every_load_over_a_moving_store…` is a proptest with an
  unseeded RNG (96 random cases): 26–31 s under base, 26–49 s under hybrid; it sits on the run's tail.
- **Per crate (test-seconds, hybrid ÷ base, mean of 2 runs):** daemon lib 13.2 → 21.4 (×1.62), cli `acq`
  bin unit 6.5 → 10.7 (×1.65), search::main ×1.16, window ×1.16, client contract ×1.17, desktop ×1.09,
  cli::main ×1.05, store ×0.94, plan ×1.10.
- **Tests > 2× slower (≥ 0.2 s base):** `ratelimit::spec::etas_for_is_eta_for_over_fuzzed_event_orders`
  0.39 → 1.75 (×4.5), `spec::generated_headers::…` 0.25 → 0.93, `queue::c127_admission_through_the_door`
  3.9 → 9.0 (×2.3), `contract c85_malformed_and_oversize_frames…` 0.50 → 1.13, cli bin
  `web::fill::tests::the_fill_parts…` 3.8 → 7.9, `search against::…` 0.27 → 0.54. All are CPU work
  (generated cases, large frames, serde) on manual/parking clocks. **No new timeout risk found:** the
  slowest hybrid test is 49 s (the proptest above) against nextest's terminate at 120 s (default profile)
  and 240 s (ci); the process harness widens every liveness deadline to 60 s; the daemon's in-process
  tests run on `ParkingClock`/manual clocks, so opt 0 cannot make them miss a real-time deadline.
- Note: `c127_admission_through_the_door` (9 s under hybrid) becomes the floor of any daemon-package run.

**Exact Cargo.toml change (the winner):**

```toml
[profile.dev]
split-debuginfo = "packed"
opt-level = 0          # was 1
incremental = true
debug = 1

# The crates whose code the tests' CPU time is spent in.
[profile.dev.package.acquisition-search]
opt-level = 1
[profile.dev.package.acquisition-store]
opt-level = 1
[profile.dev.package.acquisition-plan]
opt-level = 1

[profile.dev.package."*"]
opt-level = 2
debug = false
```

(Named workspace packages are not matched by `"*"`, which covers non-members only.) Variants rejected:
`[profile.test] opt-level = 0` (to keep libraries optimised and only test code unoptimised) **does not do
that**: cargo applies the test profile to *every* workspace unit of a test build, libs and bins included
(verified from `cargo test --message-format json`: all 59 workspace units opt 0), and it would make the test
run's `acq`/`acqd` differ from `cargo build`'s, which the gate's `artifacts` stage refuses. Search + store
at opt-level 3: replay tests only −6 % (`trade_forms` 32.5 → 30.4 s, `c113` 31.8 → 29.7 s) for a 316 s
switch: not worth it.

## 2. A fast tier

Profiles in a scratch copy of `.config/nextest.toml` (`cfg/nextest-fast.toml`, generated by `py/fastcfg.py`),
run with `--config-file <copy> --profile <name>`:

- **fastA (structural):** `default-filter = "not (binary_id(acquisition-cli::main) | binary_id(acquisition-mcp::main)
  | binary_id(acquisition-mcp::plan_loop) | binary_id(acquisition-desktop::main) | binary_id(acquisition-verbs::daemon)
  | binary_id(acquisition-client::contract) | binary_id(acquisition-cli::daemon_stalled) | binary_id(acquisition-cli::watch_recovery))
  and not (binary_id(acquisition-search::main) & (test(/^generated_/) | test(/^trade_oracle::/) | test(/^trade_forms::/)
  | test(/^kept::/) | test(/^ranged::/) | test(/^percentile::/) | test(/^pseudo::/) | test(/^properties::/)
  | test(/^trade_dps::/) | test(/^trade_stats::/) | test(/^trade_translate::/)))"` (in `cfg/filter-A.txt`).
- **fastAp:** fastA minus the 9 remaining tests ≥ 1 s, named (`binary_id(..) & test(=..)`).
- **fastB:** every test minus the 153 tests ≥ 1 s, named (no structural rule).

| tier | tests | test-s (base CSV) | run wall, base | run wall, hybrid |
|---|---|---|---|---|
| full suite | 2151 | 821 | 181–206 s | 197–231 s |
| **fastAp** | **1504 (70 %)** | 95 | **26.7 / 27.4 s** (+ 4 more runs 26.7–27.4) | **30.2–31.3 s** |
| fastA | 1513 | 122 | 34.3 s | 41.2 s |
| fastB | 1998 (93 %) | 194 | 54.8 s | 62.8 s |

fastAp coverage by crate (kept / total): daemon 413/414, store 220/222, plan 154/154, protocol 22/22,
window 71/72, transport 1/1, loopback 3/3, search 422/555, verbs 101/149, client 23/42, cli 62/370, mcp 9/104,
desktop 3/43. **12 of the 13 invariant pins AGENTS.md names are in it** (all daemon-lib, transport and
protocol pins); the one out is `client::contract the_built_daemon_carries_the_registrations_user_agent`
(the contract binary is excluded whole; it is 19 tests / 7.7 s and could be kept minus its 2 slow tests).
What fastAp gives up: the process e2e journeys, the browser, the corpus replays and the generated sweeps,
i.e. the CLI/MCP/desktop adapter layer and the search's corpus-wide oracles.

**Edit → fast-tier result** (insert a line in `acquisition-daemon/src/ladder.rs`, then
`cargo nextest run --workspace --all-targets --config-file … --profile fastAp`):

| | insert / revert / insert / revert | of which build |
|---|---|---|
| base | 69.2 / 69.8 / 71.1 / 69.4 s | ~42 s |
| **hybrid** | **36.6 / 36.9 / 36.9 / 38.4 s** | ~6.5 s |
| hybrid, store edit, fastAp ∩ `rdeps(acquisition-store)` (1478 tests) | 77.2 / 80.3 s | ~46 s |

A tighter "seconds" loop, measured under hybrid, no `-p` (see §4):
`cargo nextest run --workspace --all-targets -E 'package(acquisition-daemon)'` after the ladder edit:
**16.6 / 15.2 / 16.8 / 15.9 s** (414 tests, run 8.7–9.9 s, floor = `c127_admission` 9 s);
`-E 'package(acquisition-daemon) & kind(lib)'`: 14.8–16.1 s. S2 (one module, `dispatch`): 7.1–8.9 s.

## 3. The mock's real-time windows

How it works: `ACQ_MOCK_WINDOW_DIVISOR` is read once in `mockggg::start()` (`mockggg.rs:659-663`) and divides
every policy's period and restriction, floored at 1 s. The harness's `isolation()`
(`acquisition-client/tests/harness/mod.rs:204`) **removes every `ACQ_*` variable the test process holds**
before setting its list, so an env var at the nextest invocation never reaches the spawned daemon; a
one-line harness edit is needed. `decisions/frontends.md:46` already has the "Not doing" line: *a shorter
mock window on the harness's isolation list, not until a measurement shows that test setting the suite's
wall time.*

Experiment: `("ACQ_MOCK_WINDOW_DIVISOR", "300")` added to the list (`py/divisor.py`), full run, base profile,
compared with the same session's base run:

| test | base r1 | base | divisor 300 |
|---|---|---|---|
| `cli store_answers::a_store_whose_files_are_gone_is_logged_into_and_restored` | 16.9 | 17.0 | **6.9** |
| `cli new_league::a_new_league_starts_empty_beside_standard_and_a_typo_is_named` | 19.0 | 18.1 | **8.1** |
| `cli apply_loop::the_plan_apply_replan_loop_closes_against_the_mock` | 16.7 | 17.1 | **7.0** |
| every other test | | | within run noise |
| sum of test-seconds | 774 | 821 | 782 (−39; speedups > 0.5 s sum to 34.5) |
| cli::main test-seconds | 227 | 228 | 196 |
| full run wall | 194 | 206 | 197 (−4.5 %, inside run-to-run noise) |
| failures | 11 | 11 | **same 11; nothing broke**, no test asserts a real-time number |

Reading: **only three tests wait out windows**; ~30 test-seconds recoverable, ~10 s of the cli::main tail,
≈ 0 of the suite's wall (which is set by the 30–36 s search replays). The answer to the "Not doing" line's
question is therefore *no, it does not set the suite's wall time*, but it sets the slowest e2e loop
(`new_league` single-test loop 18 s → 8 s). The remaining 7–8 s of those three tests is the 1 s window
floor, 200 ms spacing and ~28 process launches.

Virtual clock for a spawned `acqd`: **not available today** — there is no clock knob (the `ACQ_*` the daemon
reads: JOURNAL, NO_KEYRING, MOCK_WINDOW_DIVISOR, LOGIN_WITHIN, MAX_SENDS, PROVIDER, LOG_DIR, IDLE_SHUTDOWN,
…). Feasible: the limiter and mock already run on an injectable `Clock` trait (`ratelimit.rs:78`; the mock's
`start_with_clock`), and the in-process tests use `ParkingClock`. A mock-provider-only "auto-advancing"
clock knob would need the daemon's start path to inject it everywhere the system clock is used, and the
frontends' own liveness deadlines would stay on wall time. Value bounded by the ~30 test-s above.

## 4. The `-p` trap

| command (hybrid, after workspace artifacts are fresh) | wall | compiled |
|---|---|---|
| `cargo nextest run -p acquisition-store --all-targets --no-run` (first) | **44.8 s** | 17 units |
| same, second time | 0.5 s | 0 |
| `cargo nextest run -p acquisition-cli --all-targets --no-run` (first) | **90.7 s** | 28 units |
| `--workspace --no-run` after those | 0.7 s | 0 (both sets coexist) |
| daemon edit → `--workspace -E 'package(acquisition-daemon)'` | 15.2–16.8 s | 1 unit (no trap) |
| store edit → `--workspace -E 'package(acquisition-store)'` | 45.1 / 48.2 s (run 3.7 s) | 11 units, 34 executables |

So `--workspace -E 'package(X)'` **avoids the feature rebuild and reuses the workspace build**, but builds
every test binary in the workspace: free for a leaf crate (daemon, frontends), costly for a bottom crate
(a store edit pays the full fan-out, ~45 s, against round 1's ~7 s for a warm `-p acquisition-store`).
`rdeps(X)` has the same build cost; it only narrows the run.

Why: `cargo tree -e features` per package against the workspace graph differs in 22 packages for `-p store`
(serde `alloc,rc`, syn `full,extra-traits`, indexmap `std`, rand, rustix, proc-macro2/quote `default`…),
13 for `-p daemon` (hyper `server`, tower `make`, serde `rc`…), 23 for search, 29 for cli. serde and syn
differing means every serde-using crate and every derive macro rebuilds.

Fixes: (a) `resolver.feature-unification = "workspace"` is **nightly-only** (`-Z feature-unification`) on
1.99; on stable the key is silently ignored (verified: graph unchanged). (b) **cargo-hakari works**:
installed in 58 s (`cargo install cargo-hakari --locked`, into the scratchpad), `cargo hakari init` +
`generate` + `manage-deps` in a scratch `git worktree` (removed afterwards; no build): with
`platforms = ["x86_64-unknown-linux-gnu"]` the generated `workspace-hack` (35 dependency lines,
`t2/hakari-workspace-hack-Cargo.toml`) makes the `-p` graphs of store, daemon, search and cli **identical to
the workspace graph (0 differing packages, from 12–19)**. Not built, so the rebuild saved is inferred from
the graphs. The repo records the earlier choice "the pins over cargo-hakari, the owner's choice"
(`crates/acquisition-cli/Cargo.toml` comment); the pins only align the build and test graphs of the whole
workspace and cannot fix `-p`. Adopting hakari needs every release target in `platforms` and a CI check
(`cargo hakari generate --diff`), and adds one crate every member depends on. (c) Zero-cost: a written
rule "never `-p`; use `--workspace -E 'package(X)'`", accepting the fan-out on bottom-crate edits.

## 5. Duplicated embedded fixtures

Include sites: `captures.json` in `tests/{ranged,properties,trade_dps,trade_oracle}.rs` (`const`) and inline in
`pseudo.rs:2169`; `bodies.json` in `trade_{dps,forms,oracle}.rs`; `stats-2026-11-17.json` as `pub const
STATS_NOW` in `common/mod.rs` and again in `trade_catalogue.rs`, `trade_stats.rs`. Each `const` lands once per
codegen unit that uses it. Temporary edit (`py/dedup.py`): one `pub static` each in `common/mod.rs`, the
modules `use` it.

| | base (as is) | deduplicated |
|---|---|---|
| search::main binary | 213,976,504 B, `.rodata` 153 MB | **110,830,552 B, `.rodata` 50 MB** (−103 MB) |
| test-file edit (`ranged.rs`) → rebuild + link | 31.7 / 31.4 / 31.8 / 31.1 s | 27.8 / 34.0 / 33.9 / 34.8 s — **no change** |
| 67 replay tests (`trade_*`, `ranged`, `properties`, `pseudo`), run | 41.4 / 44.8 s | 44.9 / 44.6 s — **no change** |

Where the replay time goes (temporary `eprintln!` probes, `py/probe.py`): `trade_forms::the_choice_before_7e…`
parses `bodies.json` in **0.22 s of 33.6 s**; `trade_oracle::c113…` parses captures+bodies+census in
0.22–0.35 s, **three times** (its `searches()` is called thrice), ≈ 0.8 s of 31.5 s. **Parsing is < 3 %**;
the rest is translation and matching over the corpus in search code. A parsed-once cache or a pre-built
SQLite fixture would save < 1 s per test. Dedup is a disk-only win (−103 MB per copy of that binary).

## 6. Process-spawn cost

| | per launch |
|---|---|
| `target/debug/acq --version` ×100 (isolated env, `ACQ_NO_SPAWN=1`) | 4.3 ms |
| `acq --help` ×100 | 4 ms |
| `acq-mcp --version` / `acqd --version` | 4.4 / 2.3 ms |
| `/bin/true` (fork+exec floor in this VM) | 1.2 ms |
| a test that starts a daemon and does little (fastest such cli tests) | 0.05–0.07 s total |

cli::main traced with `strace -f -e execve,clone…` (297 tests attributed): **2087 `acq` launches, 82 `acqd`
starts, 56 Chromium starts.** 65 tests start a daemon: 134 test-s of cli::main's 228 (59 %), 10.3 `acq`
launches each. 218 tests start neither: 53.8 test-s, mean 0.25 s; regression gives **14 ms per `acq` launch**
(incl. its work) over a 0.16 s per-test intercept (test process + world setup).
**In-process entry points would save ≈ 2087 × 10–14 ms + 82 × 50 ms ≈ 25–35 test-s of 821 (3–4 %), ≈ 7–9 s
of wall.** Real-time waiting (§3) is ~30 test-s; the CPU in search replays and generated tests (~310 test-s)
and the browser tests (~180 test-s) are where the run's time is.

## 7. The big test units

Daemon lib-test unit, edit → rebuild (no run), `cargo nextest run -p acquisition-daemon --lib --no-run`,
modules `#[cfg(any())]`-ed out temporarily (`py/split.py`), insert/revert ×2:

| variant | lines in unit | base (opt 1) | hybrid (opt 0) |
|---|---|---|---|
| full, edit `daemon/tests/dispatch.rs` | 55.9k | 38.0 / 38.2 / 38.3 / 39.1 s | 7.2 / 7.3 / 7.0 / 7.1 s |
| full, edit `ratelimit/tests/spec.rs` | 55.9k | 38.7 / 37.4 / 37.8 / 37.8 | 7.7 / 7.7 / 7.2 / 7.5 |
| D1: `daemon/tests` keeps only harness, door, dispatch; edit dispatch | 37.3k | 19.1–19.4 | 5.1–5.8 |
| D2: no `daemon/tests`, no ladder tests; edit spec | 27.4k | 12.9–13.6 | 4.4–4.6 |

Marginal cost of test code in the unit: **≈ 1.0 s/kLOC at opt 1** (full → D1), 0.6 s/kLOC (D1 → D2);
**≈ 0.14 s/kLOC at opt 0**; floor (≈ 20k lines of daemon source in the unit) ≈ 7–10 s at opt 1, ≈ 3–4 s at
opt 0. Predictions: spec.rs (5.5k) in a crate of its own with the daemon lib as a dependency ≈ **5–7 s at
opt 1, ≈ 3–4 s at opt 0**; daemon tests split into ~5 units of ~6k test lines over the shared lib ≈ 8–13 s
(opt 1), 4–5 s (opt 0). **Under hybrid the split buys only ~2–3 s per daemon edit**; it matters at opt 1.

Search `tests/main` (search is opt 1 in both profiles), edit `ranged.rs`, `--workspace --no-run`:

| unit | lines | rebuild |
|---|---|---|
| all 42 modules | 44.7k | 31.1–31.8 s |
| half (22 modules) | 21.2k | 12.4–12.7 s |
| `common` + `ranged` | 5.5k | 4.4–4.7 s |

≈ 0.6–0.8 s/kLOC; split into ~8 binaries of ≤ 6k lines → ≈ 5 s per test edit instead of 31 s, at the cost of
~7 more executables to link on every store/search edit (link time per binary not measured; round 1 found
linking minor) and against C122's merged-binary rule (an owner's ruling).

## 8. The gate after one store edit

`tools/gate.sh` (full), insert in `store/src/age.rs` first; seconds per stage:

| stage | base | hybrid (first, cold clippy for hybrid) | **hybrid (warm)** |
|---|---|---|---|
| build | 22 | 15 | 15 |
| test (build of test bins + run) | 239 (57 + 181) | 222 (23 + 198) | 220 (23 + 197) |
| clippy | 46* | 33 | 12 |
| winclippy | 38* | 25 | 11 |
| doc | 16 | 14 | 9 |
| fmt, diff, docs, arch, trade, bothy, features, artifacts, tree | 4, 0, 3, 4, 6, 1, 3, 1, 0 | ≈ same | 4, 0, 2, 4, 6, 1, 2, 2, 0 |
| **total** | **383 s** | 329 s | **288 s** |

\* first clippy after the incremental wipe; round 1's warm base figure was 4m59s with clippy 11 / winclippy 9.
Realistic warm comparison: **base ≈ 300 s, hybrid ≈ 288 s** — the gate is bound by the test run, which
hybrid slows by about what it saves in builds. In the inner loop, `doc`, `winclippy`, `features`,
`artifacts`, `trade` and `tree` (≈ 30 s together warm, 60+ s cold) guard release/cross-platform properties
an edit loop does not need; `clippy` (12 s) and `fmt` (4 s) are cheap enough to keep in a pre-commit tier.

---

## Ranked levers

| # | lever | per edit loop | per full run | per gate | cost / risk to adopt | who decides |
|---|---|---|---|---|---|---|
| 1 | **Hybrid profile** (§1 lines) | daemon test edit 40 → 8 s (−32); bottom-crate edit → all test bins 81 → 38 s (−43); daemon src → fast tier 70 → 37 s | **+10 to +25 s** (+5–15 %) | ≈ −10 to −25 s; cold build −121 s | 4 lines in Cargo.toml; +5 GB per checkout during the switch; one-time 150 s rebuild; slower opt-0 tests are CPU-only, no deadline risk seen | **owner** (the profile carries his rulings on incremental/debug; opt-level 1 is the stated design) |
| 2 | **A fast tier** (`[profile.fast]` with `default-filter`, fastAp) | full test result 200+ s → **27–31 s** for 70 % of tests, all daemon/store/plan/protocol tests and 12/13 invariant pins | — | — (the gate still runs everything) | one nextest profile; the named-slow list needs upkeep (or a naming convention / module rule instead); risk: sessions treating the tier as the gate | session for a local tool; **owner** if it enters AGENTS.md's procedure or the gate |
| 3 | **"never `-p`; use `--workspace -E 'package(X)'`"** | removes 45–153 s one-time per package per profile; daemon/frontend loop 15–17 s | — | — | a sentence in AGENTS.md; bottom-crate edits still pay the ~45 s fan-out | owner (AGENTS.md) |
| 3b | cargo-hakari workspace-hack (instead of 3) | as 3, and keeps warm `-p store` at ~7 s (round 1) | — | — | a generated crate + CI check; reverses "pins over hakari, the owner's choice" | **owner** |
| 4 | Mock window divisor on the isolation list (one line) | `new_league`/`apply_loop`/`store_answers` single-test loop 17–18 → 7–8 s | ≈ −30 test-s, ≈ 0–10 s wall | ≈ 0–10 s | no test broke; the knob already ships; a "Not doing" line to lift | **owner** (frontends.md "Not doing" line; harness list is C122) |
| 5 | Split search `tests/main` into ~8 binaries | search test edit 31 → ~5 s | ≈ 0 | +linking per store edit (small) | reverses part of C122's merge | **owner** (C122) |
| 6 | Split daemon lib-tests out of `src/` (spec.rs, daemon/tests into 3–5 crates/units) | opt 1: 38 → 5–13 s; **hybrid: 7 → 4–5 s** | ≈ 0 | small | `pub(crate)` test seams (ParkingClock, harness, door) must become a test-support crate or feature; large refactor | owner if it changes module privacy/C122; worth it only without lever 1 |
| 7 | Deduplicate fixture statics | 0 s | 0 s | 0 s | −103 MB per search test binary; trivial edit | session |
| 8 | In-process frontend entry points | ≈ 0 | ≈ −7 to −9 s wall (25–35 test-s) | same | large; changes what the frontend tests pin (C85/C122 boundaries) | owner |
| — | line-tables-only, mold, split-debuginfo off, search opt 3, `[profile.test] opt-level=0`, parse cache | 0 / not viable | | | | measured, rejected |

## Proposed three-tier loop (measured, hybrid profile)

| tier | command | time after a one-line edit |
|---|---|---|
| **seconds** | `cargo check --workspace --all-targets` (round 1: 1–10 s), then `cargo nextest run --workspace --all-targets -E 'package(<crate>)' [-E test filter]` | daemon module (S2): **7–9 s**; daemon package: **15–17 s**; store package: 45–48 s (fan-out; ~7 s with `-p` once warm, or with hakari) |
| **~1 minute** | `cargo nextest run --workspace --all-targets --profile fast` (fastAp) | daemon edit: **37 s**; store edit: **77–80 s** |
| **full gate** | `tools/gate.sh` | **≈ 4m50s** (288 s) after a store edit (base this round 383 s with cold clippy; ≈ 300 s warm) |

Under the current profile the same tiers are 40–46 s / 69–71 s / ≈ 5–6½ min.

## Not measured, and why

- hybrid + `debug = 0` (time; line-tables-only showed debug info is not the opt-0 cost).
- Link time per extra test binary for the split proposals (no per-unit link timing on stable rustc).
- A real `-p` build with the hakari workspace-hack (needs a full build in a second worktree; inferred from
  `cargo tree` equality instead).
- The kept proptest's variance under a fixed `PROPTEST_RNG_SEED` (its 26–49 s spread blurs run-level comparisons).
- `ACQ_CASES=full` (CI) timings, and the 11 permission tests as non-root.
- A virtual clock for `acqd` (reading only, as asked).

Tree state at the end: `git status --short` empty; `git worktree list` shows no scratch worktree of mine;
`/home/user/.cargo/config.toml` removed. `target/` is 29 GB (holds base, hybrid, line-tables-only, opt-3 and
`profile.test` sets; all regenerable; incremental caches were wiped once at the start).
