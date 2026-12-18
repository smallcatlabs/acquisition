# Search crate test support, first half: what it is

## 1. In five lines

- About 6,000 lines that are not tests. Almost half is one file: a generator that invents queries and items at random so properties can be checked over thousands of cases (`tests/common/generated.rs`).
- Next comes hand-built fixture worlds. Each one records fake GGG responses into an in-memory store, about 1,100 lines written as Rust `json!` literals.
- Then about 1,300 lines of property checkers, mostly in `generated_cross_checks.rs`: rules that two parts of an answer must agree.
- The rest is small. Around 75 short readers and drivers, many re-written file by file: "ask this text", "the four counts of a term", "follow a count's route".
- Hidden in `common/mod.rs`, every corpus a test loads is checked against a reference version in the product, then reloaded two or three times. Every answer is checked the same way.

## 2. Anatomy

Lines by role. Functions come from the 230 rows; I estimated the types, `impl` blocks and constants that the script missed (about 950 lines, almost all in `generated.rs`) and added them in:

| role | functions | + non-functions | total (approx.) |
| --- | ---: | ---: | ---: |
| world-builder | 2,143 | ~560 (the `Body` → GGG JSON writer, `Body::nth`, `LineM::rows`, the enum types) | ~2,700 |
| checker | 1,280 | — | ~1,280 |
| model | 419 | ~330 (`Body::completed`, the body rewrites, `has_holes`) | ~750 |
| reader | 506 | — | ~510 |
| driver | 344 | — | ~340 |
| case-table | 190 | ~60 (term lists such as `PSEUDO`, `SITE`, `RANGED`) | ~250 |
| plumbing | 138 | ~90 (`Lcg`, the completion `Tally`) | ~230 |

Reach: 4,808 function lines stay at the boundary; 212 reach inside, all in `common/mod.rs` plus `build_name.rs`.
Fate, by function lines: keep 3,259 · data-file 1,093 · shared-kit 429 · product-could-provide 196 · inline 43.

The ten largest pieces:

1. **`impl Body` in `generated.rs` (~650 lines, not in the list).** Turns a generated item into GGG's JSON, fills its holes ("completions"), and rewrites it: rows apart, reversed, doubled. It stands in for the GGG item body, plus a small model of "what could this unread part have been".
2. **`check` in `generated_completion.rs` (223).** The oracle for C93: whatever an answer calls decided about an item with unread parts must hold for every completion of that item.
3. **`stash` in `acceptance.rs` (147) and `counts.rs` (156).** Twelve- and fourteen-item worlds of recorded stash and character responses.
4. **`held_to_fresh` in `common/mod.rs` (129).** Holds every loaded corpus to `Corpus::derived_fresh`, the product's reference loader, and also to a second load, a reopened load, an advanced load and the kept-bytes round trip.
5. **`orders` (129) and `scoped_world` in `answer.rs` (126).** Two more hand-built worlds: prices with map pages and a vanished tab, and the places a scope can name.
6. **`a_ranged_total_is_what_its_rows_make` (114) and `agrees` (111) in `generated_cross_checks.rs`.** A computed total must equal the same thing spelled as a `sum(...)` query. `agrees` runs every cross-check on one case.
7. **`check` (99), `walk` (63) and `normalized` (60) in `generated_equivalence.rs`.** Four spellings of one query must give one answer once the parts that legitimately differ are removed.
8. **`leveling` in `acceptance.rs` (81), `plain` (78) and `alt` (72) in `generated.rs`.** One fixture world and two long lists of query terms written as code.
9. **`any_body` (68) and the rest of the body strategies in `generated.rs` (~300 together).** Random item bodies, with or without unreadable parts.
10. **`a_reading_is_what_its_totals_make` (76).** A computed count or minimum must equal its spelling in `holds(...)`.

## 3. Written again and again

- **"Ask this text, give me JSON"**: 15 private `asked` functions across the crate (5 in this slice: acceptance, category, class, depth, generated_equivalence), plus `asked_at`, `rows_of`, `view`, `counted`, `counted_by`, `explained`, `with_context` and `run`. That makes about 13 variants of one driver in this slice. They differ only in the realm, the view and whether they unwrap.
- **"Follow a count's route and check it returns what it counted"**: `members` in category.rs, counts.rs and generated.rs, plus `follow` (answer.rs), the inner `follow` in explain.rs `cell`, and `routed`/`term_members`. That is 6 copies of a check for one invariant (invariant 4).
- **"A term's four counts"**: `counts` in answer.rs, category.rs and class.rs (12 files across the crate define a `counts`), plus `term`.
- **"Buckets as (label, count)"**: `shape` in counts.rs, `buckets` in explain.rs and `bucket_name` in category.rs.
- **Item body builders**: common `item`, category's `plain`, `body` and `body_of`, and class.rs's `plain` closure. All are "a header plus these fields".
- **Fixture worlds**: 8 `stash()` functions crate-wide, 3 here, plus `one_tab` (answer.rs, percentile.rs, unread.rs). Each is a series of `list_tabs`/`fetch_tab` calls on literal JSON.
- **Small conversions**: `set` twice, `pairs`/`shaped` twice, `ids`/`id_set`/`in_order`/`placed_ids`.
- **Across crates**: `cases`/`config` (the proptest settings) are copied by design into the daemon and client crates. `list_tabs`/`fetch_tab` have twins in `acquisition-store/unit/tests/corpus.rs`. `ids` has twins in the MCP and CLI tests.

## 4. What the tests lean on that the product does not provide

- **`Answer` serializes but has no typed reading.** Every test converts it to `serde_json::Value` and digs with string keys (`a["terms"]…find(path)…["matched"]["count"]`). That is why the readers (`counts`, `term`, `bucket`, `apart`, `sort_of`, `sort_value`) exist. Accessors on the answer would remove them: a term by path, a count with its route, a bucket by value, a row's sort scalar.
- **`Request` has no builders.** Tests write requests as JSON and deserialize them (`request`, `scoped`, `request_in`, `stash_at`, `character_at`, generated `request`). `ScopePlace` is a typed struct, yet the tests build it as JSON.
- **Following a route.** The product already has `Asked::answer` (wrapped as `read_back`), but six helpers re-deserialize `count["request"]` by hand instead.
- **`Facts` has 13 fields and no constructor**, so `derive.rs` builds one by hand.
- **`counts.rs keys`** re-implements how `--count` keys split. The crate's own `count_keys` already does this, and a test in the same file calls it.
- **Recording a fake world.** The store takes one response at a time through `FactsWriter::record`. No format describes "these tabs, these items, fetched at these times", so every world is code.

## 5. What reaches inside, and what would break it

- `answered`, `read_back`, `on_workers` and `held_afresh` call `answer_afresh` and `answer_on`, product functions documented "for the tests alone". The crate's `clippy.toml` bans calling `answer` any other way, so every answer in every test is computed twice and compared.
- `held_to_fresh` and `refused_as_fresh` call `Corpus::derived_fresh`, `Reference::unlike`, `load_split_with`, `advance`, `kept::encode/decode`, `totals::cut_reads_nothing`, and the `Split` counters (`rows_read`, `locations_derived`). It also keeps a process-wide `LAST_LIVE` cache. Each loaded corpus costs three or four loads. Renaming any of these, changing the split counters, or changing the loader's caching breaks every test in the crate at once, not just the ones about loading.
- `unsettled` reads the store's per-location `items_digest`.
- `build_name.rs` pulls `build.rs` in with `#[path]` to call its private `digest_under`.
- Everything else uses only what a caller meets: text queries, request JSON, answer JSON, and `FactsWriter::record` with GGG-shaped bodies. The generators avoid the crate's own query tree on purpose so they stay independent.

## 6. What would make most of this unnecessary

1. **Make the fixture worlds data.** About 1,100 lines (`stash` ×3, `leveling`, `menagerie`, `odds`, `unread_stash`, `three_tabs`, `scoped_world`, `worked_from`, `orders`, `anchors`) are recorded responses written in Rust. One "world file" format (each a list of endpoint, body and time), read by one loader in the store crate or the daemon's mock, would replace all of them. The CLI, MCP and store tests could open the same worlds, and the hand-worked counts would sit beside the data they describe. category.rs already works this way: one CSV drives 1,322 cases.
2. **Give `Answer` a typed reading view.** Deserialize the answer into a document with `term(path)`, `count.members(corpus)` (through `Asked`), `table.bucket(v)` and `row.sort()`. That removes about 30 readers and route followers in this slice, and their twins in other crates. JSON stays pinned by the goldens.
3. **One `ask` kit in `common`**, parameterised by realm, view and limit, replacing about 13 drivers and 6 route checks.
4. **Rethink the always-on reference check.** `held_to_fresh` plus `answered` mean every hand-counted test also runs as a differential test against `derived_fresh`/`answer_afresh`. That is a property ("any load equals the reference"), and the generated tests already cover random worlds. Run it as one property over the generators and the data-file worlds, and drop it from every `load`. The tests get simpler and faster, and only one test breaks when the loader changes. Whether the tests-only reference code in the product can then shrink is a question for the owner.
5. **Move the generators' term lists to a data file.** `plain`, `alt`, `template_leaf` and the constants are the language's vocabulary. `alt` is a table of spellings paired with their meanings, which is test content. Read from TOML, the same table could feed the docs and the MCP tests.
6. **A small shared test-support crate** for `cases`/`config` (copied into three crates) and the GGG-body builders. The code says no such dependency edge has been ruled, so this needs the owner's ruling.

The cross-check and completion checkers (about 1,500 lines) are the most valuable code here and should stay. Each states a rule of the product as a property, not as a list of examples.

## 7. What was read

- **Read whole**: `common/mod.rs`, `common/generated.rs`, `generated_completion.rs` (the support part and the property head), `generated_equivalence.rs` (support), `against.rs`, `build_name.rs`, `depth.rs` (support), and the support blocks of `class.rs` and `explain.rs`.
- **Read at each helper, with enough surrounding test to see its use**: `acceptance.rs`, `answer.rs`, `category.rs`, `counts.rs`, `derive.rs`, `generated_cross_checks.rs` (`a_ranged_total…` read only in its first half).
- **Not opened**: the test bodies beyond what the helpers needed, the other half of the crate's files (except a grep for twins), and the product source (except the visibility of the test-only doors and `count_keys`).
