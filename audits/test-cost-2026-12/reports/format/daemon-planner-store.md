# What a world file and a case file must say: the daemon, the mock, the planner, the store

## Conclusion first

- In this part a "world" is **not an account**. It is a **list of exchanges with GGG**: a request, then an answer with a status, headers, a body, sometimes a delay or a silence, and, for the store, the time it landed. The daemon's scripts and the store's ~224 `.record(` calls are the same thing in two spellings: `(method, path, status, headers, body)` and `(Endpoint, params, status, body, at)`.
- So "one statement, two uses" works **at the exchange level**: the same lines can be answered by a test transport to a daemon, or recorded straight into a `FactsWriter`. It does **not** work at the level of "what the account holds now". Most tests here care about the order and the failures of answers, not about the account's contents.
- The shipped mock serves an **account state** with real counting policies. That state is already half data (`MOCK_TABS`, `MOCK_LEAGUES`, `mock-items.json`) and could become one world file. Scripting (hold this request, answer this status) belongs in a **test-side wrapper transport around `Mock::answer`**, not in the mock.
- Above the exchanges you need a small second layer for what GGG never sends: sessions, keyring entries, job-ledger rows, intent (sync policy, buyouts), the planner's "now". Damage (corrupt rows, old schemas, unreadable files) stays in Rust.
- First trial: move `wire_rows` (58 scenarios, ~1,720 lines) into a text file read by the runner that exists now. A second trial tests the two-uses idea on the planner's `lib.rs` worlds.

## 1. Census of the worlds

**Daemon:** about 356 test functions (231 `#[test]`, 125 `tokio::test`), plus table rows: wire 58, admission over 100 (32 push sites, many in loops), restored ~12, token 10, pacing 23, seam 4, `exit::table` 20.
- **The GGG side.** 91 `Door::open` calls choose a `Server`:
  - an ordered script (`Script` 42, `Steps` 2, plus 8 `scripted_transport`);
  - "answer by account" with one held request (`Account` 25, plus 6 `account_transport`);
  - token transports (`Token` 4, `ByPath` 2);
  - closure servers written by hand (`Server::own` 15; about 14 named fake servers);
  - the real mock (`Mock` 10, plus 4 `transport::mock`), or nothing (`None` 16).
- **Answers:** `ScriptedResponse::full` ×108, 60 literal response structs, `token_answer` ×33. The `X-Rate-Limit-*` set is typed by hand about 33 times. Almost every body is a **marker** (`{"items":["done"]}`) on a made-up `/fetch` path. Real bodies appear only where the mock serves them.
- **Local state:** four session presets: none, `logged_in_sessions` (refresh due, 28), `live_sessions` (fresh token, 21), `two_accounts` (9). `RecordingCredentialStore` ×141, mostly empty, sometimes `failing`. Job-ledger literals: `disk_row` ×54, `sleep_row` ×10 (16-field `JobRow`).
- **Time:** a virtual clock from 2000-01-01, moved by `.advance(` 103 times. Expiries are written as `wall + 3600 s`.
- **Damage**, about 30 sites: SQL on `jobs` (`x'ff'`, a dropped table, a trigger), `schema_too_new`, file modes, an unreadable closures file.

**Store:** about 201 tests. About 70 fresh `FactsWriter::open_memory` worlds, each about **3 recorded responses** (147 in `lib.rs`).
- Endpoints: Characters 24, Stashes 23, Stash 21, Character 17, Leagues 15, Profile 7.
- Times are absolute seconds. Statuses are mostly 200, with some 503, 400 and 300.
- Items set about 10 fields (`id, name, typeLine, baseType, x, y, w, h, inventoryId, league`), now and then `note`, `stackSize` or `socketedItems`. The `item()` helper is written 5 times. The C145 tests send deliberately malformed bodies, which is still a GGG-level statement.
- `annotations.rs`: 27 tests over intent alone (70 `put`s), with no facts.
- `coverage`, `age`, `bound` and most of `derived`: pure functions, no world.
- Damage: SQL `'{nope'`, a hand-written older-build insert (`digest.rs`), a v1 ledger script (`jobs.rs`).

**Planner:** about 161 tests.
- `lib.rs`: about 47 fresh stores built with `store()`, `list()` and `fetch()` at given seconds, a v3 policy as JSON (19 puts), and a `now`.
- `listing.rs`/`shop.rs`: **2–3 shared snapshot scenes**, used 49 times, with about 20 small overlays (drop a buyout, add an unreadable row, make a tab not public, add an item).
- `site.rs`: one base `Facts` and 32 overlay cases. `game_side`, `currency`, `price`: text parsing, no world.
- `reference/pricing-snapshot-2026-09-07.json` (402 tabs, 1,977 items) is **already a world as data**, at the snapshot level.

Three representative examples:
- `dispatch.rs` `wire_rows`, the row "the 429's closure";
- plan `lib.rs` `staleness_forces_fetches_and_a_stale_listing_relists`;
- plan `listing.rs` `snapshot()`: 7 tabs, 1 character, 9 items, 10 buyout rows.

## 2. How worlds vary

- **Daemon:** each world is fresh, built from **named presets**: sessions, header sets, block shapes (`cloudflare_1015_429`, `origin_503`), and shared fragments (`opening_sent()`, `five()` invalid answers). Tests differ in the **sequence**, not in an overlay of state. About 10 loops in `wire_rows` make about 21 rows. The format needs ×N, presets and order, not overlays.
- **Store:** each world is fresh and is a **timeline**: list, fetch, fetch later with an item moved, gone, or back. Steps over time are the core, not an extra.
- **Planner:** a shared scene plus a small overlay (snapshot scenes), and short fresh timelines (`lib.rs`). It needs both.

## 3. What is computed, not stated

- **Waits from product constants** (in about 40% of wire rows): `SPACING_MS` ×48, `closure_ms(0)` ×25, `ROUNDED` ×14, `MAX_429_RETRIES` ×3, arithmetic such as `2*hold` and `3*hold + SPACING_MS + ROUNDED`, a cooldown ladder, and log times derived from the clock's origin. Pacing rows state expected waits as arithmetic (`10.0 + 0.1 - 3.0`) on purpose: the arithmetic is the reasoning.
- **Bounds and repetition:** `SEGMENT_MAX_BYTES`, `"a".repeat(n+1)`, `(0..5).map(invalid)`, `fetches(14)`, `each(0..13, Failed)`.
- **Mock-minted values:** random tokens, a profile uuid hashed from the name, "Fake Item i" filled to a location's count, league-prefixed tab ids.
- **Store-minted values in snapshot literals:** `response_id`, `seen_response`, `revision`, `created_at`, `note_unread`. A world ingested through the store mints these, so a test can no longer state them. About a third of planner scenes hold one.
- **Generated:** proptest strategies, pacing's seeded sim, digest generators. These stay Rust. Store worlds compute almost nothing.

## 4. The questions and the answers

- **Daemon questions:** a **sequence of protocol steps**: submit, await, cancel, advance, settle; reads of status, closed routes, the dashboard log and the log file; a second lifetime; an auth check, a logout, the lid closing.
- **Daemon answers:** each job's kind, end state, retries, payload marker, failure kind, and words carried and lacked; the journal projected to 8 columns per send; closures; halts; log fragments; forbidden fragments per surface; a bound on the clock; grants sent and keyring saves.
  - All of these are row-shaped. About 200 rows exist already.
  - Of the ~356 functions, I estimate about 35% could be stated as these steps (once a server can answer by bearer). About 30% reach inside (`pass()`, `Life` events, the choke point's internals, SQL). About 35% assert while a request is held (`bearer.rs`, the cancel family): those need a "hold #n, assert, release" step, which is a small language.
- **Store:** a record, or a read (`status`, `tabs`, `events_since`, `item`, `refresh_snapshot`). Answers are tuples of ingest counts, event lists, field values and error kinds. Table-able if each read gets a name and a JSON projection. The SQL assertions (66 in `lib.rs`) are not.
- **Planner:** `plan_refresh(snapshot, policy, now)` answers an ordered list of actions with reasons, which already round-trips through serde: a JSON fragment. Render output is text, so it is a golden.

## 5. The wire table, judged

- **Well:** each row is named for the test it replaced, and a comment cites its ruling. Failures name the row, the submit index and the job id, and the journal is compared whole with a diff. Rows are written from rulings, never regenerated from a run; keep that.
- **Badly:**
  - Notes and rulings are Rust comments, not a field. Pacing's `claims` field is the better model.
  - The journal is positional 8-tuples, where `null` means both "2xx" and "never landed".
  - One `#[test]` runs all rows, so the first failure hides the rest.
  - Jobs are referred to by index, so a 14-job row is hard to read.
- **It cannot express:** answers by bearer or account; more than one account (only `logged_in: bool`); a seeded keyring or ledger; assertions while a request is held; a job's `times`; order read from the log (priority); answers chosen by method rather than in order (`full_window_server`). `SecondLifetime` is one fixed step with a boolean.
- **A text row needs:**
  - a name, its rulings, a note, and a session preset;
  - script lines: method, path, status, a header preset or raw headers, retry-after (a number or raw), a body, a quiet form (silent, delayed d, late d), ×N;
  - steps with job ranges, job expectations with ×N, journal lines with **named columns**, forbids, and a bound on the clock;
  - number cells that take **product constants and `+ − ×`** (`spacing`, `closure(0)`, `rounded`, `max_429_retries`), resolved by the runner, so that a change to the spacing fails rows instead of rewriting them.
- Expand the loops into literal rows, with no templating.

## 6. One statement, two uses

- **Works:** an exchange line (`GET /stash/pc/Standard/t1 -> 200 at=1010 {…}`) can be answered in order by a test transport, or recorded into a `FactsWriter` through a path→`Endpoint` parse. It covers the store's timelines, the planner's `lib.rs`, most daemon scripts, malformed bodies and 4xx/5xx answers.
- **Breaks:**
  1. Intent: policies, buyout rows with revisions.
  2. "Now" and the fetch times: the store takes `at` per record, the daemon reads its clock, and the mock serves no time.
  3. History versus state: the mock answers from one state, but store tests need the state at t1, then at t2.
  4. Store-minted fields in snapshot literals.
  5. Daemon-local state: sessions, keyring, ledger, closures and rails files.
  6. Damage.
- **Second layer:** local lines written through product doors: `session <preset>`, `keyring <account> <secret>`, `ledger <id> <kind> <state> [params]`, `policy <json>`, `buyout <scope> <key> <json>`, `now <secs>`. Damage stays Rust.
- **The mock:** `Mock::answer(&HttpRequest) -> MockAnswer` is already the seam, and `transport::mock` wraps it in-process. Add a test-only `Server::World` in `tests/transport.rs`: scripted exchanges and holds first (by method and path, in order or "always"), and `Mock::answer` for the rest. The shipped mock needs only `Mock::with_world(World)`, which tree builds call with a default world compiled in as `mock-items.json` is now. That is no test door. `MOCK_TABS`, `MOCK_LEAGUES`, `PUBLIC_TABS`, the character functions and `mock-items.json` become that default world. The counting policies stay code.

## 7. Proposal

A line-oriented text file, like the CLI goldens: `ggg …` for exchanges, local lines for the second layer, and `$ …` for a question followed by its expected lines. One world and two cases, from `staleness_forces_fetches_and_a_stale_listing_relists` (C36, C42):
```
world plan-staleness
ggg GET /profile -> 200 at=1 {"uuid":"u-1","name":"tom"}
ggg GET /stash/pc/Standard -> 200 at=1000 {"stashes":[{"id":"t1","name":"One","type":"PremiumStash","index":0},{"id":"t2","name":"Two","type":"PremiumStash","index":1}]}
ggg GET /stash/pc/Standard/t1 -> 200 at=1010 {"stash":{"id":"t1","name":"One","type":"PremiumStash","items":[{item i1}]}}
$ plan pc Standard policy={all max_age=3600} now=5000
list-stashes pc Standard stale age=4000
fetch-tab pc Standard t2 "Two" PremiumStash never-fetched
fetch-tab pc Standard t1 "One" PremiumStash stale age=3990
requests 3, sends 3..9
$ plan pc Standard policy={all max_age=4000} now=5000
fetch-tab pc Standard t2 "Two" PremiumStash never-fetched
```
The wire row "the 429's closure" (C216, C26), its world and case together:
```
session none
ggg HEAD /fetch -> 204 headers=ggg
ggg GET  /fetch -> 429 headers=ggg retry-after=0 {}
ggg GET  /fetch -> 200 headers=ggg {"items":["after the closure"]}
$ submit fetch
$ await 0 done
job 0 fetch done retries=1 marker="after the closure"
sent HEAD /fetch status=204 ok counted=no wait=0
sent GET /fetch status=429 counted wait=spacing shape=unclassified block=no
sent GET /fetch status=200 ok counted wait=closure(0)+rounded
```
`{item i1}` expands to the ten-field item with defaults. That is the only macro.

- **Coverage:** all the wire, token, admission and restored rows; most store tests, once reads are named; the planner's `lib.rs`; and the listing/shop scenes, once they are ingested and stop stating minted ids. That is about four fifths of the worlds, but only about half of the daemon's free-standing tests.
- **Stays Rust:** the door and the parking clock (machinery); the journal oracles; `exit::table` (internal `Life` enums); pacing's sim, search and model; the proptest generators and `listing_before.rs`; damage staging; barrier choreography and tests that reach inside; `site.rs` (a pure function over abstract facts, not a world); `SEAM_TABLE` (4 rows, no gain).
- **First trial:** `wire_rows` becomes `crates/acquisition-daemon/src/daemon/tests/wire.txt`, read by `c158_the_wire_table_through_the_door` with one result per row. It **failed** if: the text needs templating beyond ×N, presets and constant arithmetic; or more than about 5 of the 58 rows need a new step kind or an escape to Rust; or the file is not clearly shorter and easier to read than the ~1,900 lines of rows and types it replaces; or a failure no longer names its row and line.
- **Second trial:** the planner's `lib.rs` worlds as `ggg` lines ingested into a `FactsWriter`. This tests the two uses.

## 8. What I read

- **Read whole:** the brief; the three earlier support reports; `dispatch.rs` row types, helpers, runner (4166–4488) and rows 1–5; `mockggg.rs` 1–1045; the `ScriptedResponse` constructors in `harness.rs`; `transport.rs` `ScriptedResponse`, `Scripted`, `account`, `mock`; the `Server` enum in `door.rs`; the row types of `queue.rs`, `refresh.rs` and `spec.rs`, and `SEAM_TABLE`; plan `lib.rs` helpers and one test; `listing.rs` builders and `snapshot()`; store `lib.rs` 200–380.
- **Sampled:** `wire_rows` (the c190/c216 rows, every name, counts by script); the heads of `admission_rows`, `restored_rows`, `token_rows`, `pacing_rows`, `exit::table`, the `site.rs` cases and store `snapshot.rs`; `mock-items.json` keys and field counts; `disk_row`, `sleep_row` and the session presets; the c225 barrier test; grep counts over every file in scope.
- **Not opened** beyond grep: `bearer.rs`, `credentials.rs`, `login.rs`, `sessions.rs`, `rails.rs`, `log.rs`, `parents.rs`, `idle.rs`, `evict.rs`, `stress.rs`, `list.rs`, `quote.rs`, `responses.rs`, `ladder.rs`; store `annotations.rs`, `digest.rs`, `world.rs`, `index.rs`, `jobs.rs`; plan `pricing.rs`, `price.rs` and `shop.rs` bodies; `mockggg.rs`'s inline tests.
