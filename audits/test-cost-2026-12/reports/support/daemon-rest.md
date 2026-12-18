# Support code, slice 4: the daemon's tests (`acquisition-daemon`)

## 1. What it is

- About 5,200 lines in 20 files: 3,881 lines in 236 helper functions, and about 1,300 more in types, `impl`s and constants.
- A third of it is **a fake GGG and a fake world**: in-process HTTP servers, scripted responses, an in-memory keyring, sessions and daemons built by hand.
- A quarter is **case tables written as Rust**: four tables (976 lines) hold rows of inputs with their expected answers.
- The most valuable part is small: **journal oracles**. About 600 lines replay the send journal of every test through the product's own limiter and ladder, and check invariants 1–3 on every scenario.
- The rest is the same few things written again in each file: a door preset, a session, a token body, a status reader.

## 2. Anatomy

Lines by role. Function lines come from the rows. Types and constants are my count from reading the files.

| role | functions (rows) | plus types/consts | about |
| --- | --- | --- | --- |
| world-builder | 1,238 (98) | ~495 (keyring recorder, response constructors, transport types, `SetBack` clock) | 1,730 |
| case-table | 976 (4) | ~255 (row types `Admission`, `Restored`, `Row`/`Step`, `SEAM_TABLE`) | 1,230 |
| plumbing | 324 (31) | ~485 (`ParkingClock`, `TestPath`, `Hold`/`Ends`, guards) | 810 |
| driver | 475 (35) | – | 475 |
| reader | 437 (47) | – | 440 |
| checker | 335 (17) | – | 335 |
| model | 96 (4) | ~25 (`SplitMix` RNG) | 120 |
| other | – | ~20 (`Boundary`, a label for a census script) | 20 |

Reach: 145 rows (2,520 lines) use only boundaries: the protocol, the wire, the store's read API. 91 rows (1,361 lines) reach inside.
Fate, by my judgement:

| fate | rows | lines |
| --- | --- | --- |
| keep | 144 | 1,928 |
| data-file | 4 | 976 |
| shared-kit | 60 | 726 |
| product-could-provide | 15 | 155 |
| inline | 13 | 96 |

The ten largest pieces:

1. `queue.rs` `admission_rows`: 454 lines, plus a 90-line row type. Over a hundred submits a client may not make, each with the words its refusal must carry (C127).
2. `testing.rs` `ParkingClock`: ~290 lines. The test clock every daemon test runs on. It stands in for tokio time and the wall clock, and models the lid closing.
3. `refresh.rs` `token_rows`: 259 lines, plus 70 of row types. Token-endpoint answers against the checks, marks, journal, grants and saves they produce.
4. `harness.rs` pacing replay: `assert_paced` 136 lines, plus `heard_of_line`, `rate_of` and `journal_ms`, about 215 in all. It replays every journal through the product's limiter and ladder. This is the pin for invariants 1 and 3.
5. `spec.rs` `pacing_rows`: 162 lines. Rate-limit headers and send history against the expected wait. Pure data.
6. `harness.rs` `RecordingCredentialStore`: ~135 lines. An in-memory OS keyring that records calls, fails on demand, and pauses at hooks.
7. `harness.rs` `ScriptedResponse` constructors: ~105 lines. Hand-written Cloudflare, openresty and GGG pages and headers (N28, N35, N48).
8. `transport.rs` `scripted_with` and its types: ~150 lines. A GGG that answers a script in order, records each request, and reports faults.
9. `transport.rs` `http_request`, `answered` and `read_response`: ~125 lines. An HTTP client and server written again in-process, so no test opens a socket.
10. `queue.rs` `restored_rows`: 101 lines, and `spec.rs` `SEAM_TABLE` with its senders: ~120 lines. More tables.

## 3. What is written again and again

- **Door presets.** Seven functions call `Door::open` with a fresh clock and keyring: `queue_door`, `script_door`, `logged_out`, `refresh_door`, `keyring_door`, `landing_door`, `restored_door`. Three of them also seed a keyring entry and an index row the same way.
- **Session builders.** Eight build an `AuthSession` with tokens and an expiry:
  - in the harness: `logged_in_sessions`, `live_sessions`, `two_accounts`;
  - in other files: `indexed_sessions`, `expired_session`, `scenario_session`, the inline session in `session_daemon_on`, and `stale_session` in `bearer.rs`.
- **Daemon constructors.** `harness::test_builder`, `login::login_daemon` and `sessions::session_daemon_on` each copy the same `Daemon::builder` body (log file, News, rails, recorder). The harness itself stacks five constructors on top of it.
- **Token grant JSON** (`access_token`, `refresh_token`, `expires_in`, `username`) is spelled six times: `token_body`, `login_tokens`, `sessions::tokens`, `transport::account`, `answering_token`, `log::token_aware_server`.
- **Rate-limit header strings** are typed by hand at least seven times: `ScriptedResponse::full`, `full_rate_headers`, `roomy_headers`, `log.rs` `API_RATE` and its inline copy, `two_tabs_server`, `TOKEN_HEADERS`, and `bearer.rs` `api_headers`.
- **Protocol readers**, each a `match Response::X {..} => .., other => panic!`:
  - `dashboard_errors` three times, identical;
  - `rails_status` twice, plus `marks` and `closed_routes`;
  - `check` and `logout` twice each;
  - `refusal_of` and `auth_check_refused`.
- **Submit builders**: `submit_of`, `list::submit`, `stress::submit`, and `dispatch.rs`'s `submit`, `submit_at` and `submit_as`.
- **Small plumbing**: "await under HANG" (`within_hang`, `answer`, `parked`, `await_a_look`) and "poll once" (`at_first_poll`, plus `polled_once` and `futures_poll_once` outside the slice).
- **`generated.rs`** (`cases`, `config`) is a deliberate copy of the client's and the search crate's.
- **`files_under`** and **`with_mode`** have twins in the desktop's and the store's tests.

## 4. What the tests lean on that the product lacks

- **A typed send journal.** The journal is the GGG-side contract (`TESTING-NOTES.md`), but the daemon writes it as loose JSON. So the tests:
  - read it as `serde_json::Value` with string keys;
  - turn its timestamps into milliseconds with hand-written calendar arithmetic (`journal_ms`, and `ts_seconds` elsewhere);
  - rebuild a `HeaderMap` from it (`rate_of`);
  - rebuild what the ladder heard (`heard_of_line`);
  - pick fields out for their tables (`token_projection`, `journal_projection`).
- **A way to write rate-limit headers.** The pacing crate parses `X-Rate-Limit-*` but cannot render them, so every test types header text by hand.
- **Named answers for the ladder.** `Heard::of(Some(403), true, false, None, None)` takes positional booleans. Six one-line wrappers in `ladder.rs`, and spellings in `quote.rs` and `harness.rs`, exist to give those calls names.
- **Typed answers from the protocol.** Every reader above exists because `Response` is one enum, and a caller must match it and panic on the rest.
- **Constructors.** `JobRow` has no constructor (`disk_row` is used 53 times). `Sessions::with` exists only behind `cfg(test)`. The daemon gives no way to reach its credential store: `harness_credentials` downcasts through `Any`.
- **Defaults on the door.** `Door::open` makes every caller pass a fresh clock and keyring, hence the seven presets.

## 5. What reaches inside, and what would break it

91 rows reach inside:

- `held`, `logged_in`, `waiting_fixture`, `refresh_waiters` and `wait_for_refresh_waiters` read or write `daemon.shared`: the jobs map, `auth.one().refresh_flight`, and an entry made by `Entry::fixture`.
- `forgetting` replaces the choke point's private limiter.
- `per_job_snapshot` and `learned_daemon` call `keyed_route_for`, `lanes` and `opening`.
- `list.rs` and `stress.rs` submit through `Daemon::submit`, which is test-only.
- `break_queue`, `freeze_queue_row` and `login_fails_whole` run SQL against the `jobs` table: a drop, a trigger, `outcome = x'ff'`.
- `spec.rs` drives the test-only `ChokePoint::with_transport`, `get_bearer`, `taught` and `opened`.

What breaks them: renaming a field of `Shared`, `AuthSession` or the refresh flight; any change to the `jobs` table's name or columns; reshaping the choke point's constructors. The SQL helpers break silently: a renamed column means a trigger that never fires.

**Test-only doors in the production source.** About 70 `#[cfg(test)]` sites in 13 files, roughly 320 lines. Most are in `ratelimit/choke.rs` (~73), `daemon.rs` (~75) and `daemon/server.rs` (~39), the rest in `dispatch.rs`, `entry.rs`, `auth.rs`, `ladder.rs`, `rails.rs` and `news.rs`. They are:

- constructors (`with_transport`, `Sessions::with`, `Entry::fixture`, `News::scratch`);
- hooks a test pauses on (`refresh_landed_hook`, `LifeProbe`, the transport slot on the builder);
- test-only send paths (`get_bearer`, `check`, `exchange`, `ALWAYS`);
- exposure (`Secret::exposed_for_test`, `Filed::own`, `PartialEq<&str> for Secret`).

Inline `mod tests` blocks in production files add about 2,100 more lines (`rails.rs` 912, `mockggg.rs` 440, `auth.rs` 423, `frame.rs` 200). They are outside this slice and were not counted.

**The mock GGG (`src/mockggg.rs`).** About 1,200 lines of production code plus `mock-items.json` (1,348 lines). It is compiled into every `acqd`, not just test builds. It is a second statement of GGG:

- OAuth: the authorize page, a PKCE-checked code exchange, refresh rotation;
- counting rate-limit policies with real sliding windows, restrictions and 429s;
- the user-agent check (invariant 4);
- leagues, tabs, characters and items.

Tree builds talk to it over TCP. Tests talk to it in-process through `transport::mock`. Only `stress.rs`, `list.rs` and the door's `Server::ByPath` use it. Most scenarios use bespoke scripted servers instead.

## 6. What would make most of this unnecessary

1. **Ship the oracles as a product feature.** `assert_paced`, `assert_wire_contract` and `assert_never_over_the_limit` already replay a journal through the product's own rules. Make them a verifier that the daemon or `acq` exposes ("check this journal"), run over every test's journal *and* every live run's journal under `runs/`. Then the most valuable 600 lines stop being test support. They become a tool the live-run skill uses too.
2. **Type the journal.** Have the daemon write a serde `JournalLine` struct: millisecond instants, headers as a map, the verdict and what was heard stored explicitly. Readers deserialize it. That removes `journal_ms`, `rate_of`, most of `heard_of_line`, `read_journal`, and both projection helpers, and makes the GGG-side contract a type rather than a convention.
3. **Move the tables out of Rust.** Admission, restored rows and pacing are already data: requests, headers, numbers and words. That is 976 lines of rows plus about 255 lines of row types. As JSON or TOML read by one runner, the admission table becomes a protocol-level corpus that any frontend's tests could replay. The pacing table belongs to the pacing crate.
4. **One scriptable GGG instead of eight.** Give `mockggg` a fault and hold script: hold the Nth request on a path, answer this status, rename the account. That would retire most of the bespoke servers: `token_aware_server`, `two_tabs_server`, `abandon_then_success_token_responses`, `delayed_token`, `answering_token`, `token_endpoint_answering`, `api_answered_by`'s server, and most of the `ScriptedResponse` constructors. Tests would then also exercise the same GGG model that tree builds use.
5. **One world builder.** `World { sessions, keyring, index, script, rails }` producing a `Door`, with defaults for the clock and keyring. It replaces the seven door presets, eight session builders and three daemon constructors (~300 lines).
6. **Small product additions:**
   - `Policy::to_headers` in the pacing crate;
   - named `Heard` constructors;
   - `JobRow::waiting(id, kind)`;
   - typed `Response` accessors in the protocol crate (or `door.dashboard()`, `door.rails()`, `door.check()` on the Door);
   - a non-test `Daemon::credential_store()`.

   Together these remove about 60 small helpers.
7. **Fewer reaches inside.** Most of the 91 inside rows read state that the protocol already reports (`Status`, `DaemonStatus`, `AuthStatus`). Moving component tests onto the door would remove many of the `cfg(test)` doors along with them.

## 7. What was read, sampled and not opened

- **Read whole:** the support parts of `harness.rs`; `testing.rs`; `transport.rs` (its support half, not its own tests); `login.rs`, `sessions.rs`, `log.rs`, `list.rs`, `parents.rs`, `quote.rs`, `rails.rs`, `responses.rs`, `stress.rs`, `ladder.rs`, `generated.rs`; `tests/environment.rs`; `tests/main.rs`.
- **Read in part:** every helper region of `spec.rs`, `queue.rs` and `refresh.rs`, and the row types of those three files.
- **Sampled:**
  - the four big tables, at their first rows and their ends;
  - the 490-line test inside `harness.rs`;
  - `door.rs`, `dispatch.rs`, `bearer.rs` and `credentials.rs` (outside the slice), only where I checked for twins;
  - each `#[cfg(test)]` site, its first lines only;
  - `mockggg.rs`, its header and outline.
- **Not opened:** `idle.rs` (two support lines); the inline test modules in production files.
