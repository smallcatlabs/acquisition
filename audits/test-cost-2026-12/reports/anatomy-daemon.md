# Anatomy of the daemon-side test suite: coupling, lock-in and cheaper forms

Scope: `acquisition-daemon`, `-client`, `-protocol`, `-store`, `-plan`, `-transport`.
Method: read-only. File reads, `git grep`, and two throwaway Python counters
(`/tmp/claude-0/s/785317677639/scratchpad/count.py`, `classify.py`). The second
reuses the function-reach reader in `tools/daemon-tests-census.py`. I ran no cargo.
Counts of test functions are exact. The class splits come from regex heuristics,
and I mark them as estimates.

---

## 0. Headline numbers

| Area | test fns | test lines | notes |
|---|---:|---:|---|
| daemon `src/daemon/tests/*.rs` (20 files) | 264 | 27,433 | includes `harness.rs` 1,979 and `door.rs` 2,174 (infrastructure) |
| daemon `src/ratelimit/tests/spec.rs` | 78 | 5,474 | the limiter's spec (C33) |
| daemon `src/tests/{ladder,transport,testing,generated}.rs` | 29 | 2,650 | `transport.rs` 1,303 and `testing.rs` 307 are infrastructure |
| daemon inline `#[cfg(test)]` in src (`auth`, `rails`, `mockggg`, `frame`, `session`, `artifact`) | 42 | — | |
| daemon `tests/` (integration) | 2 | 195 | knobs and environment |
| client `tests/` (contract + harness) | 19 | 4,928 | harness 3,194 lines; it spawns a real `acqd` |
| client inline | 23 | — | |
| protocol `tests/wire.rs` + 40 JSON goldens | 16 (+6 inline) | 1,138 | already golden-shaped (`ACQ_UPDATE_FIXTURES`) |
| store `unit/tests/*.rs` | 198 | 11,788 | `#[path]`-included into the lib's test target |
| plan `unit/tests/*.rs` | 154 | 12,628 | same layout |
| transport | 1 | — | |
| **Total in scope** | **≈830** | **≈66k** | |

Function counts understate the scenarios. `c158_the_wire_table_through_the_door`
(dispatch.rs:4166) is one `#[test]` over `wire_rows()` (dispatch.rs:2306–4028,
≈1,720 lines, 37 `Row` literals, expanded by loops to more cases). Two of the
tests AGENTS.md names for invariant 3 are rows of that table, not functions
(dispatch.rs:2689, :3160).

**Test infrastructure is ≈9.6k lines:** `harness.rs` 1,979, `door.rs` 2,174,
`tests/transport.rs` 1,303, `testing.rs` 307, `mockggg.rs` 1,641 (it doubles as
the mock provider) and the client harness 3,194.

**Test-only code in production modules:** 66 `#[cfg(test)]` items in the daemon's
non-test source. Examples are `ChokePoint::{get,get_bearer,get_begun,exchange,opened,opening,check,eta_for,with_transport,carried_by}`
(choke.rs:439–1168), `Limiter::{issue (pub(super)), observe}` (limiter.rs:479, 759),
`Daemon::{start_and_finish,started,failed}` (dispatch.rs), `Entry::{fixture,unwritable,holds_outcome}`,
`LifeProbe` (server.rs), `Ladder::holding`, `Heard::nothing`, `Lane::alone`,
`News::{scratch,said}` and `Secret::exposed_for_test`. The store has 6 such
items, the client 1, plan and protocol 0.

---

## 1. Taxonomy

### 1a. The project's own census
`python3 -I tools/daemon-tests-census.py` classifies the 264 tests in
`daemon/tests` (C158):
- **door 136**: they enter through `Door::open`/`DoorBuilder::run`.
- **boundary 86**: Function 60, Workers 13, Clock 9, Socket 2, Child 2.
- **sentence 37**: the doc says "a component test".
- **neither 5**.

So by the project's own reckoning, **128/264 (48%) of the daemon scenario tests
are declared component tests that stay off the door**. Per C158 they "pin this
build's mechanics and die with a rewrite". The census exists to keep that
split visible. It reports and does not gate.

### 1b. My heuristic classifier
For each test I take its body plus every same-file function it reaches. I
regex-match "internal" (`.shared.lock`, `.choke.`, `dispatch()`, `.persist(`,
`start_and_finish`, `.daemon()`, `rusqlite`, `Limiter::new`, `Ladder::`, …),
"wording" (`contains("…")`, `log_text`, `.words()`), "journal" (journal/finish
oracles), "table" (loops over rows) and "os" (TcpListener, Command, thread
spawn, thread sleep).

| set | tests | internal | wording | journal-oracle | door | table | real OS |
|---|---:|---:|---:|---:|---:|---:|---:|
| daemon/tests | 264 | 114 | 123 | 224 | 136 | 51 | 14 |
| ratelimit spec + ladder + transport | 107 | 73 | 23 | 3 | 0 | 31 | 7 |
| store unit | 198 | 31 (73 touch SQL text) | 39 | — | — | 26 | 5 |
| plan unit | 154 | 10 (7 touch SQL) | 39 | — | — | 44 | 1 |
| client + protocol integration | 35 | 10 | 16 | 2 | — | 11 | 8 |

Raw counts in the daemon test directories:
- **daemon/tests:** 91 `.shared.lock`, 49 `.choke.`, 46 `crate::daemon::` and 47 `crate::ratelimit::` paths, 27 `door.daemon()` escape hatches, 182 `contains("…")` and 157 literal wording asserts.
- **ratelimit/tests:** 65 `.observe(` calls on the test-only Limiter shorthand and 89 calls to the test-only `ChokePoint::{get,opening,check,…}` entries.

### 1c. Classes with examples

- **Pure-function and kernel unit tests.**
  - The limiter tables: `pacing_table` spec.rs:809 over `pacing_rows()` spec.rs:645, `n6_*`, `c219_*` and `c222_*` (Limiter only, `now: Instant` passed in).
  - The ladder's own table `c216_the_table_of_what_a_trials_answer_does_to_each_kind_of_closure` (tests/ladder.rs:293).
  - The lifecycle table `c157_the_lifecycle_is_a_table_of_event_scripts` (exit.rs:1172): a pure `Life` machine, `drive(&mut Life, &[Event]) -> Vec<Effect>`.
  - Most of plan's 154 tests.
- **Module-through-public-API.** Store tests over `Store`/`Annotations` (≈125 of 198), `protocol/tests/wire.rs` and `client/tests/contract.rs`.
- **Reaching into privates.** Every in-crate test can, since the daemon's tests live in `src/` and import `crate::daemon::*` and `use super::*`. Examples:
  - `queue.rs:3410 a_second_end_and_a_second_write_change_nothing`: `shared.jobs.get_mut`, `entry.start`, `daemon.persist`, `submit_child` and the test-only `start_and_finish`, plus a SQL trigger on the internal `jobs` table and exact log sentences.
  - `dispatch.rs:1348 c226_a_send_reaches_the_transport_in_the_pass_that_hands_it_off`: `daemon.dispatch()`'s return value, the tokio coop budget and `shared.active_jobs`.
  - Store `lib.rs:982 rebuild_reextracts_columns`: `UPDATE items SET name='wrong'`.
- **In-process harness (the door).** The door, `daemon/tests/door.rs`, is a current-thread tokio runtime with an `on_thread_park` hook (door.rs:467–480, `IdleHook`). When the runtime parks it advances the `ParkingClock` (testing.rs) to the next sleeper, unless a transport hold or a blocking task is in flight.
  - The GGG side is an in-process `Transport` fixture (C161; `crate::transport::{InProcess,Scripted}`, or `mockggg` read in-process). No sockets are involved.
  - Requests go through `Daemon::handle_request` (door.rs:998), the same function a frontend's frame reaches, also with no socket.
  - Every door ends at `Door::finish` (door.rs:1566), which runs four oracles over the journal: wire==journal, `assert_wire_contract`, `assert_paced`, and `assert_never_over_the_limit` against the counting mock.
  - Real I/O remains for the journal and log (temp files), the jobs SQLite DB, the closures file and, for `DoorBuilder::world`, a Unix socket.
- **Real processes, sockets, threads and time.**
  - Workers 13 (multi-thread runtimes, e.g. `exit.rs:1417 c133_a_signal_stops_admission_while_shared_is_held` with a real `std::thread` holding `daemon.shared` and a 5 ms real-time poll at exit.rs:~1447). Child 2, Socket 2.
  - spec.rs has 8 TcpListener binds: the production transport's real-wiring tests, which is legitimate.
  - Client `contract.rs` has 19 tests, every one spawning the built `acqd`, so `cargo build --workspace` must come first.
  - 7 `tokio::time::sleep` and 1 `std::thread::sleep` in daemon/tests.
  - `HANG` (120 s, real time) is a backstop everywhere.
- **Property tests.**
  - Daemon: one limiter proptest, `a_generated_header_set_parses_within_its_caps_and_the_limiter_survives_it` (spec.rs:5420). It is a robustness fuzz (no panic, parse within caps), not a behavioural model. There is also one frame proptest (frame.rs:286) and a hand-rolled SplitMix fuzz `etas_for_is_eta_for_over_fuzzed_event_orders` (spec.rs:1415).
  - Plan: 7 `proptest!` blocks (e.g. `price.rs:759 c67_any_amount_round_trips…`). Store: 1 (digest).
  - **There is no model-based or stateful property test of the choke point, the ladder or the dispatcher.**
- **Table-driven tests.** Strong already: the pacing rows, D8 rejections, ladder rule 4, the `Life` table, the wire table (37 row literals), `c127_*` kind and path tables, and the seam table `c161_each_send_is_prepared_by_the_choke_point…` (spec.rs:2864).
- **Golden and fixture tests.** Protocol: 40 JSON goldens under `tests/fixtures/wire/`, regenerated with `ACQ_UPDATE_FIXTURES`, with exhaustive matches so a new variant fails to compile until it is pinned. This is the best-shaped surface in scope. **The daemon has no goldens.** Its wording is 157 literal `contains("…")` asserts plus the wire rows' `Logged`/`InLog` fragments.

---

## 2. Time, network and how close this is to deterministic simulation

- **Clock.** There is one `Clock` trait (ratelimit.rs:78) with two faces: `now()` (monotonic) and `wall()`. It also has `sleep`, `sleep_until` and `sleep_either`, the last ending on whichever face passes first (C226).
  - The production clock is `SystemClock`, whose tokio timers are allowed only there (arch-check 12).
  - The test clock is `ParkingClock` (tests/testing.rs:20–307). Its sleeps park in a deadline-ordered map, and it offers `advance`, `advance_to_next` and `laptop_sleep`. `laptop_sleep` moves the wall without moving `now`, a scenario a paused tokio clock cannot express.
  - **No `start_paused` or `tokio::time::pause` appears anywhere.** The project built its own virtual time.
- **Network.** In door scenarios this is an in-memory `Transport` behind the C161 seam (`acquisition-transport::Transport::send(Prepared) -> Answer`). The production reqwest transport is exercised only by the spec's real-wiring tests on loopback TCP and by the client's process tests.
- **Sans-IO status of the kernel.**
  - `Limiter` (ratelimit/limiter.rs) **is sans-IO**: every method takes `now: Instant`, with no async, no locks of its own and no I/O. This includes `admit`, `wait_for`, `etas_for`, `hand_off`, `heard`, `end`, `project` and `statuses`. Its weak points are `raw: serde_json::Value` riding along on `observe`/`heard` and `HashMap`s, whose iteration order is randomised per process.
  - The ladder is **half** sans-IO. `ladder::step(kind,&Heard)->Step` and `next_secs` (ladder.rs:305–328) are pure. `Ladder::admit`/`answer` (ladder.rs:569, 619) read `self.clock.wall()` inside, write the closures file inside (`write_logged`), take a Mutex and say news. `Ticket`'s `Drop` is an "answer of nothing", a good linear-ish type.
  - `ChokePoint` (choke.rs:216) is the async shell: `Mutex<Limiter>`, a `Notify`, the spacing deque, and `wait_to_start` with a `select!` over the clock and the notify. The decision step `Lanes::step` (choke.rs:~1230–1330) is synchronous under the lock, but it mixes in the rails check, the ladder (with its file write) and the transport's first poll (`Leaving::carry`).
  - `Life` (daemon/life.rs, 229 lines) is a pure event→effects machine. That pattern exists and works.
- **What stands between the door and real deterministic simulation (DST)?**
  1. **No seed.** Every scenario is hand-scripted, and nothing generates workloads or faults.
  2. **The pacing oracle is circular.** `assert_paced` (harness.rs:1010) replays the journal through the **production** `Limiter` and `Ladder`. It catches glue that disagrees with its own kernel, never a kernel bug. The only independent oracle is the counting mock, `assert_never_over_the_limit` (harness.rs:1794; mockggg counts on the test clock).
  3. **Nondeterminism.** There are 10 `select!` in production, 4 of them `biased`, and tokio randomises the rest unless the runtime takes an `rng_seed` (a tokio_unstable feature). Limiter state sits in `HashMap`s. Blocking keyring calls go through `spawn_blocking`.
  4. **Real filesystem** for the journal, log, SQLite jobs DB, closures file and rails state. Faults are injected with chmod (`with_mode`, harness.rs:1947) and SQLite triggers (`freeze_queue_row`, queue.rs:~3470). They work but cannot be generated.
  5. **Real-time residue:** the mock's `sleep` job, the watchdog, the `HANG` backstops, the `wait_terminal` 256-yield quiet heuristic (harness.rs:647) and the Workers tests.

  **Verdict:** the door is roughly 80% of a DST harness. It has a virtual clock that advances on runtime park, a single-thread runtime, in-process transport and request path, and invariant checkers that already run at every teardown. The missing pieces are a seeded generator, an independent reference model and an effect-returning ladder and store.

---

## 3. Design lock-in: twelve concrete cases

Each case is a refactor that changes no behaviour and still breaks the test.

1. **`dispatch.rs:1348 c226_a_send_reaches_the_transport_in_the_pass_that_hands_it_off`.** Breaks if the dispatcher is restructured (a task per lane, an actor), if `Daemon::dispatch()` stops returning `Option<Duration>`, or if `shared.active_jobs` is renamed. It also spends tokio's coop budget by hand, pinning a runtime detail.
2. **`queue.rs:3410 a_second_end_and_a_second_write_change_nothing`.** Breaks if `Shared.jobs`, `Entry::start` or `Daemon::persist` are renamed, if the queue table stops being called `jobs` (the test installs `CREATE TRIGGER … ON jobs`), or if either of two full log sentences is reworded. Its own doc says no daemon path reaches the state it stages.
3. **`exit.rs:1417 c133_a_signal_stops_admission_while_shared_is_held`.** Breaks if the `shared` Mutex is split or replaced by message passing, if `exit.arm`/`exit.hand` or the test-only `LifeProbe` change, or if the log line changes. It also uses a real thread and a 5 ms real-time poll.
4. **The `held()`/`state_of()`/`wait_terminal()` helpers (harness.rs:616–690).** They read `daemon.shared.lock().jobs` and `daemon.choke.in_flight()`. All 86 boundary-class tests depend on the `Shared` layout through this one helper. The failure lands in one place, but it blocks any rewrite until the harness is rewritten.
5. **`pacing_table` (spec.rs:809) and 64 more `Limiter::observe` call sites.** Behaviour is pinned well, but through the test-only shorthand `observe(endpoint, Result<Policy,_>, raw Value, counted, now)` and `issue`. Merging `heard`/`end`, dropping the `raw` JSON, or keying lanes differently rewrites every row driver even though no wait changes.
6. **Spec tests on the test-only `ChokePoint::get/get_bearer/get_begun/opening/opened/check` (89 calls).** That is a parallel, test-only API on the choke point. Deleting it, or changing it to match a new production entry, breaks the spec.
7. **`tests/ladder.rs:484 a_trial_answered_the_same_closes_for_twice_as_long_up_to_an_hour`.** The sequence `[60,120,…,3600,3600]` is good behaviour. But it also asserts `closure.since`/`until`/`trial_out` field by field and `said == vec![again.words()]`, so changing `Closure`'s layout (say, storing `until` only) or the news wording breaks it.
8. **`idle.rs:244 the_protocols_idle_doc_says_the_daemons_default`.** It `include_str!`s `acquisition-protocol/src/protocol.rs` and greps for `"default 3600, one hour"`. Rewording a doc comment breaks it.
9. **`queue.rs:2401 c127_every_kind_the_protocol_names_is_a_row_of_the_table`.** It cross-checks the string lists `CLIENT_KINDS`, `MOCK_ONLY_KINDS` and `KINDS`. Replacing the table with an enum and a `match` makes the test meaningless.
10. **`dispatch.rs:4545 c158_a_blocking_task_holds_the_clock_until_the_runtime_observes_its_end` and the four `c160_*` tests (door.rs:1758–2111).** These test the test harness's park accounting (`blocking_in_flight`, arch-check 10's counted `spawn_blocking`). Any change to how blocking work is offloaded breaks them.
11. **The wire table's `Step::Logged`/`Step::InLog` fragments and `Forbid` surfaces (dispatch.rs:2019–2160), plus 157 literal `contains("…")`.** Rewording a log line or news sentence breaks several tests. `"every route closed"` alone appears in 5.
12. **Store `lib.rs:982 rebuild_reextracts_columns` and 72 other SQL-touching store tests.** Raw `SELECT`/`UPDATE` on `items`, `tabs`, `characters` and `item_events`, `pragma_table_info`, and `AS_V8`/`AS_V9` scripts break on any column or table rename. C48 declares the schema internal, and TESTING-NOTES says such a test "is mechanism". The migration tests over old DB files are legitimate, since an old file is a boundary. Ad-hoc corruption via SQL is not.

### Mechanism versus boundary: my estimate
- **daemon/tests:** about 115 door tests without escape hatches are boundary (journal + protocol). The 128 component tests and about 21 door tests with escapes are mechanism or mixed. **≈45% boundary / ≈55% mechanism.**
- **ratelimit spec + ladder (≈100):** behaviour-rich but pinned through the kernel's internal API. This is the correct "the component's spec" class. It survives every rewrite except one of the kernel's signature.
- **store:** ≈63% public API, ≈37% SQL-coupled.
- **plan:** ≈90% public functions, although `use super::*` grants private access.
- **client/protocol:** ≈95% boundary.
- **Across the whole scope:** roughly **55–60% pin behaviour at a boundary, 25–30% pin a kernel's internal API (cheap to keep if the kernel is stable), and 15–20% pin mechanism outright.** The AGENTS.md rule holds for the oracles and the door. It does not hold for the half of `daemon/tests` that sits off the door.

### Duplicated assurance
- **Invariant 4 (user-agent)** is pinned four times: mockggg's `answer` refuses with 400 in every mock test, the spec's seam table (spec.rs:2864), `transport/src/lib.rs` `the_production_transport_sends_the_prepared_user_agent…`, and client `contract.rs` `the_built_daemon_carries_the_registrations_user_agent`.
- **C223 (HEAD exactly when a route is unopened)** is held by:
  - `assert_wire_contract` on every daemon journal (harness.rs:945/979);
  - the client harness's `assert_journal_holds` (client tests/harness/mod.rs:864) on every process test;
  - `tools/persist-verify.py`, with arch-check 11 keeping three copies of `NO_HEAD_ROUTES` in sync;
  - the spec's `c223_*` tests;
  - the opening HEAD written into most wire rows' journals.
- **Pacing** is held by `assert_paced` on every journal, the spec tables, and each wire row's literal `wait_ms`.
- **Cloudflare blocks** are held by 21 ladder tests, about 8 wire rows, `dispatch.rs:729`, and the weekly cargo-mutants run.

Some of this is defensible defence in depth. But **the same rule is restated in three languages** (Rust oracle, client harness, Python verifier) and kept in step by a grep check.

---

## 4. Where types could replace tests and checks

Already typed:
- `auth::Secret`/`KeyringEntry` have no `Serialize` and a redacting `Debug` (`a_secret_and_a_keyring_entry_have_no_serialize`).
- `Prepared` has no `Debug`.
- The `Ticket` Drop means a dropped ticket is an answer of nothing.
- `Life` is an enum machine.
- The protocol uses exhaustive matches so a new variant fails to compile until it is pinned (wire.rs).
- Crate edges, not discipline, keep reqwest in the transport crate.

Candidates, roughly by payoff:

1. **A typed job kind plus typed params in the protocol.** Today `kind: String`, `params: serde_json::Value`, `CLIENT_KINDS: &[&str]` (job.rs:81,107,137).
   - Shape: `enum JobKind { Characters, Stashes{league}, Fetch{…}, … }` with the path rendering as a method.
   - Retires `c127_every_kind_the_protocol_names_is_a_row_of_the_table` (queue.rs:2401).
   - Shrinks `c127_rows_that_never_passed_the_door_fail_in_its_words` (queue.rs:2210), `c127_a_rendered_path_param_is_one_encoded_segment_or_no_url` (queue.rs:1998) and `c127_legitimate_values_render_to_these_wire_paths` (queue.rs:2295) to a handful of wire-parse cases.
   - Estimate: −400 to −600 lines. A typed error replaces the string-built refusal.
2. **Newtypes for route and endpoint key, account id, job id and priority.**
   - Today the endpoint key is the string `"stash@uuid"`, parsed by `split_endpoint_key` (limiter.rs:102–131). `JobId = u64` and `Priority = u8` are aliases.
   - Shape: `struct EndpointKey{route: Route, account: Option<AccountId>, realm: Realm}`, with `Route::opens_with_head()` replacing `NO_HEAD_ROUTES`/`TOKEN_ROUTE`/`head_exempt` (harness.rs:979).
   - This lets the harness oracle and the client harness call one function, and cuts arch-check 11 down to the Python copy.
3. **An admission permit as a type (invariant 1).**
   - Make `Prepared` constructible only from a `Permit` that `Lanes::step` issues. The permit's constructor would be private to `ratelimit`, carrying the `SendId` and ladder `Ticket`.
   - "A send that skipped admission" then fails to compile inside the daemon.
   - It does not retire arch-check 15, since crossing the crate boundary still needs the spelling check, but it moves the in-daemon half from grep to the compiler.
   - Modest test savings. The value is in structure.
4. **An effect-returning ladder (sans-IO).**
   - Shape: `Ladder::admit(&mut State, route, wall) -> (Admit, Option<Persist>)` and `answer(...) -> (Vec<Said>, Option<Persist>)`, with the shell doing the file write.
   - File faults become one effect-level case each, instead of chmod set-ups in `c217_*` (tests/ladder.rs:646–937, dispatch.rs:790–880).
   - Prerequisite for 5a and 5c below.
5. **Job entry as an enum per state** (`Entry::{Waiting, Running, Ended}`, with transitions consuming `self`).
   - Makes "end an ended job" and "persist an ended row" unrepresentable, or at least total, which removes the logged runtime paths.
   - Retires `a_second_end_and_a_second_write_change_nothing` (queue.rs:3410) and shrinks `a_transition_that_cannot_persist_does_not_run` (queue.rs:3694) and `a_held_result_on_a_row_that_is_not_running…` (queue.rs:3145).
   - Estimate: −150 to −300 lines. It will meet friction because the queue map is dynamic.
6. **Single-source constants instead of text-grep tests.**
   - Move `IDLE_SHUTDOWN` into the protocol crate, with the doc linking the const via an intra-doc link.
   - Retires `the_protocols_idle_doc_says_the_daemons_default` (idle.rs:244).
   - The same pattern applies to the copies arch-check 11 syncs.
7. **The limiter's raw-header snapshot.** `raw: serde_json::Value` travels through `observe`/`heard` for display only. A typed `RateSnapshot` (or keeping the snapshot in the choke shell) narrows the kernel's API. That reduces the signature churn behind lock-in case 5.
8. **Units.** Closure `secs: u64` and `since`/`until: i64` sit beside `Duration`/`Instant`/`SystemTime` (ladder.rs:89). A `WallSecs` newtype removes the `wall_secs(clock.wall())` conversions the ladder tests do by hand.

---

## 5. Where a different form of test would be cheaper and less brittle

### (a) One seeded simulation over the existing door
- **Generator.** From a seed, draw:
  - one to three accounts and a mix of jobs (submit, cancel, reprioritise);
  - a server model: the counting mock with drawn policies, or a script mixing 200, GGG 429 with drawn `Retry-After`, 401, 403/503, Cloudflare 1015, `cf-mitigated` challenges, Cloudflare 5xx, silent, late and truncated bodies, and 3xx;
  - clock moves and lid closes (`laptop_sleep`), restarts (`DoorBuilder::restore`), and disk faults once the ladder and queue return effects.
- **Oracles.** `Door::finish` already applies the four oracles. Add an **independent reference model** for pacing (see c) and per-trace properties:
  - a job a block answered is never sent again;
  - no send under a standing closure;
  - one trial at a time per closure scope;
  - after a 401, the next send is the token POST (the C87 table row);
  - every job terminal or waiting-with-a-reason at quiescence;
  - journal == wire.
- **What it replaces or shrinks:**
  - the hand-written journal expectations of about 25–30 of the 37 wire rows (keep about 10 as named examples);
  - a good part of `dispatch.rs` (4,734 lines), `refresh.rs` (1,778), `bearer.rs` (1,233) and the scenario half of `queue.rs` (4,560).
- **Rough estimate: 4–6k test lines become 1.0–1.5k** (generator + model + properties) **plus ≈1.5k** of retained example rows. Failures shrink to a minimal trace and a seed, which becomes a regression row.
- **Prerequisites:** seed tokio's select RNG (`Builder::rng_seed`, tokio_unstable) or make the production selects `biased`; use `BTreeMap` (or order-independent iteration) where order reaches output; stop polling in `wait_terminal`.

### (b) Expect tests: a timeline, or "oscilloscope", per scenario
Each wire row today carries 8-field positional journal tuples, e.g.
`json!(["GET","/fetch",429,false,true,SPACING_MS,"unclassified",false])` (dispatch.rs:~2585), plus `jobs`, `Logged`, `InLog` and `Closed` steps.

Render the journal, the job states, the closures and the news as one text block, with the existing `ACQ_UPDATE_FIXTURES` golden machinery or the `expect-test` crate:
```
  t(ms)   lane            send          answer  wait   closure
      0   fetch           HEAD /fetch   204     0
    200   fetch           GET  /fetch   429 RA0 200    Limited[fetch] 60s  "…closed for a minute"
  60200   fetch           GET  /fetch   200     60000  trial → ended
  jobs: #0 fetch done retries=1 ; #1 …
```
- This replaces the positional tuples, `Job` builders and fragment lists: **the wire table falls from ≈1,720 to ≈700–900 lines**.
- A wording or field change becomes one regenerated diff a reviewer reads (the C122/C153 rule, applied to the daemon, which today has no goldens).
- The ladder tests (tests/ladder.rs, 994 lines) and the `c226`/`c219` spec scenarios fit the same renderer: 30–40% smaller.
- Caution from TESTING-NOTES: goldens must name the facts a reader needs, so blind regeneration is visible. Keep the structural oracles as code. Expect blocks are for human-facing shape, not for invariants.

### (c) A model-based property test against a tiny reference limiter
- **The model (est. 150–250 lines).** Per lane: the last report's windows, the sends since, one in flight; global 200 ms spacing; closures with the doubling ladder (60 → 3600) and trial-alone.
- **The property.** For random event sequences (start, heard(headers), end, advance, lid close), production `Limiter`+`ladder::step` and the model agree on `admit`, `wait_for` and `eta`.
- **Gains:**
  - It de-circularises `assert_paced` (the oracle calls the model, not production).
  - It subsumes `etas_for_is_eta_for_over_fuzzed_event_orders` (hand-rolled SplitMix, spec.rs:1415) and many single-scenario `c219_*`/`c222_*`/`n6`/`n9` tests.
  - **spec.rs 5,474 → ≈3,000** lines: keep the pacing table as the human-readable spec, the parse grammar tables and the real-wiring tests.
- **Prerequisite:** narrow the kernel API (§4 item 7) so the property drives the production entry points (`hand_off`/`heard`/`end`), not the test-only `observe` shorthand.

### (d) Replay of recorded header traces
- No live journal is committed: `runs/` is gitignored and absent in this clone. `RUN-LEDGER.md` has about 100 rows of live runs. The owner's machine holds their journals, and `journal_line` records `start`, `heard`, `ts`, `status`, `rate` (all `X-Rate-Limit-*` + `Retry-After`) and `wait_ms` (rails.rs:683–707).
- **These are directly replayable** through the same reader `assert_paced` uses (`heard_of_line`, `rate_of`, harness.rs:1157–1210), and against the reference model from (c).
- **Proposal:** commit a small redacted corpus of 5–10 live journals (account ids hashed, no tokens; the journal holds none) as fixtures, and add one test that replays each through the model and production kernels.
  - It catches a kernel change that would have paced a real GGG trace differently: the "historical data replay" idea, essentially free.
  - It also yields realistic header distributions for the generator in (a).
  - Cost: ≈100–150 lines plus fixtures. It does not shrink existing tests. It adds the one un-gameable assurance offline tests lack (TESTING-NOTES "kind 3").

### (e) The iteration loop (structural, no timings taken)
- **The daemon's 35.8k test lines compile inside the daemon crate's test target** (`#[cfg(test)] #[path]` modules under `src/`). Every test edit rebuilds the whole crate, about 56k lines, in test configuration, and in-crate placement is also what enables the private reach.
- Store and plan moved their tests to `unit/` only to keep them out of the contract digest. They are still in-crate.
- **Splitting a sans-IO kernel crate** would let the spec, ladder, `Life` and model tests build in seconds without the daemon. Candidates: `policy.rs` 596, `limiter.rs` 882, ladder `step` and state, `Life` 229, the rails verdict.
- Moving the door scenarios to a daemon integration test over a small `pub` test surface would enforce the boundary by visibility rather than by the census. That surface is the "about five calls" in TESTING-NOTES §"What a rewrite keeps".
- Client `contract.rs` needs a full `cargo build --workspace` before it runs. That is fine for its 19 tests, but it is a build-order coupling.

---

## 6. Surprises

1. **The pacing oracle validates the product against itself.** `assert_paced` (harness.rs:1010–1155) instantiates production `Limiter` and `Ladder` to judge production journals. A kernel bug that the scenario's literal `wait_ms` does not catch passes every journal. The counting-mock oracle is the only independent pacing check.
2. **The choke point carries a parallel, test-only API.** `get`, `get_bearer`, `get_begun`, `exchange`, `opened`, `opening`, `check` and `eta_for` (choke.rs:595–1168) take 89 call sites in the spec, and the Limiter has a test-only `observe` with 65 call sites. **The spec tests partly a path production never takes.** It is still the same kernel underneath.
3. **Tests of the test harness are their own family:** `c160_*` (4, door.rs), `c158_a_blocking_task…`, `the_parking_clock_wakes_each_sleeper…`, `the_pacing_oracle_reads_an_answer_as_the_verdict_does` (harness.rs:1276) and the census's own `--self-test`. They are justified ("looks like coverage, isn't"), but they show how much machinery the virtual time needs: `door.rs` is 2,174 lines for 4 tests plus the DSL.
4. **There is a polling heuristic despite C158's "never a poll".** `wait_terminal` (harness.rs:647) yields 256 times before deciding the daemon is quiet, and it is used by every Boundary-class test. `exit.rs:~1447` polls a log file every 5 ms of real time.
5. **Text-grep tests:** `the_protocols_idle_doc_says_the_daemons_default` (idle.rs:244) greps another crate's source, and `c127_every_kind…` cross-checks string lists. Both would be type or const facts.
6. **AGENTS.md's invariant 3 pins name tests that are not functions.** `a_cloudflare_block_admits_nothing_and_survives_a_restart` and `dispatcher_never_retries_403_or_503` are only `Row.name` strings (dispatch.rs:2689, 3160). `git grep 'fn …'` finds nothing, so a reader or tool following the pin can be misled. `audits/whole-review-2026-11/…/tests.md:66` already noticed this.
7. **The project already has most of the ingredients:**
   - a virtual clock with a lid-close face;
   - in-process transport behind a real seam;
   - a park-driven auto-advance runtime;
   - teardown invariant oracles on every scenario;
   - a counting mock;
   - goldens infrastructure;
   - proptest as a dependency of the daemon (used once);
   - a weekly cargo-mutants run over exactly the kernel.

   What is missing is generation (seeds), an independent model, and moving half of `daemon/tests` from mechanism to those oracles.
8. **Infrastructure is large relative to the tests it serves:** ≈9.6k lines of daemon and client harness, test-only production code and `Boundary` bookkeeping read by a Python census, all so that tests sitting inside the crate can say which boundary they cross. Moving the scenarios outside the crate would make the census unnecessary.

---

## Ranked recommendations

1. **Write an independent reference model of limiter + ladder** (≈200 lines). Use it (i) as `assert_paced`'s judge, (ii) in a proptest against production over random event scripts, and (iii) to replay committed live journals. Cheapest, highest assurance gain; it also lets spec.rs shrink by about 40%.
2. **Add a seeded scenario generator to the existing door**, with `finish`'s oracles plus a handful of trace properties. Shrink the wire table and the scenario-heavy tests (dispatch, refresh, bearer, queue) to a kept core of named examples. Estimate: −3 to −5k lines.
3. **Render scenarios as expect or timeline goldens** under the existing `ACQ_UPDATE_FIXTURES` machinery. Replace positional journal tuples, log-fragment asserts and `Job` builders. Wording changes become one reviewed diff.
4. **Extract a sans-IO kernel crate** (policy, limiter, ladder state with effects, `Life`, the rails verdict). Its tests then build in seconds, and the kernel API is the only thing its spec pins. Make the ladder and queue return persistence effects instead of writing files.
5. **Do the type work:** a `JobKind` enum with typed params, `EndpointKey`/`Route`/`AccountId`/`JobId` newtypes, an admission `Permit`, an `Entry` enum per state, single-source constants. These retire the c127 tables, the doc-grep test, the head-exempt copies and the double-end paths.
6. **Retire or move the 128 declared component tests** as each mechanism is covered by 1–5. Use the C154 rule ("retired X; held by Y"), and run the census to track progress. Store: replace ad-hoc SQL corruption tests with public-API or migration-fixture tests, keeping the true migration tests over old DB files.
