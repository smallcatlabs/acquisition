# Support code in the pacing, plan and store tests

## 1. What it is

- About 7,760 lines over three crates, and each crate's support is a different kind of thing.
- **Pacing (2,930 lines): the support is the test.** A model of GGG's rate-limit server, a seeded simulation of the daemon's choke point, and an exhaustive search over interlock event orderings. Each test is a few lines that call into them. This is the C33 spec ("tables and a simulation"), written as code.
- **Plan (2,915 lines): scenes and second opinions.** Hand-built pricing snapshots, a 277-line case table for the trade site's rule, proptest generators with the test's own reading of "due", and a whole older copy of the listing resolver kept as a reference.
- **Store (1,910 lines): mostly not support at all.** 549 lines are test bodies that a macro runs over two file types. The rest is small builders that record fake GGG responses, plus readers that go straight to SQL.
- Across all three, the most repeated thing is building GGG facts by hand. The product gives no typed way to say "an account with this tab holding these items".

## 2. Anatomy

Lines by role. Functions are counted from the rows. Types, `impl` blocks, constants and nested `mod`s were read and assigned to a role by hand, so those figures are approximate.

| role | pacing | plan | store | all | share |
|---|---|---|---|---|---|
| model | 2,010 | 1,740 | 320 | 4,070 | 52% |
| world-builder | 210 | 705 | 390 | 1,305 | 17% |
| other (test bodies) | 20 | 0 | 550 | 570 | 7% |
| case-table | 195 | 300 | 0 | 495 | 6% |
| driver | 230 | 40 | 160 | 430 | 6% |
| reader | 150 | 140 | 130 | 420 | 5% |
| plumbing | 90 | 5 | 265 | 360 | 5% |
| checker | 35 | 0 | 65 | 100 | 1% |

The ten largest pieces:

1. **pacing `sim/mod.rs`, the `Sim` (~900).** A discrete-event simulation of the daemon's choke point driving the limiter (and the interlock) against the server model. It has its own seeded RNG, and its five checkers (spacing, one send a lane, refused, headers, unfinished) are built into it. Stands in for: the daemon's `Lanes::step` and ladder, and GGG.
2. **plan `listing_before.rs` (832).** The listing `resolve` as it read before `Frame`, copied verbatim with every helper it needs, plus a generator. A property holds old and new to one report. Its own doc says "Retired once nothing is asked of the reference."
3. **pacing `search.rs`, the `Search` engine (~680).** A breadth-first search over every ordering of sends, fates and time jumps in small worlds. It uses a 128-bit visited set with its own hasher and judges the interlock's rules at each state. Stands in for: a model checker.
4. **plan `unit/tests/lib.rs`, `mod generated` (~670).** Proptest generators of refresh snapshots, the test's own reading of what is due, and a fake GGG (`World::answer`) that answers a plan's actions so the plan→fetch→plan loop closes.
5. **pacing `model/` (~480).** GGG's server-side rate limiting written from the ground-truth claims (N5–N62), with eleven readings stated, and `observed()`, the observed policies as a table. Stands in for: GGG.
6. **store `annotations.rs`: test bodies (549) and the `Door` adapter (~185).** A trait restating the API of `Annotations` and `User` so that each property runs over both files.
7. **plan `site.rs` `cases` (277).** Every row of the trade site's visibility rule, with its cases, facts and expected answer. Test content written as Rust literals.
8. **store `digest.rs` (~470).** The test's own SHA-256 digest of item rows read through `SELECT *`, an older build's insert and update in raw SQL, and an ingest-operation generator.
9. **pacing `timeline.rs` (200).** Scripted runs drawn as ASCII timelines and compared with goldens. It has its own `golden()`.
10. **plan `listing.rs`/`shop.rs` `snapshot()` scenes (112 + 127)** and their field-by-field builders of `TabSnapshot`, `ItemSnapshot`, `AnnotationRow` and `CharacterSnapshot` (~130 more).

## 3. What is written again and again

- **"Record a GGG response into a `FactsWriter`"** is the slice's most repeated helper.
  - Login profile: 3 copies (plan `lib.rs store`, store `snapshot.rs store`, `corpus.rs profile`).
  - Stash list: 3 (`list`, `list_tabs`, digest `listing`). Stash fetch: 3 (`fetch`, `fetch_tab`, digest `fetch`).
  - Character list and character fetch: 3 each in the slice, and a 4th each in `acquisition-search/tests/common/mod.rs`.
  - The item body `item(id)`: 5 copies.
  - Beyond the named helpers, the test files call `.record(` directly about 220 times (147 in store `lib.rs` alone). Each call spells out an `Endpoint`, a request JSON, a status, a body JSON and a time.
- **Snapshot literals.**
  - `tab`, `item`, `row`, `character` and `exact` are written twice, in `listing.rs` and `shop.rs`, with different defaults.
  - `ItemSnapshot` is written a third time in `acquisition-cli/src/price_cmd.rs`.
  - `place` and `located` are the same reader.
- **Sync-policy JSON:** three builders in plan `lib.rs` (`all_policy_value`, `ids_policy_value`, `v3_policy_value`), and the generator writes a fourth inline.
- **Price values:**
  - game_side `price` and price `exact` build the same `Price`.
  - `note`/`tab` in `game_side.rs` and `note`/`name` in `site.rs` read text the same way.
- **Small twins:**
  - `file_hash` ×2 (store), `via_test` ×2 (plan, store), the re-exec-as-child helper ×2 (store `lib.rs`).
  - `account()` ×2 and a header reader ×2 (pacing).
  - `golden()`: pacing, cli harness and search `panel.rs`.
  - The real-scale fixture reader ×2 (plan, and `acquisition-cli/src/real_scale_fixture.rs`).
- **One larger twin:** pacing's server model and the daemon's `mockggg.rs` `MockPolicy` are two statements of how GGG's server limits requests.

## 4. What the tests lean on that the product does not provide

- **No typed way to seed facts.** `FactsWriter::record` takes raw endpoint, request and body JSON, so every crate's tests invent their own account, tab and character builders.
- **No constructors or defaults on the store's read types.** `TabSnapshot`, `ItemSnapshot`, `AnnotationRow`, `CharacterSnapshot` and `LocationRow` are 8–18-field literals each time.
- **No typed sync-policy builder.** Policies are hand-written JSON at `version: 3`.
- **No shared trait over the intent files.** `Annotations` and `User` answer one API, but tests had to write a 185-line `Door` trait to run a property over both.
- **Process knobs read once from the environment** (`ACQ_STORE_WAIT`, `ACQ_NOW`). Two helpers re-run a test as a child process to set them. A parameter, or nextest's process-per-test, would do.
- **No typed "busy" error.** `refused_as_busy` walks an `anyhow` chain for a SQLite code.
- **Smaller gaps:**
  - pacing: a `Policy` can only be built by parsing header strings (`report`).
  - plan: `RenderOptions` has no default (`opts`).

## 5. What reaches inside

36 of 199 helpers reach inside. All are in plan and store, which are in-crate unit tests. Pacing reaches nothing: its model reads no line of the crate, and everything goes through the public API.

- **plan `listing_before.rs`** names the private `TabKind`, `index_rows` and `speaks`. Renaming listing internals breaks it, and it exists only to compare old and new.
- **store `digest.rs`, `lib.rs` and `snapshot.rs`** read and write tables by SQL:
  - `digests`, `table_rows`, `envelope_of`, `replaced_of`, `older_write`, `read_items_extracting`.
  - A column rename or table split breaks them. For the digest that is the point: a new column is meant to fail there.
- **store `annotations.rs`** stages damage with `UPDATE annotations SET value='{nope'`, and three test bodies check rows by SQL.
- **store `index.rs`** pushes into the private `entries` vector, because no function writes a pre-id row.
- **store `jobs.rs`** writes a schema-v1 ledger as an inline SQL script.

## 6. What would make most of this unnecessary

1. **A facts-world builder in the store,** behind a test-support feature, writing through `record`: account → league → tab(items) → character(items), with item bodies that have defaults. It would replace the profile, list, fetch and character builders here, the twins in search and cli, and most of the ~220 raw `record` calls. Add `Default`/constructors on the snapshot types, a typed `SyncPolicy` builder and `Price::parse`, and roughly 1,000 lines of world-builder and inline setup across this slice goes.
2. **Retire the second copies of old behaviour.** `listing_before.rs` (832), `read_items_extracting` (49) and the older-build writer (`older_write` plus its SQL, ~80) exist to prove that a rewrite changed nothing. Once a release has shipped the new shape, the gate can drop them under C154 ("retired X; held by" the property tests and goldens that remain).
3. **Scenes and case tables as data.** The `site.rs` cases, the `listing.rs`/`shop.rs` scenes and pacing's `observed()` policies are data. As one file each (JSON or TOML) read by one runner, they would leave the compiled code. They would also sit beside the ground-truth claims and captures they cite: `observed()` could be read from the same table as `network-ground-truth.md`.
4. **Pacing: keep the machinery, merge the models.** The sim, search and server model are the spec, not overhead. The test functions are thin because the property lives there. The gain is in having one server model:
   - The daemon's `mockggg` limiter and pacing's `model` state GGG twice. One should become the other: the mock serving the model's answers, or the model moved to a crate both link.
   - The ~2,000 lines are themselves held only by `model/tests.rs` (17 tests) and seed goals. Say so as a known risk.
5. **A product trait for the intent file API** would delete the `Door` adapter. Then the 549 lines of `api_table` test bodies are plain tests and stop looking like support.
6. **Pass the process knobs as parameters** (store wait, now) instead of reading the environment once. That deletes the two re-exec helpers, and the C137 "child process" shape with them.

## 7. What was read

- **Read whole:**
  - pacing `interlock.rs` support, `model/mod.rs` types and header, `model/world.rs`, `model/tests.rs` helpers, `sim/seeds.rs` support, `timeline.rs` support.
  - plan `listing.rs`/`shop.rs` builders, `site.rs` helpers, `price_notes_fixture.rs`, `real_scale_fixture.rs`, `pricing.rs` `priced`.
  - store `annotations.rs` `Door` and macro, `annotations_kinds.rs`, `corpus.rs`, `coverage.rs`, `index.rs`, `jobs.rs` helpers, `digest.rs` top half and generator, the `lib.rs` helpers.
- **Sampled:**
  - pacing `sim/mod.rs` (doc, types, readers, `run_seed`; the `Sim` method bodies only by signature), `search.rs` (doc, hasher, `search`, the test; the engine's methods by signature), `generate.rs` (head).
  - plan `lib.rs` `mod generated` (most of it), `listing_before.rs` (doc, first 250 lines, generator head), the nested `real_scale`, `container` and `properties` mods (by signature).
  - store `snapshot.rs` helpers, `derived.rs`, `world.rs` `with_mode`.
- **Not opened:**
  - pacing `model/mod.rs` `Server` method bodies, `listing_before.rs` lines 250–700, the `site.rs` case rows past the first.
  - store `fact_address.rs`, `age.rs`, `bound.rs` beyond `of`, `events_order.rs`.
- Line counts for non-function pieces are estimates from where each block starts and ends.
