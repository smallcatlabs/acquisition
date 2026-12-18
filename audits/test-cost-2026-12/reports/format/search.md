# What a world file and a case file must say: the search crate

**Conclusion.** The search crate's hand-built worlds are already almost all GGG-level: an
ordered list of GET responses (five endpoints, every status 200), each with a time, plus the
owner's buyouts. One format covers roughly nine in ten of the ~120 worlds: an ordered response
list, item shorthand, raw GGG keys passed through, `extends`, and an intent layer. Cases are
harder. About six in ten hand-world tests become rows as they stand (ids, four counts, JSON
pointer = value, refusal kind). Four in five needs the runner to follow every count's route on
every answer, plus a "same answer as this other query" row. Trial on `acceptance.rs`.

## 1. Census

- **Size.** 491 `#[test]` plus ~33 proptest bodies. 42 named world builders: 39 hand-built, 3
  table-driven (category's, `percentile::table_store`, `properties::specs_store`). ~80 more
  worlds inline in tests (133 `store()` calls, ~40 in builders, 18 in `seat_faults.rs`). Reuse
  by call sites: `stash` (8 functions) 99, `common::worked` 64, `membership::left` 14,
  `rows::displayed` 11, `orders`/`scoped_world`/`unread_stash` 5–7 each.
- **Account:** always one, Profile `{uuid:"u-1", name:"A"}`. **Realms:** pc everywhere; poe2,
  xbox or sony in 17 files. **Leagues:** Standard, with Hardcore and lower-case `standard` in
  `scoped_world` and a league-less character in `orders`.
- **Tabs:** PremiumStash by default; MapStash with sub-pages in 10 files; Folder 4;
  `metadata.public` 5. Never fetched: worked, acceptance, scoped_world, `tabs::league` (39).
  Dropped or re-fetched with fewer items: orders, left, `shown_items`, kept.
- **Characters:** 10 files. **Items:** ~400 by hand (~310 via `item`/`ring`/`rare`/`plain`);
  research tables add 1,322 + 1,118 + 7,764, generators thousands. Keys set: explicitMods 202, implicitMods 58, properties 37, note 21, sockets 20, stackSize
  14, requirements 13, enchantMods 12, corrupted 12, descrText 11, crucibleMods 10, marks ~20,
  influences 8, ~15 others under 6. Mods are strings or `{description, flags}`. Boilerplate
  (`common::item` and ~8 twins): `identified`, `ilvl:84`, `x/y:0`, `typeLine = baseType`,
  `frameTypeId = rarity`. 15 files set malformed values on purpose (`implicitMods:"unreadable"`,
  `frameTypeId:7`, a number note): any JSON value must be sayable at any key, and a default
  removable (`orders` drops `baseType`).
- **Prices:** ~21 notes in bodies and tab names like `~price 3 chaos`; owner buyouts via
  `set_buyout` in 5 files, ~33 sites (exact, negotiable, skip, no_price; item, tab or character
  target); one newer-version intent row (`price::Newer`). No saved searches, no sync policy.
- **Times:** literals (listed 10, fetched 20/30); "now" a per-file constant (`tabs::NOW`,
  `WORKERS_NOW`); no clock. **Absent:** job ledger, logins, keyring.
- **Damage**, only `kept.rs`: spoiled kept rows, `forget_kept`, file stores (24 sites), digests.
- **Examples:** `common/mod.rs::worked_from` (3 tabs, 7 rings, one never fetched), `::orders`
  (notes, map pages, a removed tab, a character), `answer.rs::scoped_world` (a folder, two
  leagues, two realms, a character).

## 2. How worlds vary

Mostly fresh and small (3–14 items, 1–4 tabs), local to a file and reused by its tests; only
`worked` and `orders` cross files. 23 tests take a shared world plus a change (`worked()` plus a
character per realm; `stash()` plus two tabs, a re-fetch and a buyout); about 22 ask, record
more, then ask again. Every change is "append responses" or "add a buyout": the format needs
`extends` and ordered times, not an overlay language. Steps become two worlds, one extending
the other.

## 3. What is computed, not stated

- **Loops:** under 10 sites (`tabs::league` 39 tabs, `counts.rs` 12+12, `kept.rs` 60); short
  even written out. Ids are literal outside them.
- **Product constants:** c188 (`class::table().game()`), `properties::number`, about 3 sites:
  stay Rust. **Random:** `common/generated.rs` (3,029 lines) and the `kept` proptest stay Rust.
- **Research text parsed back into bodies:** `percentile.rs`, `ranged.rs`, ~330 lines, two
  dialects (` // ` against ` ⏎ `).

## 4. Questions and answers

- **Questions:** query text ~70% (~570 sites); JSON request ~20% (~150: counts, sort, explain,
  trade, scope); `show` 63, `describe` 67, `Tabs::of`, routes read back, storeless `derive`.
- **Answers:** JSON fragments are the bulk (~1,750 `json!` in asserts); id lists ~260, four
  term counts ~265, refusals ~160, "contains" ~110, route members; one golden.
- **Rows as they stand:** ids, counts by path, pointer = value, refusal kind, `contains`. That
  is most of `acceptance`, `seat_faults`, `class`, `sockets`, `counts`, `price` and `unread`.
- **Not rows:** two answers compared (spellings equal, workers against one); loops over every
  term; typed `show` matches; sort scalars in hundred-thousandths; route following (written 13
  times), which belongs in the runner for every answer.

## 5. `category.rs` with `expected-answers.csv`

**Good:** written before the build by `search/category/scripts/expected.py` (self-tested by
`tools/trade-check.sh`); `rests_on` carries rulings and `source` the evidence; one `body_of`
makes the world; faults are collected with row, base, realm and "the table says X, the build Y",
the first 40 printed.

**Bad:** row id is position (`r{n:03}`), so one inserted row renames the rest (percentile's case
names are better); one test for 1,322 rows; a failure is a sentence, not a field diff; evidence
columns (`site_*`, `agrees_*`) sit unmarked beside asserted ones; cause wording is mapped by
hand tables (`gap_of`, `kind_of` ×2) that panic on a new cause; the questions are fixed in the
runner; nothing above one item can be said (no tabs, prices, times or pairs).

Three such runners (category, ranged, percentile) each parse their own way. `tests/language.toml`
(named, hand-written `[[case]]` rows, coverage checked both ways) is the better model for cases.

## 6. One statement, two uses?

Mostly yes: every hand world is GET Profile, Stashes, Stash (with `sub`), Characters or
Character, all 200. What breaks it: (1) **order and time** — a world is a conversation (a tab
re-fetched with fewer items in `left`, a tab dropped and brought back in `orders`), while
`mock-items.json` is one snapshot, so the mock serves only the last state, and `at` is the
store's time; (2) **the owner's intent** (buyouts, a newer-version row); (3) **damage**. The
second layer is `[intent]` buyout rows; damage stays Rust in `kept.rs`.

## 7. Proposal

**World:** one TOML per world, written by one loader in `tests/common` through `record` and the
annotations API: `[[get]]` responses in order, each with endpoint fields and `at`; item
shorthand filling `common::item`'s defaults, any other key raw GGG JSON, `drop = [...]` to remove
a default; tabs as `"id Name"` or objects; `extends`; `[[intent.buyout]]` rows.

**Case:** `[[case]]` with `name`, `world`, `realm`, `ask` or `request`, and `rests_on`. Then any
of `ids` / `ids_in_order`, `counts`, `routes`, `at = {pointer = value}`, `contains`,
`refused = kind`, `same_as`. A failure prints the name, the file line, the pointer, and expected
against got. The runner follows every route.

`worked` (r3 and r4 are like r1; `lr` is `+65% to Fire Resistance`, written out in the real
file):
```toml
[[get]]
stashes = { realm = "pc", league = "Standard" }
at = 10
tabs = ["t1 Rings", "t2 Dump", "t3 Never"]
[[get]]
stash = { realm = "pc", league = "Standard", id = "t1" }
at = 20
items = [ { id = "r1", base = "Two-Stone Ring", rarity = "Rare", explicitMods = ["+95 to maximum Life", "lr"] },
  { id = "r2", base = "Two-Stone Ring", rarity = "Rare", implicitMods = ["+20 to maximum Life"], explicitMods = ["+75 to maximum Life", "+60% to Fire Resistance"] } ]
[[get]]
stash = { realm = "pc", league = "Standard", id = "t2" }
at = 30
items = [ { id = "r5", base = "Mystery Ring", rarity = "Rare", explicitMods = ["+95 to maximum Life", "lr"] },
  { id = "r6", base = "Two-Stone Ring", rarity = "Rare", implicitMods = "unreadable", explicitMods = ["+95 to maximum Life", "lr"] },
  { id = "r7", base = "Two-Stone Ring", rarity = "Rare", explicitMods = ["lr"] } ]
```

Cases from `answer.rs::c100_the_worked_example_…` and `acceptance.rs::oq1_…`:
```toml
[[case]]
name = "the worked example, whole"
world = "worked"
realm = "pc"
rests_on = "C100; C93"
ask = 'league=Standard class=Rings rarity=rare line("# to maximum Life" arg1>=90) pseudo.total_res>=60'
ids = ["r1"]
counts = { "1" = [6,0,0,1], "2" = [6,1,0,0], "3" = [5,1,1,0], "4" = [5,1,0,1] }
routes = { "/terms/3/failed" = ["r2"], "/terms/3/lacked" = ["r7"], "/total/undecided" = ["r5","r6"] }
at = { "/scope/items" = 7, "/total/undecided_reasons/0/unread" = "the class: base not in the table" }
[[case]]
name = "OQ1 a rare ring for resistances or attributes"
world = "acceptance"
realm = "pc"
ask = 'class:ring rarity=rare (line(template:resistance) or line(template:strength))'
same_as = 'base:ring rarity=rare (line(template:resistance) or line(template:strength))'
ids = ["ring_frac", "ring_res", "ring_str"]
at = { "/scope/items" = 12, "/terms/0/matched/count" = 6 }
```

**Stays Rust:** generators and proptests, `kept.rs` damage and counters, storeless
`panel`/`derive`, the `trade_*` capture checks (already data-driven), worlds built from product
constants, and typed `show` checks. The research CSVs stay, but their scripts should also emit a
body JSON column and a reason-kind column, which retires about 330 lines of parsing.

**Trial: `acceptance.rs`** (16 tests, 1,246 lines, two worlds, hand-worked counts). It has
failed if more than a quarter of its assertions need Rust; if the files exceed about 60% of the
Rust they replace; if a failure does not name the case and show a pointer diff; if the world
needs more than raw GGG keys carry; or if a retired assertion has no row holding it (C154).

## 8. What I read

Whole: `common/mod.rs` 1–400 and 600–835; the runners in `category.rs`, `percentile.rs`,
`ranged.rs`; `properties.rs` `Spec`/`specs_store`; `moved_world.rs`; builders `acceptance::stash`,
`seat_stash`, `tabs::league`, `scoped_world`, `left`, `kept::world`, `one_priced`, `shown_items`;
both earlier reports. Sampled: acceptance OQ1/OQ2, answer c100/c188/`three_tabs`, counts c100,
`reading_stash`, `price::Newer`, kept ops, heads of `language.toml`, `trade-oracle.toml` and the
CSVs, `mock-items.json`; greps (counts approximate). Not opened: most test bodies, `generated.rs`
beyond `fixture`, `trade_*`, and `explain`/`next`/`offers`/`sockets`/`unread`/`class` beyond
helper names.
