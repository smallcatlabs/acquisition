# Read surface of a held item — acquisition-search (main @ 2821b3760)

Paths are `crates/acquisition-search/src/`. Test modules excluded.
EVAL = per item in scope (matching, sort keys, counts, carried/resolved
values, zero-answer suggestions, undecided reasons). RENDER = rows printed,
`show`, panel, words. LOAD = derive/corpus build/price join/kept codec.

"How" for EVAL:
- **rx** = `TextTest` regex (case-insensitive; `:` substring, `=` anchored whole, `~` user regex) — `bind.rs:1454-1477`, `bind.rs:618`. Needs characters.
- **eqw** = ASCII-case-insensitive equality with a query- or table-fixed word. An id would do.
- **key** = exact lookup / equality / hash key. An id would do.
- **num** = numeric compare / arithmetic.
- **parse** = characters parsed at eval time (could be done once at load).
- **pres** = presence only / bool.
- **msg** = formatted into a reason string on an open path.

## Item / Facts

| Field | EVAL (how) | RENDER | LOAD | Example |
|---|---|---|---|---|
| `Facts.id` | key (`id:`; sort tie; reason example) | row id | corpus order, socket names | eval.rs:862, answer.rs:3062, corpus.rs:2465 |
| `Facts.realm` | key (total/defence table availability) | — | class/category tables, Place | pseudo.rs:580, pseudo.rs:1164, category.rs:903 |
| `Facts.league` / `location_kind` / `location_id` / `container` / `socketed_in` | — (EVAL reads `Place`) | — | Place build, price join | price.rs:651, price.rs:910 |
| `Facts.first_seen`, `last_seen`, `*_age` | — | show | kept | show.rs:351-353 |
| `Facts.removed_at` | — (membership filtered at load) | row `removed_at` | membership, price join | corpus.rs:1917, price.rs:796, answer.rs:3499 |
| `Facts.removed_at_age` | — | show | — | show.rs:353 |
| `Item.name` | rx (`name:`, `text:` via displayed); sort `name` (lowercased compare, via `label`) | row, panel | holder name, kept | eval.rs:449, derive.rs:761, answer.rs:2670/3974 |
| `Item.typeline` | rx (`typeline:`, displayed); sort `name` | row | holder name | eval.rs:450, answer.rs:3974 |
| `Item.base` | rx (`base:`, displayed); key (defence table `bases(name)`); parse (`tier_of` suffix ` (Tier N)`); sort `base` (lowercased) | row | class + category table lookup | eval.rs:451, pseudo.rs:1204, properties.rs:1104/1111, answer.rs:2676, category.rs:906 |
| `Item.rarity` | eqw (closed set) | row | — | eval.rs:453 |
| `Item.frame` | eqw (closed set) | words | item-level row, class (invitation), price join | eval.rs:454, class.rs:540, price.rs |
| `Item.ilvl` | num | show | item_level row | eval.rs:507 |
| `Item.item_level` (row text) | rx, only through `Item::displayed` | panel | derived from ilvl | derive.rs:771, panel.rs:220 |
| `Item.stack` | num, pres | — | price join (`stack_of`) | eval.rs:509, price.rs:300 |
| `Item.reqlevel` | num | show | from requirements | eval.rs:508 |
| `Item.note` | rx (`note:`) | panel, show | kept | eval.rs:452 |
| `Item.descr` | — | — | class/category (`captured`, bestiary line) | class.rs:163 |
| `Item.texts` | — | panel | — | panel.rs:224 |
| `Item.monster_level` | — | panel | — | panel.rs:219 |
| `Item.unidentified_tier` | — | panel | — | panel.rs:326 |
| `Item.icon` | — | row (when asked) | kept | answer.rs:3497 |
| `Item.flags` | eqw (`is:`), eq (`searing`/`tangled`/`synthesised` marks) | words | — | eval.rs:875, pseudo.rs:1095 |
| `Item.properties` | iterate (see Property) | show, panel | — | properties.rs:860, derive.rs:768 |
| `Item.requirements` | iterate (property fields with array `requirements`) | show | requires/reqlevel | properties.rs:858, show.rs:255 |
| `Item.requires` (row text) | rx, only through `Item::displayed` | panel | derived | derive.rs:775, panel.rs:221 |
| `Item.lines` | iterate | show, panel | — | eval.rs:616, eval.rs:688 |
| `Item.sockets` | pres + iterate (see Socket) | layout text | — | eval.rs:527, sockets.rs:273 |
| `Item.cell` | — | — | copied to `Place.cell` | corpus.rs:666/674 |
| `Item.unread` | iterate, filter by `part` (many sites) | show | — | eval.rs:310-435, properties.rs:819 |

## Line / Row / Numbers

| Field | EVAL (how) | RENDER | LOAD | Example |
|---|---|---|---|---|
| `Line.source` | key: set membership (`source:`); `== "explicit"/"implicit"/"crucible"` (percentile side); counts by source; `Part::Lines` admits | evidence, panel | — | group.rs:655, pseudo.rs:1329, counts.rs:1183 |
| `Line.flags` | eqw (`is:` inside line()) ; counts tally | evidence | — | group.rs:666, counts.rs:1187 |
| `Line.flags_unread` | pres | — | — | group.rs:668 |
| `Line.flags_unknown` | eqw | — | — | group.rs:670 |
| `Line.template` | rx (`template:`/`=`/`~`, quoted `"T"` via `names()`); key (defence table `line(template)`, `drops_quality`); parse (`template::slots` counts `#` and `# to #` on every slot read); counts vocabulary key (folded); carried/resolved values; zero-answer suggestions | show (trade translate), words | — | group.rs:653, derive.rs:1291, pseudo.rs:1306, properties.rs:1061, counts.rs:1130/1163, answer.rs:4440 |
| `Line.numbers` | num (via `Numbers`); direct in percentile | — | — | derive.rs:1265, pseudo.rs:1298 |
| `Line.text` | rx only through `Item::displayed` (`text:`); msg in percentile reasons | evidence (`line_evidence`), panel, words | — | derive.rs:779, pseudo.rs:1377, pseudo.rs:1426, eval.rs:1044 |
| `Line.rows` | iterate; empty test decides whole-vs-rows path | — | — | group.rs:576/594, pseudo.rs:1297 |
| `Row.template` | rx (quoted names), key (defence table), parse (slots), counts | words | — | group.rs:594, derive.rs:1257, pseudo.rs:1302, counts.rs:1165 |
| `Row.numbers` | num | — | — | derive.rs:1241, pseudo.rs:1302 |
| `Row.first` | key (`NumberAt` dedupe of one number read twice) | — | — | derive.rs:1242/1321 |

## Property / Piece

| Field | EVAL (how) | RENDER | LOAD | Example |
|---|---|---|---|---|
| `Property.array` | key (== "properties"/"requirements") ; `Part::Properties` in msg | evidence part | — | properties.rs:851, properties.rs:886 |
| `Property.name` | eqw with table names (`Armour`, `Quality`, `Physical Damage`…) ; msg | show | `reqlevel` | properties.rs:851/886, pseudo.rs:960 |
| `Property.values` | parse: digits, `a/b`, `lo-hi` ranges, marks (`(Max)`), unit and `+` stripped, every read ; eqw (`select` word) ; msg | show | — | properties.rs:928-990, properties.rs:891, pseudo.rs:989 |
| `Property.text` | rx only through `Item::displayed` | evidence (`Evidence::Shown`) | — | derive.rs:770, eval.rs:1309, pseudo.rs:727 |
| `Property.pieces` | — | show | builds `text` | show.rs:202 |
| `Property.divided` | — | panel | — | panel.rs:260 |
| `Piece.text`, `Piece.value` | — | show | `joined` | show.rs:202-262 |

## Socket / Unread

| Field | EVAL (how) | RENDER | LOAD | Example |
|---|---|---|---|---|
| `Socket.group` | key (grouping into links) | layout | — | sockets.rs:282 |
| `Socket.colour` | key (== letter `R`/`G`/`B`/`W`/`A`/`DV`) | layout | — | sockets.rs:313 |
| `Socket.colour_unread` | pres | layout `?` | — | sockets.rs:315 |
| `Socket.kind` | — | layout text only | — | sockets.rs:487 |
| `Unread.part` | key (filters per thing; ~40 sites) | reason text | — | eval.rs:377, class.rs:197 |
| `Unread.problem` | undecided items only: sort key for reasons and cloned into `Reason` per distinct reason | reasons | — | eval.rs:1212, eval.rs:1724, answer.rs:3057 |
| `Unread.line` | key (== occurrence index) | — | — | eval.rs:1513, pseudo.rs:1371 |
| `Unread.name` | eqw (property name the unread may be) | — | — | properties.rs:821 |
| `Unread.socket` | — | serialized only | — | (no reader) |

## Place / Held

| Field | EVAL (how) | RENDER | LOAD | Example |
|---|---|---|---|---|
| `Place.realm` | key (counts by realm, scope coordinate) | words | order | counts.rs:583/600, answer.rs:2594 |
| `Place.league` | rx (`league:`); key (counts, places, sort `place`) | words | — | eval.rs:458, places.rs:852, answer.rs:2688 |
| `Place.kind` | key (== "stash"/"character") | words | — | eval.rs:394/460/473 |
| `Place.id` | key (`id:`, places, counts tab) | words | order | eval.rs:863, places.rs:894 |
| `Place.name` | rx (`tab:`, `character:`); sort `place` (lowercased text, via `words::place_parts`) | words | — | eval.rs:460-473, words.rs:165 |
| `Place.tab_type` | rx (`tab.type:` is `Kind::Text`) | — | price join | eval.rs:466 |
| `Place.parent` (`Named.id`, `.name`) | key (`id:`), rx (`tab:` matches parent name), counts | words | — | eval.rs:464/864, counts.rs:578 |
| `Place.container` | rx (`container:`) | words | — | eval.rs:459 |
| `Place.socketed_in` | — | words | named at load | words.rs:144, corpus.rs:2478 |
| `Place.cell` | — | words | corpus order | words.rs:141, corpus.rs:2461 |
| `Place.fetched_at` | num (sort `fetched`); answer span | words | — | answer.rs:2708, answer.rs:2613 |
| `Place.fetched_at_age` | — | words | — | words.rs:111 |
| `Place.public`, `remove_only` | pres (`tab.public`, `tab.remove_only` closed true/false) | — | price join | eval.rs:468-469 |
| `Held.class` (`Classed`) | eqw (`names()`, `candidates()`) | show | class table | eval.rs:455/791, counts.rs:540 |
| `Held.category` (`Category`) | bitset ops (`asked`, `listed`, `undecided`) | show | category tables | eval.rs:780, pseudo.rs:628 |
| `Held.price` (`Priced`/`PriceOf`) | num (`amount`, `lot`), eqw (`currency`), key (`side`), `rank()` for sort, `amount_unread`/`lot_unread` | `kind`, `text`, `from`, `why` only in evidence/words | price join | eval.rs:472-514, answer.rs:2713 |
| `Held.site` (`Sited`) | enum word | row | price join | eval.rs:471 |
| `Held.note` (raw), `note_unread` | — | show | price join, kept | price.rs:800 |
