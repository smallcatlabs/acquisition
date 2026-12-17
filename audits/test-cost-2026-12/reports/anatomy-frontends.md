# Test anatomy: search and the frontends (cli, mcp, verbs, window, desktop, loopback)

Read-only static analysis at HEAD of `main` (2026-12-16). Nothing was built or run. All counts come from grep, wc or small python scripts over the tree. Where a number comes from a heuristic, the text says so.

## 0. Headline numbers

| crate | src lines | tests/ lines (.rs) | test fns in tests/ | in src | test binaries |
|---|---|---|---|---|---|
| acquisition-search | 52,588 | 44,740 (+3.5k TOML/JSON corpora) | 491 | 65 | 1 (`main`) |
| acquisition-cli | 26,713 | 34,965 (+82 golden files, 9.9k lines, 1.16 MB) | 307 | 63 | 3 |
| acquisition-mcp | 3,104 | 8,773 | 95 | 9 | 2 |
| acquisition-verbs | 12,130 | 10,631 | 121 | 29 | 2 (implicit) |
| acquisition-window | 6,074 | 3,783 | 45 | 27 | 1 |
| acquisition-desktop | 993 | 4,673 | 40 | 3 | 1 |
| acquisition-loopback | 330 | 211 | 3 | 0 | 1 |

Growth: test lines in these six crates (`.rs` plus goldens/corpora) went 38.3k at 2026-10-15 → 83.8k at 2026-11-15 → 115.6k at 2026-12-15. That is about 3× in two months.

Comment share: source runs 19–31% comments and tests 11–16%. The bulk is code, not prose.

Already done well (keep it):
- Test binaries are consolidated: one `main` per crate, set by C122.
- Reference tables live in data files compiled in with `include_str!` (`crates/acquisition-search/reference/*.toml`), so `src` is not bulked out by tables.
- The search language has a hand-written corpus (`tests/language.toml`, 1,044 lines) and a round trip over it (`tests/language.rs:192,227`).
- There are proptest metamorphic properties, e.g. `generated_equivalence.rs:342` `invariant_7_a_rewrite_that_changes_no_meaning_changes_no_answer`, with generators in `tests/common/generated.rs` (3,029 lines).
- A model-based state-machine proptest exists (`kept.rs:1524`, with a regressions file).
- A differential oracle runs against captured trade-site answers (`trade_oracle.rs` with `trade-oracle.toml`, reading `search/pseudo-stats/data/bodies.json`).
- The window crate makes illegal states unrepresentable: in `acquisition-window/src/document.rs:15`, "A refused form draws no rows, by its type" (`Body::{Drawn,Refused,…}`).
- The desktop browser tests are differential: the page is compared with what `POST /ask` answers (`acquisition-desktop/tests/window.rs:1-9`).

The suite already holds many of the ideas in the owner's notes. The problems are where they are *not* used and where presentation is pinned many times over.

## 1. Census / taxonomy

### 1.1 Process tests (spawn a built binary)

There is one shared harness, `crates/acquisition-client/tests/harness/mod.rs` (1,294 lines), plus `browser.rs` (1,017), `seeded.rs` (667) and `journey.rs` (128). Each frontend includes it by `#[path]` and binds it to its own binary: `crates/acquisition-cli/tests/harness/mod.rs` (1,895 lines), `acquisition-mcp/tests/harness/mod.rs` (526) and `acquisition-desktop/tests/harness/mod.rs` (342).

Classification is a heuristic over each test body, matching the helpers it calls:

| crate | daemon (`acqd` + mock + scripted login) | binary only (seeded world, no daemon) | browser (headless Chromium + binary) | in-process |
|---|---|---|---|---|
| cli (307) | ~59 | ~180 | ~27 (browser.rs 17, web.rs ~10) | ~31 (`normaliser.rs`, `no_ids.rs`, `cli_reference.rs`) |
| mcp (95) | ~7 | ~85 (each spawns `acq-mcp`; many also spawn `acq` to compare) | 0 | ~3 |
| verbs (121) | ~49 (`tests/daemon.rs`: spawns the built `acqd` as a child, then `login_in_process`) | 0 | 0 | ~72 (`tests/documents.rs`) |
| desktop (40) | ~3 | ~5 | ~32 (each starts `acq-desktop` and its own browser profile) | 0 |
| search (491) | 0 | 1 | 0 | 490 |
| window (45) | 0 | 0 | 0 | 45 |

Structural cost per CLI test:
- A scratch world under a temp directory (`scratch()`, with `SCRATCH_REMOVAL` of 10 s).
- The seeded world written through `FactsWriter`.
- One or more `acq` processes; the daemon class adds an `acqd` start, a mock login over HTTP (`approve`) and a journal check at stop.

Static counts in CLI test sources: ~673 `acq(`/`offline_acq(` calls, 192 `Transcript::run` calls and 83 raw `.output()`/`.spawn()`. That is roughly **950 `acq` process launches** per full CLI run before loops, so it is a lower bound.

Why every CLI test must be a process test: **`acquisition-cli` has no `lib.rs`**. It is bin-only (`src/main.rs:92`, `async fn main` calls `run(cli)`). Integration tests cannot call anything in it. The renderers are already pure functions, e.g. `search_cmd.rs:910` `fn answer_text(a: &Answer) -> String`, `:935` `answer_head`, `:1000` `row_text`, `:1447` `describe_text`. They are unreachable from `tests/`, so tests go through a process.

The other obstacle is 200 `println!`/`eprintln!` sites across 16 CLI source files, plus `std::process::exit` in `main.rs` and `terminal.rs`. There is no injected writer.

MCP: `acq-mcp` is also bin-only. Its server is `src/server.rs` (`AcqMcp`) over rmcp. rmcp serves on any `AsyncRead + AsyncWrite`, so a `tokio::io::duplex` pair would allow in-process tests. Today the server is always spawned.

Verbs: C1 forbids any package linking the daemon, so verbs' daemon tests must spawn `acqd`. `acquisition_client::Client` (`client.rs:1071`) is hard-wired to `OwnedReadHalf`/`OwnedWriteHalf` of a Unix socket. There is no generic stream, so no in-memory protocol fake is possible.

### 1.2 Golden / fixture tests

These are **already expect tests**, and good ones:
- `golden()` at `cli/tests/harness/mod.rs:1308` compares `tests/goldens/<file>/<name>.txt`, or writes it under `ACQ_UPDATE_FIXTURES=1`.
- Every golden carries `# holds "<fact>"` lines (943 across all goldens). Each fact is checked in that command's own output, and a transcript with zero facts is refused. That guards against blind regeneration (C122).
- `tools/docs-check.sh` refuses an orphan golden.

Inventory:
- 82 golden files, 9,910 lines, 1.16 MB.
- **`goldens/web/` is 14 files and 860 KB**: `search_pages.txt` 313 KB with lines up to 11,781 characters, `saved_pages.txt` 118 KB, `answer_ways.txt` 112 KB, `grouped.txt` 75 KB, `describe.txt` 69 KB, `search_form.txt` 64 KB. These hold raw HTML `<main>` bodies, and 464 of their `holds` lines are raw-markup fragments, e.g. `search_pages.txt`: `# holds "<input type=\"hidden\" name=\"group.disabled\" value=\"true\"><label><input type=\"checkbox\" …"`.
- seat_faults has 34 goldens and search_json has 10.
- MCP has 1 golden (`counted_tasks.txt`, 167 lines). Search has 1 (`panel/mock_items.txt`).

Weakness: each `holds` fact is a string literal in the `.rs` file too. So a wording change still edits the source, a literal in the test and the regenerated golden (section 3.2).

### 1.3 Table / corpus tests (search)

What the 44.7k lines of search tests are:
- **Corpora as data (good)**: `language.toml` 1,044, `trade-translate.toml` 1,934 ("every expected text worked by hand from the row's lands"), `trade-oracle.toml` 494 (expected disagreements against captured site answers), `trade-decode.toml` 46 and `shell-words.json` 31. That is about 3.5k lines, outside the test binary.
- **Generated properties**: `generated_*.rs`, 6 files with 8 `proptest!` blocks, plus `common/generated.rs`. Cases come from `config(local, full)`: 64 locally and 256 under `ACQ_CASES=full`, on a fresh seed per run (`common/generated.rs:1260-1290`).
- **Hand-worked example tests** are the bulk: `rows.rs` 2,860, `answer.rs` 2,753, `pseudo.rs` 2,619, `seat_faults.rs` 2,229, `kept.rs` 1,553, `counts.rs` 1,548, `ranged.rs` 1,515, `category.rs` 1,497, `trade_translate.rs` 1,492, `percentile.rs` 1,451 and `properties.rs` 1,376.
- Rough line roles across search tests (regex heuristic): assertion statements 32%, fixture or seed construction 8%, other 60%. "Other" is helpers, item bodies and setup glue. `json!` literals are numerous (2,383) but small; only one is 20 lines or more. So **the bulk is assertion logic and setup code, not data**.
- `assert_eq!` count: search 3,251, cli 1,573, mcp 418, verbs 536.

### 1.4 Browser tests

- `acq web`: `cli/tests/browser.rs` (2,114 lines, 17 tests) and parts of `web.rs`.
- Desktop: `tests/window.rs` (3,333 lines, 29 tests), plus `launch.rs` and `update.rs`.
- Each test starts its own headless browser (`harness/browser.rs:949 start_browser`, with `Page::blank` on a fresh profile).
- Desktop pages are held to `/ask` answers: differential, and they hold no rule of their own.

### 1.5 Property tests

- proptest is a dev-dependency of search, plan, store, client and daemon.
- In scope: 8 `proptest!` blocks in search's `generated_*` and one model-based block in `kept.rs:1524`.
- **None in cli, mcp, verbs, window or desktop.**

## 2. Why the big ones are big

| file | lines | tests | bulk is |
|---|---|---|---|
| `cli/tests/web.rs` | 8,822 | 55 | HTTP-driving `acq web` pages, page goldens (`every_search_page_is_a_wording_golden` spans ~784 lines), literal button and label words |
| `cli/tests/seat_faults.rs` | 5,182 | 71 | one finding per test, each seeding a world and spawning `acq`, then 1–5 literal lines (e.g. the `terms …` line) |
| `verbs/tests/documents.rs` | 6,618 | 72 | in-process documents; path walkers (`at()`), key order, receipts |
| `verbs/tests/daemon.rs` | 4,013 | 49 | real `acqd` + login per test; raw SQLite reads of daemon files (9 sites) |
| `cli/tests/search_json.rs` | 3,547 | 34 | `acq search` processes; JSON plus text goldens; the search answer re-pinned through the process |
| `cli/tests/price_json.rs` | 2,967 | 26 | same shape for pricing; "every printed command runs as printed" |
| `search/tests/rows.rs`, `answer.rs`, `pseudo.rs` | 2.6–2.9k each | — | hand-worked field-by-field JSON assertions. `answer.rs:42-182` `c100_the_worked_example_whole…` is ~140 lines of `assert_eq!(a["scope"]["oldest_fetch_location"]["kind"], …)` |
| `mcp/tests/counted_tasks.rs`, `search_tools.rs`, `pricing_tools.rs` | 1.4–1.7k each | — | spawn `acq-mcp`, often `acq` too, compare documents (`assert_spoken_as`, 19 sites) |

Test-span median and p90 in lines: search 53/126, cli 76/183, desktop 81/187 (spans include helpers in between).

**Is search `src` tables?** No. The 11 reference tables are data files under `reference/` and are compiled in with `include_str!`. The 52.6k source lines are 39k code and 11k comments, mostly logic:
- `answer.rs` 5,712, `corpus.rs` 3,559, `trade/translate.rs` 3,183, `corpus/form.rs` 2,917, `pseudo.rs` 2,265, `eval.rs` 2,052, `parse.rs` 1,890.

What compiles slowly (inferred from structure; another agent has the measured timings):
1. **One 45k-line test crate per crate.** C122 consolidated 72 binaries to cut linking. Now an edit to any one search test file recompiles a ~37k-code-line test crate, and CLI's `main` has 31 modules and ~29k code lines. The trade-off has swung from link-bound to rebuild-bound for the edit-one-test loop. Splitting by area into 3–5 binaries, or making tests smaller (sections 5a and 5b), is the lever.
2. **`build.rs` of search** digests whole source files of search, plan, store and protocol into `ACQ_SEARCH_BUILD` (`crates/acquisition-search/build.rs`). A comment-only edit in any of them changes the build name. That is mostly harmless, because the crate rebuilds anyway. Search's 24 `#[cfg(test)]` modules in `src/` (unlike store and plan, which moved theirs to `unit/tests/`) mean a unit-test edit in search changes the digest too.
3. ~2,383 + 852 + 729 small `json!` invocations. serde_json's `json!` is a recursive tt-muncher, so expansion cost scales with use count. This is moderate, not dominant (my estimate).
4. CLI tests spawn about 950 `acq` processes plus ~60 daemons and ~27 browsers, so runtime is process-bound, not CPU-bound in Rust.

**Could data move out of the binary?**
- The worked-example assertions (search `answer.rs`, `rows.rs`, `counts.rs`) could become **snapshot files**: request in, normalised answer out. That removes thousands of lines of `assert_eq!` code from the compiled crate.
- The CLI text renderers' cases could become a `cases.toml` of {world, argv} → golden. They are already goldens; the Rust glue around each could shrink to one table-driven runner.

## 3. Design lock-in, concretely

### 3.1 Twelve tests and the refactor that breaks them

| # | test | behaviour-preserving change that breaks it |
|---|---|---|
| 1 | `search/tests/answer.rs:42` `c100_the_worked_example_whole_counts_as_printed_there` | Regrouping `scope.oldest_fetch`/`oldest_fetch_location` under `scope.fetch.{oldest,newest}`, or renaming `undecided_reasons` → `undecided.reasons`. About 30 path assertions in one test. Across all tests, `["rows"]` is indexed 447× in 49 files (search 278, cli 112, mcp 38, desktop 13, verbs 6); `["total"]` 415× in 46 files; `["terms"]` 212× in 27; `never_fetched` 92× in 19 files across 5 crates. |
| 2 | same test, `:129` | Rewording `ClassGap::NotInTable`'s text (`src/class.rs:729`). The string `"the class: base not in the table"` is a literal in **14 places in 9 test files** plus 20 lines in 4 goldens, against 2 source sites. |
| 3 | `cli/tests/seat_faults.rs` `the_terms_block_says_it_is_never_over_the_matches` | Changing the column padding of `terms   each term…`, or rewording it. It asserts one exact line from a spawned process. |
| 4 | `cli/tests/seat_faults.rs` `a_row_sorted_by_a_value_no_field_names_says_which_value` | Rewording `--help` ("A sum spans every source the line has"). That text is already held by `CLI-REFERENCE.md`'s generated golden, so this is a second pin (C153 says one golden per wording). 22 `--help` literal sites across cli and mcp tests. |
| 5 | `cli/tests/web.rs` (14 sites) + `goldens/web/*` (38 lines in 6 files) | Renaming the button "Save this search". The source has 1 site. "Fetch the league list" is 3 source sites, 8 in `web.rs` and 64 golden lines in 8 files. |
| 6 | `goldens/web/search_pages.txt` `# holds "<input type=\"hidden\" name=\"group.disabled\" …>"` | Reordering HTML attributes, renaming a CSS class or wrapping a label. Raw markup is pinned in 464 `holds` lines. |
| 7 | `verbs/tests/documents.rs` `a_receipt_keeps_its_documents_key_order_and_its_undo_after_it` | Reordering fields of the receipt struct. It pins serde derive order by `text.find("\"scope\":")`. |
| 8 | `cli/tests/world.rs:373` `UPDATE jobs SET priority = 256 WHERE id = 7`; `search/tests/kept.rs:1100` `UPDATE items SET json = ?1` | Any schema change: renaming a table or column, or normalising `items.json`. About 30 `rusqlite::Connection::open` sites across cli, mcp, verbs, search and window tests pin the SQLite schema, which C48 declares internal. |
| 9 | `desktop/tests/window.rs:16-18` (`getElementById('list')`, `[data-input="name"]`) | Renaming a DOM id or data attribute in `draw.js`. 32 browser tests depend on these selectors. |
| 10 | `mcp/tests/pricing_tools.rs` `each_pricing_read_is_the_document_the_cli_prints` | Moving `acq-mcp` so the CLI is not beside it, or changing the CLI's `--json` envelope. It needs both binaries built and spawned. |
| 11 | `cli/tests/search_json.rs` (`step_9c3_…`, `oq6_…`, `first_seat_…`; 35 tests named by step, seat or query id) | Nothing behavioural breaks them. The names point at history, against AGENTS.md's "never point at … a step, a seat". 704 tests carry a `cNNN_` ruling prefix, which couples test names to the registry (fine while rulings are stable). |
| 12 | `search/tests/language.toml` and `generated_equivalence.rs` | **Robust.** They survive renames and restructuring, because they speak query text in and answers compared with answers. This is the model to copy. |

### 3.2 Wording share and edit fan-out

Tests that contain at least one literal of 4 or more words found **verbatim in some `src/` file**. This is a lower bound, because `format!`-built sentences are missed:

| crate | share of tests | literals |
|---|---|---|
| search | 18% | 163 |
| cli | 30% | 233 |
| mcp | 23% | 37 |
| verbs | 19% | 56 |
| window | 7% | — |
| desktop | 8% | — |

Counting any sentence-like literal (upper bound, which includes query texts and assertion messages): cli 75%, desktop 92%, verbs 63%, mcp 57%, search 41%.

A one-sentence wording change today touches:
- 1–3 source sites;
- **8–10 test files with literals** (examples 2 and 5);
- 4–8 golden files (regenerated, so cheap but noisy in review);
- plus audits and seat reports (history; they do not need edits).

C122's "three edits in three crates" is now often **one crate but about 10 files**: the fan-out moved inside the search crate and inside `web.rs`.

Root cause: tests cannot reference the source constant. `class.rs:121` has `pub const CLASS_HINT`, but the JSON surface carries only words, not a reason kind. The CLI tests cannot import anything from the bin-only CLI crate at all.

### 3.3 Mechanism vs boundary

This is an estimate by reading samples.
- **True mechanism-pinning: about 5–10%.** Examples: SQL pokes at the schema, key-order pins, internal module imports, and verbs' daemon-file reads.
- **Boundary-semantic: about 50%.** Counts, membership, routes, refusal kinds, metamorphic properties, journal.
- **Boundary-presentation: about 35–45%.** Exact wording, JSON paths in hand-written assertions, HTML markup, column padding.

The lock-in is not mainly mechanism coupling. It is **presentation pinned field-by-field and line-by-line at several layers**. The project already chose boundaries (AGENTS.md), but at the boundary the presentation *is* the design, and it is asserted by hand in hundreds of places rather than held once in reviewable snapshots.

### 3.4 Duplicated assurance

- **One search answer is pinned five times**:
  1. search crate, in-process: field by field;
  2. `cli/search_json.rs`: process, JSON whole plus text golden;
  3. `mcp/search_tools.rs`: process, compared with `acq --json` (`assert_spoken_as`);
  4. `cli/web.rs`: HTML goldens of the same answers (the seeded "Two-Stone Ring" world appears in 9 search_json and 6 web goldens);
  5. `desktop/window.rs`: page against `/ask`.
  Under C46 (a frontend is an adapter), layers 3–5 need only pin the adapter's own work.
- **Account-pick refusals** `not_logged_in`/`unknown_account` are asserted in daemon (9/3), verbs (9/11), cli (14/9), mcp (4/7), protocol (2/1) and desktop (1). `"conflict"`: verbs 10, cli 16, mcp 9, plan 3.
- **Help text**: generated `CLI-REFERENCE.md`/`MCP-REFERENCE.md` (golden), plus 22 `--help` literal checks.
- **`acq web` (C191: a bootstrap surface, "never reshaped")** carries about 11k test lines (`web.rs` + `browser.rs`), 860 KB of HTML goldens and about 27 browser tests. That is more than the desktop window (4.7k), which is the declared GUI direction. The suite's heaviest lock is on the surface the rulings call secondary.

## 4. Where types (or crate edges) could replace tests or greps

1. **Reason kinds as an enum on the wire.** `unread`/`hint` are strings today. Add a stable `kind` (e.g. `class_not_in_table`), serialised from `ClassGap`/`PercentileGap`. Tests assert the kind and the wording lives in one golden. This shrinks the 14+12+16 literal sites for three phrases alone, and generalises to every `undecided_reasons` and refusal text (C153's rule then holds by construction).
2. **The door grep becomes a dependency edge.** `tools/arch-check.sh:644-646` greps the frontends for `Store::open|FactsWriter|Index::load|…`. That grep exists only because cli and mcp link `acquisition-store` directly (both `[dependencies]` list it). If verbs re-exported the read types frontends need, or the store split its read-type and door halves, frontends could not name the doors at all. A desktop window that links store for `Endpoint` only is the same case. This retires the grep and C46's "pinned by grep".
3. **CLI and MCP document identity by type.** If both adapters serialise one `verbs::Document` through one `verbs::to_json`, `assert_spoken_as` (19 sites) and `each_pricing_read_is_the_document_the_cli_prints` collapse to one table test of the MCP envelope, with no `acq` spawn.
4. **Account-pick refusals as one exhaustive enum in verbs.** Frontends `match` it with no wildcard, so a new kind is a compile error in every frontend. The refusal tests stay in verbs only; the cli, mcp and desktop copies (about 40 sites) retire.
5. **HTML as a `Markup` type.** `web/page.rs` builds pages with 457 `format!` and 298 manual `esc()` calls. With a markup builder such as maud, or a newtype where interpolating `&str` always escapes, escaping holds by construction. `the_hostile_row_is_drawn_escaped_on_its_pages_and_in_its_rows` (`web.rs:8573`) becomes one smoke test.
6. **Printed commands as typed argv.** "Every printed command runs as printed" is tested by spawning shells over the printed lines (`run_argv`, `in_shell`, `offline_printed_in`). If offers carried a typed command built from the clap `Cli` struct and rendered by one quoting function, an in-process property (`Cli::try_parse_from(offer.argv())` round-trips for every offer the answer generators produce) replaces most of the shell spawns. Keep one test per shell as smoke.
7. **No id in user text, enforced at compile time.** `no_ids.rs` scans the generated references and goldens. A `Words` newtype with a `const fn` checker would fail compilation for literal texts carrying `C123`-shaped ids. The scan stays only for `format!`-built text. This is a partial win.
8. **Key order** (`a_receipt_keeps_its_documents_key_order…`). Serde's struct order is the type. Replace with a snapshot of the document, which shows order and content at once.
9. **Schema pokes behind a store test API.** Replace about 30 `rusqlite` writes in frontend tests with a store `testing` feature (`corrupt_item_body(id)`, `set_job_priority(id, n)`), or with committed corrupt-file fixtures. The schema then stays internal, as C48 says.
10. **Client generic over its stream.** Making `Client<S: AsyncRead + AsyncWrite>` (today fixed to Unix-socket halves, `client.rs:1071`) allows an in-memory fake daemon speaking the protocol. That is the seam for section 5b's verbs and CLI moves without breaking C1.

## 5. Cheaper, less brittle test forms

**(a) Expect/snapshot.** The CLI goldens already are expect tests with `holds` facts. Extend the form downward and normalise what is snapshotted:
- Search answers: a `snap(request) -> normalised pretty JSON` file per worked example, or better a *rendered human view*: a counts table with routes and members. The ~140-line `c100_worked_example` becomes about 10 lines of Rust plus one reviewable file. I estimate 30–50% of search's hand assertions (rows, answer, counts, pseudo, ranged, category, percentile) could go this way, i.e. roughly 8–12k lines of Rust. Keep the `holds`-style named facts to guard against blind regeneration.
- `acq web` HTML goldens: snapshot a **text projection** (visible text, plus form control names and values) instead of raw `<main>`. Markup changes then stop rippling. 860 KB would become about 100 KB (estimate).
- `acquisition-window`: a text rendering of `Document` (form groups, columns, rows as an ASCII table) is the "oscilloscope" view, reviewable at a glance.

**(b) Process → in-process.**
1. Add `crates/acquisition-cli/src/lib.rs` exposing `run(args, io: &mut dyn Io) -> ExitCode`, with stdout and stderr injected. Replace the 200 `println!` sites with writes to `Io`, and confine `process::exit` to `main`.
2. CLI's binary-only class (~180 tests, seeded world, `ACQ_NO_SPAWN`) can then run in-process at once. This covers seat_faults text lines, search_json, price_json, store_answers and most goldens: about 60% of CLI tests and about 700 of the ~950 process launches.
3. The daemon class (~59) needs a fake: item 10 in section 4, an in-process protocol server. Alternatively it stays as process tests.
4. Keep about 10–20 true process smoke tests: exit codes, signals, spawn, `daemon_*`, the journey.
5. MCP: serve `AcqMcp` over `tokio::io::duplex` (rmcp supports any transport). About 85 tests move; a few stay spawned (stdio framing, `run_to_exit`).
6. Verbs' `daemon.rs` (49 acqd spawns) stays process-bound until item 10, or the daemon offers a library-level simulation the verbs tests reach through the protocol (C1 forbids linking the daemon itself).

**(c) Property / metamorphic for the language.**
- Already present: round trip over generated trees (`language.rs`), rewrite equivalence (`generated_equivalence.rs`), routes (`generated_routes.rs`) and cross-checks.
- Missing and cheap to add:
  - **monotonicity**: adding an AND term never increases `matched`, adding an OR term never decreases it;
  - **partition**: for each term, matched + failed + lacked + undecided = scope (asserted by example at `answer.rs:185`, generalisable);
  - **scope restriction**: an answer over places P is a subset of the answer over P ∪ Q;
  - **idempotent canonicalisation**: `canon(canon(t)) == canon(t)`;
  - **translate∘decode**: trade JSON → text → trade JSON is stable where `fidelity = exact` (C195).
- These would let many example-count tests in `counts.rs`, `ranged.rs` and `pseudo.rs` shrink to a few worked examples.

**(d) Differential.**
- Already against captured trade-site answers (`trade_oracle.rs`). Extend it: replay *every* capture under `search/` as a corpus test whose expected disagreements are the TOML, which is the current design, rather than adding more hand-made Rust example tests.
- Against the C++ app: C110 allows reading behaviour, not transcribing it. A side-by-side harness (same stash JSON, both apps' search results compared) is legal as a black-box oracle on a developer machine, not in the gate. This is feasible but needs the C++ app runnable headless (unknown).

**(e) Desktop.**
- `acquisition-window` already is "rules + document" with 45 in-process tests.
- The desktop's 32 browser tests check that `draw.js` (722 lines) draws the document, plus focus and typing behaviours that genuinely need a browser. Recommendation:
  - move any assertion that is really a rule into window-crate snapshots;
  - keep about 8–10 browser tests for interaction (held asks, focus, reload, scroll);
  - share one browser process per test binary, with a fresh tab per test, instead of one browser per test.
- `acq web`'s 27 browser tests should be cut hardest, given C191.

## 6. Surprises

- **The heaviest-tested surface is the declared bootstrap one.** `acq web`: about 11k test lines, 860 KB goldens and about 27 browser tests (C191 says it is "never reshaped").
- **The CLI is bin-only.** Every one of ~307 integration tests must be a process test. The renderers are pure `fn(&Answer) -> String` but unreachable from tests.
- **Tests write SQL against the internal schema** (`UPDATE jobs SET priority`, `UPDATE items SET json`, ~30 `rusqlite` sites). That contradicts C48 "schema is internal".
- **Help text pinned twice**: generated references plus `help.contains(...)` literals (`seat_faults.rs`, `counted_tasks.rs` has 12 `--help` sites).
- **The `holds` facts are themselves literals in the `.rs` files**, so a reworded golden fact is still two hand edits plus a regeneration.
- **Test names carry history**: 35 `step_`/`oq`/`first_seat`/`cliNN_` names, against AGENTS.md.
- **Two copies of the property framework** (`cases`/`config`) live in search, daemon and client tests "kept as copies because … a shared test-support crate would be a new dependency edge, none ruled" (`common/generated.rs` doc). A ruled `acquisition-testkit` dev-only crate would also host the shared harness that is today `#[path]`-included into 4 crates, and is therefore compiled 4 times.
- **The shared harness is compiled into every including crate**: about 3.2k lines (`mod.rs`, `browser.rs`, `seeded.rs`), plus `#![allow(dead_code)]`.
- **`proptest-regressions/kept.txt`** exists for the one property not using `config()`. The other generated properties disable persistence, and the model-based one keeps it: an inconsistency, but harmless.
- Retirement works: 727 `retired X; held by Y` lines in history (C154). The procedure exists. What is missing is a cheaper *holder* to retire into: snapshots, properties and types.

## 7. Ranked recommendations

1. **Give `acq` and `acq-mcp` library entry points with injected IO**, and run the binary-only class in-process. This is the biggest runtime win for the least design change: about 700 process launches and about 85 MCP spawns go. Keep a ≤20-test process smoke layer.
2. **Put stable kinds beside every user-facing reason and refusal on the wire**, and assert kinds everywhere except one golden per wording. This addresses the "wording edit touches 10 files" lock-in.
3. **Convert hand-written JSON path assertion walls to reviewed snapshots** (search worked examples, verbs documents, window documents), keeping the named-fact guard. This cuts compile volume and makes design changes into one regeneration and one diff to read.
4. **Shrink `acq web`'s test mass** to match C191: text-projection goldens instead of raw HTML, and only a handful of browser smoke tests.
5. **Turn greps and duplicated checks into edges and types**: frontends stop linking the store (door grep), one verbs refusal enum matched exhaustively, one document serialiser for CLI and MCP, a `Markup` type for pages.
6. **Add the missing metamorphic laws** (monotonicity, partition, scope subset, canonical idempotence, translate round trip), then retire example tables they subsume, with C154 lines naming the property.
7. **Make the client generic over its stream and build an in-memory protocol fake.** That moves verbs' and the CLI's daemon-class tests to in-process (this is shared with the daemon-side investigation).
8. **Rule a dev-only `acquisition-testkit` crate** for the shared harness and generators, and split each 30–45k-line test crate into 3–5 area binaries so that editing one test does not recompile all of them.
