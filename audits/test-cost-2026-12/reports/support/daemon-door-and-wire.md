# Support code, slice 3: seven daemon test files

## 1. What it is

- About 4,400 lines in seven files of `acquisition-daemon/src/daemon/tests/`. About **45% is test content written as code**: two case tables (the wire table, the lifecycle table) and their row types.
- About **25% is one piece of machinery, the door** (`door.rs`). It runs a whole daemon in process on a virtual clock that moves forward only when nothing else can run. It also decides when a stuck test should fail.
- About **30% is hand-made fakes and glue**: eight GGG servers written as closures, seven copies of "build a submit request", and many small functions that dig one field out of a protocol answer.
- No helper is a second model of the product. What the tests expect is spelled out row by row.
- The fakes and readers exist because the product has no typed answers, no typed journal line, no constructors and no programmable fake GGG. Each test file builds its own.

## 2. Anatomy

Lines by role. These are function lengths from my rows, plus types, impls and constants counted by hand. They are approximate and include comments inside functions.

| Role | Lines | Main pieces |
| --- | --- | --- |
| case-table | ~2,120 | `wire_rows` 1,718; `exit::table` 217; the wire table's `Row`/`Step`/`Job`/`Forbid` types ~185 |
| plumbing | ~760 | `DoorBuilder` impl, the clock-moving hook (`IdleHook`, `Counters`), `or_stuck*`, the door's `settle`/`quiet`/`hold_clock`, the panic-child runners |
| world-builder | ~690 | 8 fake GGG servers, session seeders, daemons built by poking fields, `FaultyClock`/`Faulty`, `sleep_row` |
| driver | ~590 | `Door`'s `request`/`submit`/`await_*`/`browser`, scenario bodies shared by two tests each |
| reader | ~260 | one-field readers of the journal, the fixture's record and protocol answers |
| checker | ~140 | `assert_rejected_bearer_*`, `assert_halted`, `stopping_said`, `Door::finish` (which calls the harness's checks) |
| model | 0 | |

By file: `dispatch.rs` 1,885 (90% of it is the wire table), `door.rs` 1,164 (machinery), `exit.rs` 612, `bearer.rs` 465, `credentials.rs` 188, `evict.rs` 40, `diagnostics.rs` 4 (imports only).

The ten largest pieces:

1. **`wire_rows`** (dispatch, 1,718 lines). About 58 rows. Each row gives the HTTP answers GGG gives in order, the protocol steps a frontend takes, the expected journal columns, how each job must end, and which words must never appear. It holds the 429, Cloudflare, 5xx, 3xx, closure and trial cases for invariant 3. The runner is the test `c158_the_wire_table_through_the_door`.
2. **`impl Door`** (door, ~640 lines with docs). The scenario's handle: protocol requests, submit, status, waits for a job's state or end, a browser, reads of the journal and the fixture, clock moves, and `finish`, which runs the journal checks.
3. **`impl DoorBuilder`** (door, ~340). Builds a daemon on a test transport and a parking clock, inside a single-threaded runtime whose hook moves time. Its options mirror `Daemon::builder` one for one.
4. **`exit::table`** (217). Twenty lifecycle transitions as rows: events in, effects and final state out. Small closures compose the rows.
5. **The wire table's row types** (dispatch, ~185). `Row`, `Step` (11 kinds), `Job` with a fluent builder, `Forbid`, `Surface`, `Quiet`.
6. **The clock-moving hook** (`IdleHook`, `Counters`, `Accounting`, `Stuck`; ~200). Runs whenever the runtime parks: moves the clock, or wakes a `settle`/`quiet`, or fails a wait that nothing can ever answer (C160).
7. **The fixture choice** (`Server` with 8 variants, `Fixture`, `Token`, `ByPath`; ~140). Picks which fake GGG the daemon faces.
8. **`rejected_bearer_at_the_start`** (bearer, 84). A scenario body run in two shapes: three jobs, two held 401s, a waiter.
9. **`bearer_recording_server` and `renaming_server`** (66 each). Fake GGGs that hold chosen requests until the test lets them go, and record what arrived.
10. **`assert_rejected_bearer_not_dispatched`** (63). The check that no request carries a rejected token after its 401.

## 3. What is written again and again

- **Fake GGG servers written as closures:** 8 in this slice (`bearer_aware_server`, `bearer_recording_server`, `cloudflare_401_server`, `renaming_server`, `saturated_probe_server`, `full_window_server`, `one_a_window_server`, `hold_rows_server`), and 6 more in log.rs, parents.rs and queue.rs. Each writes the `X-Rate-Limit-*` header string by hand. That string appears 12 times in dispatch.rs alone and about 30 times across the daemon's tests. Three of the eight rebuild the same "hold a request until released" barrier, which `transport::account` and `delayed_token` already provide in another form.
- **Building a submit:** 7 in the slice (`submit_with`, two `submit_as`, `submit`, `submit_at`, `submit_request`, `Door::submit`), and more in stress.rs, list.rs, queue.rs and acquisition-client's contract.rs.
- **Unwrapping a protocol answer** with `match … other => panic!`: about 50 sites across the daemon's tests. Named copies: dashboard errors ×4 (`logged`, plus `dashboard_errors` in login.rs, rails.rs and refresh.rs), the daemon status's rails field ×5, `submitted` ×3.
- **Reading one journal column:** `methods_of`, `exit::journal_methods` (a word-for-word copy of `Door::journal_methods`), `journal_waits`, `ts_seconds` (which `harness::journal_ms` already does).
- **Reading one column of the fixture's record:** `received_methods`, `wire_methods_of`, `harness::wire_methods`.
- **A failure's words:** `error_of`, `failure_of`, `kept_failure`.
- **A session seeded with a token:** `stale_session`, `session_with_life`.
- **A daemon built, then fields set by `Arc::get_mut`:** `saving_daemon`, `exit_daemon_on`, `world_daemon`, `restoring_daemon_on`.
- **The same door opened on the account server with a recording credential store:** `cancel_door`, `token_route_door`, `fault_door`.
- **Poll a future once:** `polled_once`, `futures_poll_once`, plus `tests/transport.rs` and four inline copies.
- **Run this test binary again as a child that panics:** two full copies (credentials.rs and exit.rs). Each has its own `hook_ended`, its own child body and its own `Command`.

## 4. What the tests lean on that the product does not provide

- **No typed protocol answers.** `Response` is an enum of struct variants with no accessors. Hence the ~50 match-and-panic sites, the readers, and `AuthAnswer`, which is a hand copy of `Response::Auth`'s fields.
- **No constructor for a submit.** `Request::Submit` has five fields and no default, hence seven builders.
- **No `Outcome::error()` or `payload()`.** Hence `error_of`, `failure_of`, `fetch_payload_marker`, `kept_failure`.
- **The journal has no type.** Tests read it as JSON by column name (`l["method"]`, `l["wait_ms"]`, `l["ts"]`), and every column gets its own reader. One serde type for a journal line would serve the tests, the harness's checks and any tool.
- **`JobRow` has no constructor or `Default`.** `sleep_row` writes out all 16 fields.
- **`Daemon::builder` exists, but the component tests' `test_daemon` bypasses it.** So tests set `credential_store`, `jobs_db`, `exit`, `world`, `store_dir` and `shared.auth` after the daemon is built.
- **The mock GGG has no rules or holds.** A scenario that needs "answer by bearer", "a window always full" or "hold this GET until I say" writes a server. The `Server` enum has eight variants for the same reason.

## 5. What reaches inside

37 of 105 helpers, about 840 lines, plus the door itself.

- **Seeding sessions** with `Sessions`/`AuthSession` (`stale_session`, `session_with_life`, the door presets). This breaks if the session type or its expiry fields change.
- **Locking `daemon.shared`** to set or read state: `saving_daemon`, `credentials::keyring_of`, `park_a_job_at_the_token_route`, `in_memory`, `held_job`. This breaks if shared state is renamed or split.
- **Calling internal functions directly:** `valid_access_token`, `daemon.submit`/`submit_child`, `pass()`, `connections.admit`, `mark_activity`, `life_probe`, `install_panic_hook`, `RUNNING_JOB`. This breaks if any of them is renamed or its signature changes.
- **On-disk internals:** the SQLite `user_version` (`schema_too_new`) and the `JobRow` layout (`sleep_row`). A new column or field breaks them.
- **`exit::table`** is written in `Life`'s internal `Event`/`Effect` enums. Reshaping the lifecycle machine means rewriting all 217 lines.
- **The door** reads `blocking_in_flight`, `events` and `auth_changed`, and depends on a single-threaded runtime's park hook. That is deliberate (the module says so), but any change to how the daemon counts its blocking work changes the door.

## 6. What would make most of this unnecessary

1. **Move the wire table out of code.** `wire_rows` is ~40% of the slice and is pure data: HTTP answers, protocol requests, expected journal arrays, end states, forbidden words. Put it in one file that the existing runner reads. The few computed numbers (`SPACING_MS`, `hold + ROUNDED`) become literals with a comment, which suits rows that are "written from the ruling". `exit::table` could follow if `Event`/`Effect` get a short text form. The owner and other agents could then read and add cases without reading Rust.
2. **Give the protocol crate typed conveniences.** `Request::submit(kind)` with chained setters, `Response::into_submitted() / into_status() / into_rails()`, and `Outcome::error()/payload()`. This removes about 50 match sites, the seven submit builders, `AuthAnswer` and most of the readers here. The daemon cannot link the client crate (C1), so these belong in the protocol crate, which every frontend already links.
3. **A typed journal line.** One serde struct, shared by the daemon's writer, the harness's checks and the tests. This removes every column reader and the timestamp parsers.
4. **One fake GGG driven by rules**, probably the mock grown: answers chosen by path, method and bearer; rate headers built from a policy value; any request holdable, with arrival and release barriers. This would replace 14 closure servers and most of the `Server`/`Fixture` variants. Bearer scenarios with fixed server rules could then become wire-table rows too, leaving as code only the ones that need hand-placed barriers.
5. **Build every test daemon through `Daemon::builder`, and make `DoorBuilder` a thin layer over it** (builder, fixture, runtime). The `Arc::get_mut` pokes go, and so does most of the "inside" reach in the component tests.
6. **Keep the door, but shrink its surface.** It is the right idea: one place where virtual time and the stuck-test verdict live. Once points 2–4 land, it loses its fixture plumbing and several readers. Replacing its clock hook with tokio's paused clock is not a straight swap: the door also models the lid closing (wall clock moves, monotonic clock does not), which tokio's clock lacks.
7. **Small, sure wins:** one `run_self_as_child(test, env)`, one `poll_once`, `Door::cancel` and `Door::dashboard_errors`, a `Default` for `JobRow`. Delete `exit::journal_methods` and call `Door::journal_methods` instead.

## 7. What was read

- **Read whole:** every helper function in the slice; `door.rs` lines 1–1760 and 1870–1955 (the whole door, its types and hook); dispatch.rs's helpers, the wire table's types and the first ~120 lines of `wire_rows`; `exit::table`; the helper regions of `bearer.rs`, `credentials.rs`, `exit.rs`; the head of `evict.rs`.
- **Sampled:** the rest of `wire_rows` (every row name and loop scanned, and rows counted by script); the test bodies, enough to see how helpers are used; the first 35 lines of the wire table's runner.
- **Not opened:** `harness.rs`, beyond its function list (it is another slice's); the other daemon test files, beyond `grep` for twins.
