# Support code in mcp, verbs, desktop, window, protocol and loopback tests

## The short answer

Three large pieces take over a quarter of this slice: one 519-line function that builds every verb's document, a 432-line table that lists where each time field's words sit, and a 446-line list of ten scripted player tasks. They feed two checks: "every time has its words" and "what a reader pays at each door". Both could be made structural or turned into data. The rest is ordinary support. About half of it is fine where it is. The other half is the same few jobs done by hand in many files: writing a logged-in account to disk, building a ledger row, running `acq --json`, checking a refusal's kind, writing a window "act" as hand-formatted JSON, and, in the desktop's browser test, six pairs of functions that read one thing off the page and the same thing out of `POST /ask`. Most of that repetition exists because the product has no constructor or typed reader for the thing, not because the tests are careless.

## 1. What it is, in five lines

- **Worlds** written to disk (1,340 lines): accounts, stash listings, job ledgers, seeded stores. Most of these stand in for "what a login and a refresh leave behind".
- **Readers** (946 lines in functions) that dig values out of JSON answers, page DOM or CLI text so a test can compare them.
- **Case tables** written as Rust (about 1,300 lines counting the `INVENTORY` and `FACTS_TABLE` constants): tasks, samples and expected words.
- **Drivers and two stdio/HTTP clients** (about 970 lines): the MCP JSON-RPC client, the desktop's HTTP client and the browser steps.
- **Models** (about 700 lines): a simulated reader at each door, a shell-word splitter, the server's respelling rule and its list of payload keys, written again.

## 2. Anatomy

Lines by role: function lines come from the 288 rows. The non-function lines (about 1,790 of the 6,786) are estimated by reading them.

| role | in functions | + types/consts | about |
| --- | ---: | ---: | ---: |
| world-builder | 1,340 (66 fns) | ~40 | 1,380 |
| case-table | 792 (12) | ~510 (`INVENTORY` 432, `FACTS_TABLE` 74) | 1,300 |
| driver | 553 (50) | ~420 (`Mcp` client, `Desktop`, `Opened`, window `World`) | 970 |
| reader | 946 (78) | ~10 | 950 |
| model | 407 (18) | ~300 (counted tasks' `Reader`, `PERSONS`/`DATA`/`PAYLOAD`, two `Plain` spellings) | 700 |
| checker | 475 (25) | — | 475 |
| plumbing | 368 (37) | ~150 (`Update`, scratch types, JS selector consts) | 520 |
| other | 112 (2) | ~360 (imports, module lines, small consts) | 470 |

Fates by function lines: keep 2,076, product-could-provide 1,325, shared-kit 842, data-file 532, inline 218. Twins: 89 functions (1,264 lines) have a twin in the slice, and 32 (423 lines) have one outside it.

The ten largest pieces:

1. `verbs/tests/documents.rs` `populated` (519): drives every verb over a world with timed facts so the C163 walk has every document. It stands in for "the set of documents a verb returns".
2. `mcp/tests/counted_tasks.rs` `tasks` (446): ten player tasks, each with its asks, wanted facts and a CLI script and an MCP script. It is test content written as code.
3. `verbs/tests/documents.rs` `INVENTORY` (432, a const): for every document, where each time field's words sit. It restates the documents' shape by hand.
4. `counted_tasks.rs` `Reader` and its types (~300): a simulated agent that may only use words it has been sent, and counts calls and bytes. It is a model of an agent reading.
5. `mcp/tests/harness/mod.rs` `Mcp` (~165): a newline JSON-RPC client over `acq-mcp`'s stdio.
6. `protocol/tests/wire.rs` `responses` (116): one typed sample per `Response` variant. This is the right place for it.
7. `desktop/tests/launch.rs` `Opened` with `stand_in`/`staying` (~140): fake browser scripts and a launcher.
8. `verbs/tests/daemon.rs` `FACTS_TABLE` and its enums (~74): the expected answers per store file state.
9. `desktop/tests/harness/mod.rs` `world_with` (66): the seeded world plus a 1,200-item tab and a cards tab, made by mutating the seeded table's responses.
10. `desktop/tests/window.rs` `tabs_in_reach` (63): a pointer-reach probe in page JavaScript. It is a real layout check.

## 3. What is written again and again

- **An account on disk "as a login leaves it"** (`Index::record_login` plus a `Profile` response) is written by hand in 6 places: `ggg_door.rs` `seed_ggg_account`, `tool_refusals.rs` `seed` and `seed_two`, `documents.rs` `login`/`profiled`/`legacy_user_facts`, and inline in `daemon.rs`. Ten CLI test files do it as well. The shared `Seeded` builder already exists, and these files skip it.
- **A stash listing or stash body recorded** through `FactsWriter::record`: `search_tools.rs` `record`, `tool_refusals.rs` `two_items` and `seed_two`, `documents.rs` `listing` and `three_leagues`, `forty_one_tabs`. Three more places (desktop `world_with` twice, window `world_with`) push `seeded::Response` values into `Seeded::owner()` by hand.
- **Six drawn/answered pairs** in `desktop/tests/window.rs` (~250 lines): `in_view`/`answered`, `card_drawn`/`card_answered`, `section_drawn`/`section_answered`, `heads_drawn`/`heads_answered`, `tabs_drawn`/`tabs_answered`, and `listed`/`found`. Each `_answered` reshapes `POST /ask` JSON into the shape the page draws. Two of them rebuild the page's own text (the ▲/▼ marks, `key* name [count]`). The window crate's tests read the same parts again, typed (`heads`, `section`, `tabs`).
- **Ledger rows**: three 16-field literals (`JobRow` in `persisted_queue.rs` and `daemon.rs`, `PersistedJob` in `documents.rs`), plus `JobInfo` by hand in `status_of` and in `wire.rs` `job`.
- **`acq --json` parsed** in 5 places (`pricing_tools` `cli`, `search_tools` `cli`, `persisted_queue` `json_of`, `saved_tools` `printed`, and the client harness's `sole_json`). The sibling-`acq` runner exists in both the desktop and MCP harnesses.
- **"A refusal of this kind"** is checked in 4 places: `saved_tools` `refused`, `tool_refusals` `refusal`, `Seat::refusal`, and desktop `update.rs` `refused`.
- **Window acts written as JSON strings** in 8 helpers: `list.rs` `acts`/`add`/`remove`/`then`, `stats.rs` `edit`, desktop `on` and its closure in `served.rs`, and window `world.rs` `on_shown`. `then` splices JSON text with string operations.
- **Golden compare-or-rewrite** is written 4 times (`wire.rs` `check`, `counted_tasks`, `mcp_reference`, verbs `daemon.rs`), each reading `ACQ_UPDATE_FIXTURES` itself.
- **Smaller ones**: `translated` is identical in `fold.rs` and `stats.rs`. The `own-installations` directory is built twice (verbs `installed`, desktop `installed`). Shell word-splitting is written twice in `counted_tasks.rs`, plus `shell_words` in the CLI harness. Verbs has two hand-made `Plain` spellings and two `Scratch` and `frontend` builders (`documents.rs`, and `daemon.rs` `mod kept`). The world-walk `files_under` is written three times across crates.

**On top of the client crate's shared harness:**

- The **desktop harness** adds its `exe`, a world with a long tab, a `Desktop` HTTP client (`get`/`post`/`ask`/`find`), a sibling-`acq` runner, a daemon, `logged_in`, and `printed_posix` (which twins the CLI harness's `printed`).
- The **MCP harness** adds its `exe`, `spawn`, the same daemon and `acq` wrappers, `login_as_mock`, `finish_job` (job polling), `run_to_exit`, the `Mcp` client, and the C143 checks (`c143_a_text_speaks_no_frontend`, `spoken_otherwise`).
- Desktop and MCP repeat each other in about five small functions (exe, command, daemon, sibling `acq`, mock login), roughly 50 lines in all.
- **verbs** `daemon.rs` uses the harness's in-process half. `documents.rs` uses no harness at all: it builds a tempdir and a `Frontend` by hand.
- **window** uses only `seeded.rs`, **protocol** only `diff.rs`, and **loopback** none: its `ask` is an async copy of the harness's `raw_at`.

## 4. What the tests lean on that the product does not provide

- **No constructor or `Default`** for `JobRow`, `PersistedJob`, `JobInfo`, `Frontend` (built field by field, "no environment read"), `saved::Set` (`rename`, `trade_create`), or window acts and addresses (`standard()` is a hand-written address string).
- **No typed reading of answers in the page**: the browser test reshapes JSON to match DOM text because the page does not expose the document it drew.
- **No list of keys in the server's output**: the MCP harness restates the server's payload keys (`PAYLOAD`, `DATA`) and its rule for respelling them. `prose_of` and `spoken_under` would break silently if a payload key were added.
- **Time and ids vary by run**: `masked` (minted ids), `timeless` and `unaged` (ages), `pathless` (scratch paths), and `steady` (key stripping). A fixed clock exists (`ACQ_NOW`). There is no fixed-id mint knob at the process boundary.
- **Parsing text the product built from typed values**: `counted_tasks` `depth`/`section`/`cli_offers` parse the CLI's human layout, `variants_of` parses serde's error text to list enum variants, and `request_name`/`response_name`/`outcome_name` restate serde tags by hand.
- **Generators that live in tests**: `mcp_reference.rs` `render` is the generator of `MCP-REFERENCE.md`.

## 5. What reaches inside, and what would break it

18 functions (213 lines) name something no user meets:

- **The daemon's job ledger row** (`row` twice, `ledger`, `parent_failed`): a ledger column change breaks three files.
- **`Frontend` built field by field** and **`AccountRow::of` over a fake `/stores` index** (`documents.rs` `frontend`, `row`): a new field breaks them.
- **`accounts.json` edited directly** (`without_id`) and **a saved search's stored row** (`saved_value`): a store format change breaks them.
- **The page's internal JavaScript** (`in_view` calls `Drawer.view()`/`Drawer.holds`, and three helpers read globals the test injects): renaming `Drawer` breaks the list checks.
- **The window's address JSON** (`standard`) and **the shape of an `Act::On`** (`on`): an address format change breaks every window test.
- **The planner's error type built directly** (`missing`), and **the server's payload key list** (`spoken_under`).

## 6. What would make most of this unnecessary

1. **Make "every time has its words" a type, not a walk.** A serialised time type that always writes `x_at` together with `x_at_age` (or refuses to serialise without words) holds C163 at compile time. That retires `populated` (519), `INVENTORY` (432), `bare_times`, `at`/`at_taken`/`matches`, `said`, `names_a_time` and `is_sibling`: about 1,100 lines, a sixth of the slice.
2. **Let the page say what it drew.** If the page kept the document it last drew (a `data-` attribute or a read-only getter) in the same shape as `POST /ask`, one generic "the page drew the answer" check replaces the six drawn/answered pairs and the model functions inside them. The browser test would then check only what only a browser shows: layout, reach, keys and focus.
3. **One way to make a world, and require it.** Extend the shared `Seeded` with `with_tab(items)`, `login_only(name)`, `accounts(n)` and `ledger(rows)`, and give `JobRow`/`PersistedJob`/`JobInfo`/`Set`/`Frontend` sample constructors in their own crates. That removes roughly 25 hand-written world builders.
4. **Typed acts.** Make the window's `Act` serialisable with constructors (`Act::edit`, `Act::add_column`, `State::standard(league)`), and let `World::after` take `Vec<Act>`. That removes about 10 string-JSON helpers and the `OWN` list.
5. **Turn the counted tasks into data.** Each task's asks, wanted facts and calls become rows in a file that the existing reader runs. The 446-line `tasks` and `life_90` become text a person can edit, while the `Reader` model stays.
6. **One golden helper in `diff.rs`** (compare or rewrite under the variable), so the four hand-rolled ones go. Put reference generation behind a product flag or a tool, not a test.
7. **Deterministic modes at the process boundary**: a fixed id mint and a fixed path root, so the scrubbers (`masked`, `pathless`, `timeless`, `unaged`) go.

## 7. What was read

- **Read whole:** the desktop harness, `launch.rs`, `served.rs` and `update.rs` helpers; the MCP harness; `persisted_queue.rs`; `ggg_door.rs` setup; `tool_refusals.rs`, `pricing_tools.rs`, `saved_tools.rs` and `search_tools.rs` helpers; `wire.rs` helpers; window `world.rs`; every helper in `fold.rs`, `list.rs`, `stats.rs` and window `update.rs`.
- **Every listed helper read; file sampled:** desktop `window.rs` (all helpers and constants, few tests); `counted_tasks.rs` (all helpers, `Reader` skimmed, `tasks` read at its first and last task); verbs `documents.rs` (all helpers, `populated` at its start and end, `INVENTORY` at its head); verbs `daemon.rs` (all top-level helpers; the nested `mod kept` helpers only listed by name).
- **Not opened:** most test bodies; `journey.rs`, `daemon_status.rs` past its head, `provider_default.rs`, window `kept.rs` past its head, `line_endings.rs` past its head. The client harness itself was only listed by function name.
