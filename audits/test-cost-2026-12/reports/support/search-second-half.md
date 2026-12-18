# Search crate tests, second half: what the support code is

## 1. In five lines

- About 6,000 lines beside the tests in 30 files, almost all written inside each test file for that file alone.
- A quarter of it (about 1,600 lines) is **hand-built stashes**: about 35 functions that each list a tab, fetch it, and type item bodies as JSON.
- A small kit of **ask, view, count and follow a route** is written again in nearly every file: about 50 copies of 6 jobs.
- The rest is real test content: **generators and oracles** for the property tests, **loaders and checkers** for the trade-site captures, and two big **case tables** written as Rust.
- Nearly all of it uses only the crate's public answer, a JSON request in and JSON out. One file (`kept.rs`) reaches inside.

## 2. The anatomy

Lines by role. Functions come from the 253 rows; the rest (types, constants, tables) was counted by hand.

| role | functions | lines in functions | plus non-function | about |
| --- | ---: | ---: | ---: | ---: |
| world-builder | 75 | 2,105 | ~15 (`Newer`) | 2,120 |
| checker | 31 | 1,074 | – | 1,075 |
| model (generators, second statements) | 43 | 778 | ~120 (`Op`, vocab lists, `Expect`) | 900 |
| case-table | 8 | 136 | ~630 (`SPECS`, `CONSTRUCTS`, structs for data files) | 770 |
| reader | 56 | 520 | – | 520 |
| driver | 40 | 434 | – | 435 |
| plumbing | 0 | 0 | – | 0 |
| imports, consts, `include_str!` | – | – | ~250 | 250 |

There is almost no plumbing: the crate's `tests/common/` already holds the store, the load and the one answer door.

The ten largest pieces:

1. **`properties.rs` `SPECS`** (346 lines, a const): 44 property fields, each with a body that shows it, its value worked by hand, and a body that leaves it unread. It is test cases written as Rust closures.
2. **`pseudo.rs` `reading_stash`** (158): a hand-worked stash for the readings of totals.
3. **`generated_explain.rs` `check_one`** (157): the whole explain property. It checks that each forced node is the query with that node replaced.
4. **`kept.rs` `apply`** (145): plays one generated step on a store: an ingest, a price, a spoiled kept row, or a forgotten one.
5. **`pseudo.rs` `other_stash`** (117): a hand-worked stash for the other pseudo totals.
6. **`properties.rs` `against_the_site`** (114): enters every captured trade listing and holds the build's `.q20` defences to the site's figures.
7. **`trade_translate.rs` `guard`** (107): restates the translation module's own clause/path guard, read off the report.
8. **`language.rs` `CONSTRUCTS`** (102, a const): the list of language constructs, kept in step with `language.toml`.
9. **`rows.rs` `displayed`, `pseudo.rs` `stash`, `pseudo.rs` `site_stash`** (73 each): more hand-built stashes.
10. **`percentile.rs` `lines_of`** (70) and its near-twin **`ranged.rs` `lines_of`** (62): they parse a display mini-language in the research CSVs (`explicitMods[crafted]: text ⏎ text | …`) back into GGG JSON.

## 3. What is written again and again

- **The stash builder.** `stash` appears 5 times in the slice (pseudo, rows, sockets, price, plus 4 more outside: acceptance, answer, class, counts). Counting its renamed variations (`pair_stash`, `weighed_stash`, `site_stash`, `other_stash`, `reading_stash`, `both_stash`, `parts_stash`, `seat_stash`, `world`, `priced_world`, `landing_world`, `launch`, `left`, `fire`, `arrays`, `sides`, `league`, `stash_tree`, `worked`, `one_tab` ×2, `table_store`, `specs_store`), that is **about 30 builders**. They are variations, not copies: each holds different items. The frame is identical, though: `store()`, `list_tabs`, a local `rare` closure (written 8 times), `fetch_tab(…, 20)`, return. The frame is roughly a third of each builder.
- **`asked`**: 10 copies in the slice, 15 in the crate. Four shapes: text in a fixed realm, text in a named realm, a JSON request, or a JSON request with intent. Same job each time.
- **`view` / `viewed`**: 7 copies. Each builds `{"query":{"text"},"view"}` and answers it. They differ only in whether a refusal panics or is returned.
- **`counts`**: 7 copies of `["matched","failed","lacked","undecided"].map(|k| term[k]["count"])`. Five are identical. `properties` takes the answer instead of the term, and `seat_faults` finds the term by path and returns a tuple.
- **Following a count's route**: `follow` ×5, `members` ×3, `routes_partition` ×2, `counts_of`, `route_ids`, `check_routes`, which is **13 versions** of one rule: "a count's request returns exactly what it counted". Their row limits differ (100, the count, or the scope's size). `common::generated::members` already does it once.
- **Each item's sort value by id**: `sorted` ×2, `trade_dps::values`, a closure in `against_the_site`, and `properties::sort_of`. That is 5.
- **A GGG property element** (`{"name","values":[[v,0]],"displayMode"}`): `property`, `prop` and 4 closures. That is 6.
- **Writing the owner's buyout** (`set_buyout` with a parsed target, `Price{amount.parse()}`, `None`, `Provenance::via("test")`): `price.rs` `price`/`via`/`set`, `kept.rs` `priced`, `kept.rs` `apply`, and `rows.rs` `shown_items`. That is 4, plus `common::generated::fixture_intent`.
- **Captured listings into a store by league**: `trade_dps::captured`, `trade_oracle::disagreements`, `trade_translate::store_of` and `against_the_site`. That is 4.
- **Ids as a set**: `set`, `set_of`, and `id_set` ×2.
- **Copies across files**:
  - `ranged.rs` and `percentile.rs` copy `rows_of`, `viewed`, `id_set`, `sorted`, `follow`, `counts` and `asked` verbatim, and `lines_of`/`body_of`/`cases` nearly so.
  - `trade_forms::matching` = `trade_oracle::matching`.
  - `refusal::language` and `language::corpus` read the same `language.toml`.
  - `trade_translate::input` re-reads `trade_decode`'s `trade-decode.toml`.
- **Same name, different thing**:
  - `item` in `generated_rows` is a `Body` strategy, and in `panel` it derives an `Item`. Neither is `common::item`.
  - `lines` is a body in `surface_faults` and a strategy in `language` and `generated_routes`. Neither is `common::lines`.
  - `number` means three different things in `language`, `ranged` and `properties`.
  - `kind_of` in `language` reads an error kind. In `ranged` and `percentile` it is a table of causes.
  - `refused` means three different things.
  - `percentile::worked` shadows `common::worked`.
  - `row` in `properties`, `trade_catalogue` and `trade_stats::one` is one pattern: TOML text for a loader's refusal test.

**What this slice makes for itself that `tests/common/` already offers:**

- `generated_routes.rs` carries its own `anchors` (the first six of `common::generated::anchors`, verbatim), `fixture` (a near-copy), `run`, `route_ids` (≈ `members`), and string generators `group`/`query`/`body`/`lines` that parallel the typed ones. That is about 250 lines.
- `rows.rs::ids_in_order` is `common::in_order` exactly.
- `seat_faults::plain` is `common::item` without a rarity.
- `membership::ring` and `unread::ring` are variations of `common::ring`.
- `units_of` repeats the private `common::units`.

## 4. What the tests lean on that the product does not provide

- **No request builder.** Every `asked`/`view`/`query`/`explain`/`all_view` writes `serde_json::from_value(json!({"query":{"text":…},"view":…})).unwrap()`. A `Request::text(..).view(..)` or `.membership(..)` would remove about 25 helpers.
- **No typed reading of an answer's counts.** Tests index JSON by string to get the four counts, a count's route, a row's `shows`, and a counts table's buckets. A method like `term.counts()` / `count.route()` on `Answer`, used by the tests through its JSON form, would retire `counts`, `bucket`, `shape`, `shows` and `read_by`.
- **No price from text.** `Price { amount: "12.5".parse(), currency: "chaos".into() }` plus `set_buyout(…, None, &Provenance::via("test"))` is written 5 times. Something like `Buyout::parse("12.5 chaos")` and a one-call write would do.
- **No `Facts` default.** `panel.rs::facts` fills 13 fields by hand to call `derive`.
- **The research tables store display text, not bodies.** `ranged.rs` and `percentile.rs` spend about 330 lines (`lines_of` ×2, `properties_of`, `marks_of`, `body_of` ×2, `kind_of` ×2) re-parsing a human display format back into GGG JSON, and mapping the table's cause wording to the answer's reason kind. If the research scripts wrote a `body` JSON column and a `reason_kind` column, these would go.
- **`ranged.rs::total_named`** re-derives a mapping from site pseudo id to total name that `src/totals.rs` already names.

## 5. What reaches inside, and what would break it

Twelve helpers, 253 lines, all in `kept.rs`:

- `split`, `read` and `counted` read `Corpus::load_split` and `derived_fresh`, and the `Split` counters (`rows_read`, `locations_derived`, `holdings_asked/carried/repriced`).
- `kept_rows` and `apply` read and write the store's kept file directly (`kept_each`, `keep`, `forget_kept`) and spoil its rows byte by byte.
- `placed_of`, `by_id`, `at_tab`, `price_text`, `price_from` and `shared` read `ItemRef` internals (`place().made()`, `is`).

These break if:

- the kept file's slot or key layout changes;
- a `Split` counter is renamed or regrouped (a pure timing or accounting change);
- placement is restructured.

The file says it is the kept form's oracle, so some of this is its subject. The counters, though, pin a mechanism (how many rows were read), not a boundary.

Two softer reaches:

- `panel.rs` compiles `acquisition-client/tests/harness/diff.rs` through `#[path]` and reads the daemon's `src/mock-items.json`. That couples three crates' test trees.
- Eight files `include_str!` research data under `search/` (the captures, bodies, expected CSVs). A moved research file breaks the build of every search test, since they are one binary.

## 6. What would make most of this unnecessary

1. **A world file instead of builder functions** (about 1,600 lines → data). One fixture format would carry:
   - tabs, characters and items;
   - mods in a short line syntax;
   - intent rows such as `buyout = "12.5 chaos"`;
   - the hand-worked counts as comments beside the items.

   `common` would load it in one function. The ~30 builders lose their frame, and their doc comments move with the data. The ranged/percentile research CSVs should emit bodies in the same format, which retires their parsers.
2. **Make route-following automatic, not hand-written.** `common::answered` already holds every answer to a fresh re-read. It could also:
   - follow every count's route;
   - check the route returns what it counted;
   - check that a term's four routes partition the scope (surface invariant 4).

   Then the 13 follow/members/partition versions collapse into one reader ("the ids at this route"), and invariant 4 is checked on every answer any test asks for, not only where a file remembered to.
3. **One small kit in `common`**: `asked(store, realm, text)`, `view`, `counts`, `members`, `sorted_by(field)`, `one_tab(items)`, `rare(id, base, more)`, `property(name, value, mode)`, `matching`, `golden`. Together with a product request builder, this retires about 60 local helpers.
4. **Retire `generated_routes.rs`'s private copies** in favour of `common::generated`, or fold its property into `generated_cross_checks`. Its own doc says it checks consistency only.
5. **Move the case tables out of Rust.** `properties.rs` `SPECS` (346 lines) is 44 rows of (field, body that shows it, value, body that leaves it unread), which is a TOML table. `language.rs` `CONSTRUCTS` should be derived from `language.toml` rather than listed twice and checked against it.
6. **Question the second statements.** `trade_translate::guard` (107 lines) restates the module's own check, and `generated_explain` `paths`/`replaced` restate `tree.rs`'s path rule. Both are deliberate independent oracles. If the owner accepts the product's own checks plus the hand-worked fixtures, these are the largest single deletions with a clear holder (C154).

## 7. What was read whole, sampled, and not opened

- **Read whole:** every helper function's body in all 30 files except those listed below; `tests/common/mod.rs` lines 1–620 and the generated fixture, `members` and `run` in `common/generated.rs`.
- **Sampled:**
  - `properties.rs` `SPECS` (head and tail);
  - `language.rs` `CONSTRUCTS` and its vocabulary constants;
  - `pseudo.rs` `site_stash`, `other_stash` and `reading_stash` (head and doc);
  - `properties.rs` `against_the_site` (whole, but its tests not followed);
  - the test bodies, read only where needed to see how a helper is used.
- **Not opened:**
  - most test functions;
  - `trade_translate.rs` lines 340–505 and 580–880;
  - `tabs.rs` lines 85–495;
  - the TOML and CSV data files themselves;
  - `common/generated.rs` beyond the parts named above.
