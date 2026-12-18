# Support code in the CLI's and the client's tests (slice 5)

## 1. What it is

- About 7,500 lines across 43 files. 5,661 of them are the 345 helper functions in the CSV. The other ~1,860 are types and `impl`s: the browser client, the golden recorders and the seeded world's table.
- Two thirds of it is **one shared process harness**, which every frontend's tests include by `#[path]`. It isolates a test, starts and stops `acqd`, does the scripted mock login, reads the send journal, drives a headless browser, and records and normalises golden transcripts.
- The other third is in the CLI's test files. It is mostly **the same few jobs written again in file after file**: hand-seeding a store through `FactsWriter`, running a command the text printed, reading stderr, and scanning HTML.
- Very little of it reaches inside the product: 14 helpers, 288 lines. Almost everything goes through the binary, the protocol, the store's public API or a page.
- The CLI leans on 82 golden files (9,505 lines with 1,024 checked `# holds` facts), plus `CLI-REFERENCE.md`, `README.md` and `release.yml`.

## 2. Anatomy

Lines by role. The first column is exact, from the CSV. The second adds my estimate for the non-function code.

| role | helpers | lines in helpers | with types/impls (est.) |
| --- | --- | --- | --- |
| plumbing (isolation, processes, normalising, shells) | 99 | 1,402 | ~1,500 |
| driver (run acq, post forms, start daemons, drive a browser) | 74 | 914 | ~1,560 (the browser's `Cdp` alone is ~550) |
| world-builder (stores, items, saved searches) | 43 | 1,195 | ~1,470 (`Seeded`'s table and variations) |
| reader (stdout, JSON fields, HTML scraps, journal) | 93 | 1,120 | ~1,290 |
| checker (goldens, journal oracle, C16/C116/C138) | 22 | 559 | ~960 (`Transcript`, `Pages`) |
| model (fake daemons, HTML form submission, a search rule) | 9 | 371 | ~370 |
| case-table | 3 | 33 | ~70 (journey constants, `Step`) |
| other (the CLI-REFERENCE generator) | 2 | 67 | 67 |

The ten largest pieces:

1. **`cli/tests/harness/mod.rs`, the golden recorder** (`Transcript`, `golden`, `normalise` and its eleven rules, ~700 lines). It records `$ acq …` runs, checks each `# holds` fact against the raw output, and masks paths, job ids, pids, ages, etas, digests, tokens and version strings. It stands in for a snapshot-testing tool.
2. **`client/tests/harness/browser.rs`** (729). A hand-written WebSocket and Chrome DevTools Protocol client with no crate behind it. It can hold, fulfil and fail requests, and it fails a test when the page logs an error. It stands in for Playwright or Puppeteer.
3. **`client/tests/harness/mod.rs`** (933). It holds:
   - the isolation list (every `ACQ_*` knob);
   - scratch directories;
   - locating `acqd` and starting the mock daemon;
   - the scripted login;
   - the in-process `Session`;
   - the send journal's reader and its whole-session oracle (`assert_journal_holds`);
   - two hand-written HTTP clients.
4. **`cli/tests/web.rs` support** (975). Its own world seeder, about 25 HTML scanners (links, forms, attributes, `class="way"`), a second model of a browser's form submission, and the "every request is a way on its page" checker.
5. **`client/tests/harness/seeded.rs`** (515). The owner-shaped world as one Rust table: Alice, Bob and Carol, written through the store's ingest and the plan crate's typed puts. Variations such as `alone`, `scopes` and `unfetched` return new tables.
6. **The CLI harness's web half** (`WebUi`, `Pages`, `page_golden`, `panes_golden`, `no_state`; ~330). It records `<main>` of each page into goldens, cuts out the search form, and checks that no cookie is set and only listed scripts are loaded.
7. **The CLI harness's shells** (`in_shell`, `line_in_shell`, `printed*`, `cmd_*`; ~200). It runs a printed command the way a person pastes it into sh, pwsh, PowerShell 5.1 or cmd.exe.
8. **`cli/tests/price_json.rs`** (296). Six hand seeders, plus a printed-command runner and an offer runner.
9. **`cli/tests/browser.rs`** (240). JavaScript selector strings and the `pick` drivers for `lists.js` and `window.js`.
10. **`cli/tests/seat_faults.rs`** (220). Seven hand seeders, and three readers of printed commands.

Largest single functions:

| function | lines |
| --- | --- |
| `seeded.rs` `alice` | 152 |
| `shop_json.rs` `seed` | 122 |
| `no_ids.rs` `literals` (a hand-written Rust lexer) | 107 |
| `web.rs` `seed` | 102 |
| `submitted.rs` `submitted` | 99 |
| `assert_journal_holds` | 76 |

### How the shared harness is layered

- **Base: `acquisition-client/tests/harness/`.** `mod.rs`, plus `diff.rs`, `temp.rs`, `journey.rs`, `seeded.rs` and `browser.rs`. It names no binary. Each adapter hands it the executable.
- **CLI adapter (`cli/tests/harness/mod.rs`)**
  - Takes: `mod.rs` re-exported whole, `journey.rs`, `seeded.rs` and `browser.rs`.
  - Adds: `acq`-bound commands, offline and capped variants, shell paste emulation, `StopOnDrop` login guards, the golden recorder and normaliser, `acq web`'s `WebUi`/`Pages`, and `submitted.rs`.
- **MCP adapter (`mcp/tests/harness/mod.rs`, 526 lines)**
  - Takes: `mod.rs`, `journey.rs` and `seeded.rs`.
  - Adds: its own `exe`, `command`, `acq`, `login_as_mock` and `start_daemon_with`, the `Mcp` stdio client, and checks that the MCP server speaks as the CLI does.
- **Desktop adapter (`desktop/tests/harness/mod.rs`, 342 lines)**
  - Takes: `mod.rs`, `seeded.rs` and `browser.rs`.
  - Adds: `exe`, `command`, `acq`, `logged_in`, `profile_of`, `printed_posix`, bulk and card worlds, and `QUIET_PAGES = true`.
- **Other includers.** The verbs crate's `tests/daemon.rs` takes `mod.rs` and `seeded.rs`. The window crate takes `seeded.rs`. The protocol, pacing and search crates take only `diff.rs`. The client's own `contract.rs` takes `mod.rs`.

So every adapter writes the same thin binding again (`exe`, `command`, `acq`, a login wrapper, `known_browsers`, `profile_of`). The shared file can't name a binary, and a shared test-support crate would be a new dependency edge, which is not ruled. `client/src/tests/generated.rs` says so and keeps copies on purpose.

### The non-Rust files

- **`tests/goldens/<test file>/<name>.txt`, 82 files in 16 directories.** Each one is a normalised transcript:
  - `$ acq <args>`, then `# holds "<fact>"`, `--- stdout`, `--- stderr` and `--- exit N`;
  - or, for pages, `GET <path>` and its `<main>`, with the token, address, plan envelope and search-form panes masked.
  - `web/` is 5,343 lines in 14 files. `search_json/` is 1,591 lines and `seat_faults/` is 1,237 lines in 34 files.
  - To regenerate: `ACQ_UPDATE_FIXTURES=1 cargo nextest run -p acquisition-cli --test main <stem>`, then read the diff.
  - A recording with no fact is refused. `normaliser.rs` checks that normalising every committed golden again changes nothing.
- **`CLI-REFERENCE.md` (937 lines)** is written by `cli_reference.rs` walking every `--help`, under the same switch.
- **`README.md` and `.github/workflows/release.yml`** are read by `readme_tour.rs`. It checks the tour's verbs and flags, and that the release archives are named as `tools/release-package.sh` names them.

## 3. What is written again and again

- **Hand-seeded stores through `FactsWriter::open` + `record(Endpoint…)`.** 17 helpers (~780 lines) in 9 files: `plan_json`, `price_story`, `shop_json`, `store_answers`, `web`, `search_json`, `apply_loop`, four in `price_json` and six in `seat_faults`. There are also 95 `FactsWriter::open` calls in CLI test files. Each one builds its own stash-list body, stash body and Chaos Orb item.
  - `seeded.rs` already has `stash`/`stashes` builders, but they are private.
  - `shop_json::seed` and `web::seed` largely re-create Alice's tabs from `Seeded`.
  - `price_json::bob_holds_items` re-creates `Seeded`'s Bob.
- **Running a printed command.** 7 helpers: `run_printed` in four files, `run_offered`, `run_as_printed` and `run_argv`.
- **Pulling the commands out of a printed text.** 6 helpers: `printed_commands` ×2, `printed_price_commands`, `printed_in_next`, `printed_in_line`, and the scan inside `store_answers::run_printed`.
- **`stderr(out)` / `stdout(out)` / `text(out)`.** 8 one-line copies in 6 files, beside the harness's `text`.
- **The journal-on trio** (`acq`, `login_journaled`, `plan`/`apply`/`payload`). Copied across `characters_wire`, `realm_wire` and `apply_loop`; 9 helpers.
- **HTML reading.**
  - `unescaped` ×2 plus an inline third copy in `hidden_plan`;
  - `attribute`/`attributes` ×2;
  - forms read four ways: `submitted`, `posted_forms`, `place_form` and `box_fields`;
  - about a dozen one-off scans.
- **Hand HTTP clients.** `raw_at` and `http_get`, plus `go`, `follow`, `json_at` and `refused_json` over `WebUi`.
- **Small repeats.** Fake daemons on the socket ×2 (`stopping_peer`, `foreign_daemon`); "find the daemon log" ×3; `wal_len` ×2; `kill -SIG` ×2; "submit a mock sleep" ×3. `world.rs` re-implements the harness's daemon start for a named store, and `watch_recovery::client` copies `compatible_client`.

## 4. What the tests lean on that the product does not provide

- **A typed send journal.** `sends`, `windows` and `league_of` re-parse each journal line, including the `X-Rate-Limit-*` grammar the pacing crate already parses. This is because the harness may not link pacing. A typed journal record (protocol or store crate) that carries the parsed windows and the league would remove ~70 lines and a second statement of the header grammar.
- **A stable clock in the output.** `age_rule` and `aged_before` exist because seeded fetches "grow older every day" against a wall-clock `ACQ_NOW`. A fixed `ACQ_NOW` constant per test would make ages exact. `progress_rule` drops interim progress lines that depend on poll timing; a non-tty mode that prints only a job's last line would remove it.
- **A command tree.** `cli_reference.rs` scrapes clap's help text to find subcommands. An `acq` that writes its own reference, or a build step, leaves the test only a comparison.
- **Answers a page can check itself.** `web.rs::tabs_pointed` restates the search crate's `tabs_pointer` rule over JSON. The document could carry the verdict. `price_story::assert_consistent` is `ShopRender`'s own invariant.
- **A store dump.** `store_answers::held_documents` opens four stores read-only to compare a world before and after backup and restore. A dump verb would replace it.
- **Builders.** The store has no public builder for a stash response or an item. `Seeded` has them, but privately, so 17 helpers rewrite them.

Where the product does provide, the tests use it:

- `RefreshPlan::from_value`, `PriceWrite`, `ShopRender`, `ShowView`;
- the search crate's `Request::token`;
- `pin_now`;
- `Shell::quoted`;
- the JSON twin of every page (`Accept: application/json`).

## 5. What reaches inside, and what would break it

There are 14 such helpers (288 lines).

| what they assume | helpers | what breaks them |
| --- | --- | --- |
| SQLite's file layout | `wal_len` ×2, `move_aside` | a change of journal mode, or a store split into other files |
| The log directory layout `logs/<world id>/<provider>/daemon.log` | `daemon_log` ×2, `diagnose::seed` (writes a log by hand) | moving or renaming logs |
| The job ledger's row shape | `persisted_queue::row` builds `JobRow` | any ledger schema change |
| The socket path shape and runtime directory | `socket_fits_under`, `sockets_under` ×2, `no_daemon_appeared` | a new socket naming or location |
| The request parameters the daemon records | `seeded::params` | a change in what the daemon records |
| The product's own Rust source | `no_ids::literals`/`sources` | a new literal syntax the hand lexer misreads |

The parameters case is the quietest risk: seeded facts would drift from real ones and nothing would fail. The source scanner is a lint that lives in a test.

## 6. What would make most of this unnecessary

1. **Make the golden the test.** A golden already holds `$ acq …`, stdin, `# holds` facts, both streams and the exit code. One runner, in the style of trycmd or snapbox, could read a transcript file, build its world from a header line (`# world: home`), run each `$ acq` line, check its facts and compare. The 34 `seat_faults` goldens, the 10 `search_json` goldens and most single-transcript tests would then have no Rust test body at all. This needs no new product feature.
2. **Worlds as data.** Move `Seeded` and the 17 hand seeders into fixture files (responses as GGG sent them, plus intent rows), written by one public writer: the store crate, or a `seeded-world` tool, which `acquisition-verbs/examples/seeded-world.rs` already half is. A variation becomes a small file or a named overlay, and the seeders' ~780 lines go.
3. **A test-support crate (an owner ruling).** One dev-only crate would replace the `#[path]` includes. It would hold the harness, the browser client, the seeded writer and the proptest config, plus one binding per binary. That folds away the adapters' copies (`exe`/`command`/`acq`/login), the `generated.rs` copies and the `#[allow(dead_code)]` scaffolding.
4. **Read pages as data, not HTML.** Every page has a JSON twin. Most HTML scans in `web.rs` check that a link or form exists and what it carries. If pages wrote those as data the JSON names, or the tests used one HTML parser as a dev-dependency, about 25 scanners and four form readers would become one.
5. **A typed send journal, and a fixed instant**, as in section 4. The journal reader and three normaliser rules go.
6. **Retire the paste emulation where the JSON already pins it.** Offers carry `argv` beside the printed line (`offered_line` checks they agree). The seven run-as-printed helpers and six command scrapers could shrink to one reader of the text's printed commands, checked against the offers.

## 7. What was read

- **Read whole:** the client's `tests/harness/` (`mod.rs`, `seeded.rs`, `browser.rs`, `diff.rs`, `journey.rs`, `temp.rs`); the CLI's `harness/mod.rs`, `harness/submitted.rs` and `main.rs`; `client/src/tests/generated.rs`.
- **Read in full but not whole files:** every helper in the CSV with its doc comment; the module docs of `browser.rs`, `web.rs`, `contract.rs`, `no_ids.rs` and `persisted_queue.rs`; `contract.rs`'s `Raw`.
- **Sampled:** test bodies around the helpers' call sites; the MCP and desktop adapters (their function lists and includes); the golden directory listing and sizes.
- **Not opened:** the golden files' contents, test bodies beyond the call sites, `browser.rs`'s JavaScript constants beyond their names, and the `IntentValue` test types in `price_json`, `saved_json` and `seat_faults`.
