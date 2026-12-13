# What a held corpus costs: the corpus-bytes record

The measurement `roadmap/briefs/corpus-bytes.md` asks for, taken on
2026-12-13 at `1319fba1b` by an agent that wrote neither the example
nor the driver. One machine: the owner's MacBook Air, Apple M4 (four
performance and six efficiency cores), 32 GB, macOS 27.2.1. Every
number is a reading of `crates/acquisition-search/examples/corpus-bytes.rs`
(the system's allocator) or of `acq-mcp` (also the system's allocator;
C213, `acq` alone declares one), driven by `measure.py` beside this
file. Bytes are decimal (1 MB = 10^6 B); "an item" divides by the
corpus's items.

## The answers

- **Steady bytes an item.** Over the owner's copy (44,008 items) the
  held corpus is **7,380 B an item** of physical footprint over the
  opened store (324.8 MB), of which 6,440 B are bytes allocated in
  malloc; the synthetic worlds hold 6,359 to 7,066 B.
- **The load's and the evaluation's shares of an ask's peak.** The
  load is **97.6 to 98.5%** of a one-shot ask's peak over the owner's
  copy (332.9 MB of at most 336.5 after a kept read, 408.7 of 410.3
  where it derives), and the evaluation at most **3.7 MB (1.1%)**; at a
  million the evaluation adds at most 98.6 MB to 6,494.6 (1.5%).
- **The largest group** is `inline`, the structs' inline bytes and the
  buffers that hold them: **3,812 of the walk's 5,056 B an item (75%)**
  over the owner's copy, and a `Held`'s own 1,712-byte struct with its
  `Arc` is 1,728 of them.
- **Whether the vocabulary closes.** Only the closed words do (169
  distinct over the owner's 582,607 occurrences). The names the game
  fixes do not: **19,841 distinct, still 37% up from 20,000 to 44,008
  items.** Yet all of an item's strings are 120,553 distinct texts in
  6.0 MB against 52.3 MB held, and interning them would save 2,288 B an
  item.
- **What a million costs today.** The synthetic million holds
  **6.36 GB** of footprint after a kept read, peaks at 6.49 to 6.59 GB
  for a one-shot ask (7.71 to 7.81 GB where it derives), loads in
  1.1 s kept and 16.9 s derived, and answers warm in 49 to 576 ms. A
  program that keeps reloading it grows to **24 to 26 GB** of
  footprint. The owner-shaped million is **7.4 GB** held, bounded by
  4.4 and 11.6 GB.

## The run

From the repository's root, each step alone and in this order, with
`M="python3 -I audits/corpus-memory-2026-12/measure.py"` and
`OUT=~/.cache/acq-investigation/corpus-bytes`; each step's wall time:

```sh
$M owner owner --out $OUT      #    2.6 s
$M all owner --out $OUT        #  130 s
$M world onepass --out $OUT    #    1.2 s
$M vocab onepass --out $OUT    #    0.8 s
$M savings onepass --out $OUT  #    0.7 s
$M world 22600 --out $OUT      #    2.2 s
$M all 22600 --out $OUT        #  163 s
$M world 44000 --out $OUT      #    4.1 s
$M all 44000 --out $OUT        #  199 s
$M world 113000 --out $OUT     #   10.6 s
$M all 113000 --out $OUT       #  313 s
$M world 1000000 --out $OUT    #  147 s
# the million's `all` as its seven steps, in `all`'s order, to watch memory between them
$M phases 1000000 --out $OUT   #  408 s
$M walk 1000000 --out $OUT     #    9.6 s
$M savings 1000000 --out $OUT  #   15.5 s
$M warm 1000000 --out $OUT     #   34.7 s
$M sweep 1000000 --out $OUT    #  178 s
$M reload 1000000 --out $OUT   #  791 s
$M mcp 1000000 --out $OUT      #  543 s
```

Every step exited 0, and nothing was narrowed: the million's eight asks
ran in the phases whole. Before the first step the load average was
1.66 (its 5- and 15-minute figures, 3.8, from before this session) and
after the last 1.80; no process but the measurement's took over 6% of
a core at either reading. The system never swapped, but at the
million's reloads the measured process itself was compressed by up to
15.7 GB (below). The owner's copy is 44,008 items in 3,359 locations;
`onepass` is the trade bodies once each, 8,028 items; the numbered
worlds repeat those bodies as `tools/ask-times.py` does.

`data/` holds what the tables are cut from, counts and bytes only:
each world's checkpoints, walk, savings, sweep, reload and `acq-mcp`
curves, the two real worlds' vocabulary, and `views.tsv`, `peaks.tsv`
and `warm.tsv` across worlds.

## Decision 1: the checkpoints and the peaks

The corpus held, read at the `load` checkpoint of `phases`' held runs
(footprint and its peak by `footprint`, the zones by `vmmap
--summary`); the store and intent open is 1.9 to 2.0 MB at every
world. Load times are the median of the 18 loads of each kind in
`phases`.

| World | Items | Derived: footprint (peak), MB | Kept: footprint (peak), MB | Zones allocated, kept, MB | Load derived, ms | Load kept, ms | Kept file, B an item |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| owner | 44,008 | 318.6 (402.9) | 326.2 (326.2) | 283.7 | 840 | 90.2 | 1,380 |
| 22,600 | 22,600 | 192.1 (192.1) | 161.5 (161.5) | 138.7 | 394 | 30.9 | 1,120 |
| 44,000 | 44,000 | 358.9 (358.9) | 300.3 (300.3) | 266.3 | 776 | 54.2 | 1,116 |
| 113,000 | 113,000 | 875.6 (893.8) | 748.8 (748.8) | 680.8 | 1,883 | 127.5 | 1,124 |
| 1,000,000 | 1,000,000 | 7,578.3 (7,703.7) | 6,361.2 (6,488.0) | 6,013.0 | 16,872 | 1,099 | 1,121 |

The peaks, each one process's `ru_maxrss` at its exit, in MB. "Ask"
is the least and the most of the eight asks on 1 and on 10 workers.

| World | Open | Load derived | Ask, derived | Load kept | Ask, kept | Evaluation's most, MB (share) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| owner | 4.5 | 408.7 | 408.3–410.3 | 332.9 | 331.8–336.5 | 3.7 (1.1%) |
| 22,600 | 4.6 | 197.8 | 198.0–204.1 | 167.2 | 167.2–173.0 | 6.3 (3.1%) |
| 44,000 | 4.6 | 364.4 | 364.6–371.3 | 305.8 | 305.5–312.0 | 6.9 (1.9%) |
| 113,000 | 4.6 | 900.7 | 900.9–909.2 | 754.0 | 754.4–763.9 | 9.9 (1.3%) |
| 1,000,000 | 4.6 | 7,713.8 | 7,713.9–7,805.7 | 6,494.6 | 6,494.6–6,593.2 | 98.6 (1.5%) |

How a peak divides, in the footprint's own units: the corpus is the
held footprint over the open store; the load's transient is the
footprint's peak at the corpus held less the held footprint; the
evaluation is the ask's peak less the load's. Over the owner's copy a
kept read has no transient (326.2 against 326.2) and a derivation one
of 84.3 MB (402.9 against 318.6), which is 21% of the derived peak. At
113,000 synthetic items the derivation's transient is 18 MB but it
leaves 127 MB more footprint held than a kept read does (875.6 against
748.8: the zones' free bytes are 166 MB against 40); at the million,
1.2 GB more (free bytes 1,396 MB against 142). Over the owner's copy it
leaves less (318.6 against 326.2), which is not explained.

The workers' memory: on every core rather than one, `counted` and
`empty` at the million add 43 to 54 MB to the peak, every other ask at
most 8.3 MB; below a million no ask's workers add more than 6.1 MB
(`total`, at 113,000).

## Decision 2: the walk, the three views and the residual

The three views of the corpus held, from the `walk` step, which loads
from the kept file: the footprint over the open store, the zones'
bytes allocated over the open store, and the walk's bytes as asked and
as the rounding model rounds them. Bytes an item.

| World | Footprint | Zones | of which free in the zones | Walk | Walk, rounded | Residual | Past rounding | Allocations the walk missed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| owner | 7,380 | 6,440 | 870 | 5,056 | 6,087 | 1,384 | +353 | 187,859 (4.3 an item) |
| 22,600 | 7,066 | 6,126 | 724 | 5,057 | 6,156 | 1,069 | −30 | 37,186 |
| 44,000 | 6,780 | 6,047 | 505 | 5,046 | 6,143 | 1,001 | −96 | 44,438 |
| 113,000 | 6,612 | 6,023 | 357 | 5,061 | 6,163 | 962 | −140 | 67,506 |
| 1,000,000 | 6,359 | 6,013 | 141 | 5,057 | 6,156 | 956 | −144 | 360,481 (0.36) |

The footprint against the zones: the footprint less the zones'
allocated bytes is their free bytes (the "free in the zones" column,
vmmap's fragmentation) and a rest that grows with the world: 4.7 MB
over the owner's copy, 6.5, 11.7 and 27.8 at 22,600, 44,000 and
113,000, and 206 MB (3.2%) at the million. The binary and the stacks
are a few MB; what the rest is past them is **unexplained** (malloc's
own metadata is the likeliest, and was not read apart). The free bytes fall an item as the
world grows, which is why the footprint an item falls while the zones
an item do not. The zones against the walk: on the synthetic worlds
the rounding model accounts for all the residual and overshoots by 0.5
to 2.3% (`-30` to `-144` B an item), so the macOS allocator's classes
round finer than the model; nothing there is unexplained beyond the
model's error. Over the owner's copy 15.5 MB (353 B an item, 7% of the
zones' bytes) and 187,859 allocations stay past the model. The walk's
own list of what it cannot reach names the candidates (the corpus's
own maps and `made`, a category's colour reason, the raw note, a map's
nodes past one leaf each eleven entries); 56 allocations for each of
the copy's 3,359 locations would fit per-location maps, but which it is
was not measured, so it is **unexplained**.

The groups, bytes an item as asked (rounded by the model in brackets).
Per field and per kind: `data/<world>-walk-fields.tsv` and
`data/<world>-walk-kinds.tsv`.

| Group | owner | 22,600 | 113,000 | 1,000,000 |
| --- | ---: | ---: | ---: | ---: |
| inline | 3,812 (4,302) | 4,032 (4,542) | 4,031 (4,543) | 4,028 (4,539) |
| game | 378 (464) | 285 (390) | 287 (393) | 286 (392) |
| restates | 296 (479) | 303 (501) | 304 (502) | 304 (501) |
| unqueried | 217 (231) | 85 (94) | 84 (93) | 84 (93) |
| closed | 116 (214) | 123 (240) | 124 (241) | 124 (241) |
| location | 106 (224) | 76 (192) | 76 (192) | 77 (192) |
| own | 67 (68) | 79 (83) | 79 (83) | 79 (83) |
| values | 63 (104) | 74 (114) | 75 (116) | 75 (115) |
| **total** | **5,056 (6,087)** | **5,057 (6,156)** | **5,061 (6,163)** | **5,057 (6,156)** |

The largest fields over the owner's copy, bytes an item: `Arc<Held>`
1,728 (`Item` 792, `Facts` 272 and `Place` 336 of it inline),
`Item.lines` 567, `Item.texts` 502, `Property.pieces` 414,
`Item.properties` 333, `Item.icon` 167. The copy and the synthetic
worlds reach one total by different routes: the copy holds fewer lines
and properties and more icon, description and location text.

Kinds over the owner's copy run from 3,038 B an item (`Normal/MapStash`,
9,795 items) to 7,935 (`Rare/NormalStash`, 951 items); the synthetic
worlds have ten kinds, all in quad tabs, 3,364 to 7,236 B an item.

## Decision 3: the vocabulary

`vocab owner` (in `all owner`) and `vocab onepass`. Distinct values
against items seen in the seeded shuffle; every field in
`data/owner-vocab.jsonl` and `data/onepass-vocab.jsonl`.

| Group | owner: occurrences | distinct (bytes) | at 1k, 2k, 5k, 10k, 20k, 44,008 | onepass: distinct of occurrences | at 1k, 2k, 5k, 8,028 |
| --- | ---: | ---: | --- | ---: | --- |
| closed | 582,607 | 169 (1.1 KB) | 99, 112, 122, 128, 143, 169 | 127 of 120,721 | 117, 123, 127, 127 |
| game | 483,620 | 19,841 (1.40 MB) | 2,860, 4,478, 7,672, 10,808, 14,500, 19,841 | 12,401 of 97,978 | 2,770, 4,477, 8,605, 12,401 |
| restates | 865,720 | 46,379 (1.46 MB) | 4,831 … 30,258, 46,379 | 16,792 of 174,005 | 4,850 … 16,792 |
| values | 282,075 | 9,961 | 1,138 … 6,280, 9,961 | 3,332 of 58,598 | 1,107 … 3,332 |
| unqueried | 85,245 | 2,227 (0.26 MB) | 358 … 1,715, 2,227 | 479 of 10,407 | 170 … 479 |
| location | 557,205 | 4,659 | 983 … 3,892, 4,659 | 167 of 96,336 | 167 throughout |
| own | 53,119 | 50,340 (2.90 MB) | 1,194 … 23,372, 50,340 | 11,656 of 16,593 | 1,557 … 11,656 |
| all strings (pool) | 2,780,503 (52.3 MB) | 120,553 (5.98 MB) | | 40,916 of 545,627 | |

Within `game` over the owner's copy: 6,507 line templates (the game's
export holds 15,260 mod templates, `prior/`), 2,416 bases, 5,957
typelines, 1,076 unique names, 551 property names and 4,975 icons for
44,008 items. Growth from 20,000 to 44,008 items (2.2 times) is 37% for
`game`, 53% for `restates`, 59% for `values`, 18% for `closed`. Only
the closed words stop growing, and they too gain a few dozen; the
names grow as about the 0.4th power of the items, so a pool of them
keeps a cost that rises slowly with the population and is not a fixed
table.

`onepass` misleads on two rows: its 8,028 icons are 8,028 distinct
(the generator gives each item its own; the owner's 44,008 items have
4,975), which is 64% of its `game` distinct; and its one league, one
tab type and 81 tabs make `location` 167 values throughout.

## Decision 4: what a layout would save

`savings` (in `all`), bytes an item. Each line's baseline is the
strings' heap and their 24-byte headers; the savings overlap and do
not add. Lines in `data/<world>-savings.jsonl`.

| Saving | owner | onepass | 113,000 | 1,000,000 |
| --- | ---: | ---: | ---: | ---: |
| interned, every string in one pool | 2,288 | 2,061 | 2,124 | 2,136 |
| interned, game | 566 | 431 | 448 | 448 |
| interned, restates | 656 | 677 | 713 | 724 |
| interned, location | 358 | 315 | 316 | 317 |
| interned, closed | 345 | 388 | 389 | 388 |
| interned, unqueried | 250 | 104 | 109 | 110 |
| interned, values | 84 | 91 | 93 | 93 |
| interned, own | 25 | 50 | 56 | 56 |
| restating text dropped | 768 | 824 | 825 | 824 |
| a location's fields once a location | 359 | 351 | 352 | 353 |
| a closed word as a byte | 396 | 445 | 446 | 445 |
| the kept form (`Kept::of`, encoded) | 1,308 | 1,111 | 1,112 | 1,111 |

Over the owner's copy the strings' heap is 1,181 of the walk's 5,056
B (62 strings an item); the pool saves more than that because each
string's 24-byte header goes too.
78.3% of the copy's 141,764 lines have a `text` that is exactly their
template with their numbers put back (73.9% in the synthetic worlds).
Of the copy's location fields, 43,554 are alike across their
location's items and 339 vary. The kept form is 1,308 B an item
against the 7,380 the held corpus costs: 5.6 times less.

The synthetic worlds' `own` saving is twice the copy's because their
bodies repeat (a rare's name 125 times at a million), and their
location saving assumes one league and one tab type; plan from the
owner's column.

## Decision 5: the million, in proportion, and the owner's shape

From `views.tsv`, `peaks.tsv`, `warm.tsv` and the reload and `acq-mcp`
curves: the million against 113,000 (8.85 times the items), each
figure an item, in proportion where within 15%.

| Figure | 113,000 | 1,000,000 | Change |
| --- | ---: | ---: | ---: |
| held footprint, kept, B | 6,612 | 6,359 | −3.8% |
| zones allocated, B | 6,023 | 6,013 | −0.2% |
| walk, B | 5,061 | 5,057 | −0.1% |
| peak, load derived / kept, B | 7,971 / 6,672 | 7,714 / 6,495 | −3.2% / −2.7% |
| kept file, B | 1,124 | 1,121 | −0.3% |
| load derived / kept, µs | 16.66 / 1.128 | 16.87 / 1.099 | +1.3% / −2.5% |
| warm asks but `priced`, µs | | | −3% to +6.5% |
| **warm `priced`, µs** | 0.040 | 0.049 | **+21%** |
| a landed tab, ns | 97.3 | 98.6 | +1.3% |
| **reload's footprint at its most, B** | 16,864 | 23,684 | **+40%** |
| **`acq-mcp`'s footprint at its most, B** | 16,849 | 25,581 | **+52%** |
| **reload's and `acq-mcp`'s peak (`ru_maxrss`), B** | 27,221 / 27,522 | 14,682 / 16,264 | **−46% / −41%** |
| **reload's live / all loads, µs** | 1.92 / 15.0 | 3.11 / 19.8 | **+62% / +31%** |
| **`acq-mcp`'s live / all loads, µs** | 2.05 / 15.2 | 4.06 / 19.2 | **+98% / +26%** |

Not in proportion: the warm `priced` ask (the least ask, 4.5 ms at
113,000; why it costs a fifth more an item at a million is
**unexplained**), and everything a reloading process does. The last
has a measured cause in kind: the system allocator keeps the large
blocks a replaced corpus freed as dirty empty regions ("Malloc Large
(empty)" in vmmap), which reach 1.5 GB at 113,000 and 11.7 GB (the
reload) and 12.0 GB (`acq-mcp`) at the million; and at the million the
system compressed up to 13.4 and 15.7 GB of those two processes
(vmmap's compressed column; none at 113,000). So the
footprint rises more than in proportion, `ru_maxrss` less (it counts
resident pages, and compressed ones are not), and the loads slow with
it. That compression is the limiter of the slower loads is likely and
was not measured apart.

**The owner-shaped million.** The mix is the owner's copy's own: its
55 kinds in its proportions (`Normal/MapStash` 22%, `Unique/UniqueStash`
13%, `Rare/MapStash` 10%, `Gem/GemStash` 6%, the rest in
`data/owner-walk-kinds.tsv`), whose walk is 5,056 B an item. Each
kind's walk is turned into footprint by the copy's own ratio of
footprint to walk, 1.46, an assumption: the walk of a million is
5.06 GB, its held footprint **7.38 GB**; all of the cheapest kind
(`Normal/MapStash`, 3,038 B walked) is 3.04 GB walked and 4.43 GB
held, all of the dearest (`Rare/NormalStash`, 7,935 B) 7.94 and 11.58
GB. Against the synthetic million's 6.36 GB the copy's shape costs 16%
more, all of it past the walk (free bytes in the zones and the
residual: the walk an item is the same, 5,056 against 5,057).

## Decision 6: the warm asks

`warm` (in `all`): one holder, each ask 11 times after one untimed;
median (least–most) in ms. The holder's check is 0.01 to 0.03 ms at
every world.

| Ask | owner | 22,600 | 44,000 | 113,000 | 1,000,000 |
| --- | ---: | ---: | ---: | ---: | ---: |
| holder's load | 91.3 | 30.4 | 55.0 | 127.9 | 1,117 |
| empty | 15.3 (14.5–16.4) | 2.51 (2.29–2.91) | 7.35 (6.95–7.50) | 23.7 (23.5–24.7) | 209 (207–212) |
| line | 4.32 (3.94–4.53) | 2.48 (2.31–2.71) | 5.46 (4.93–5.81) | 14.2 (12.9–15.2) | 125 (111–128) |
| total | 16.1 (15.6–17.0) | 8.39 (8.12–8.82) | 15.7 (15.1–16.4) | 39.1 (37.3–40.2) | 337 (321–357) |
| facts | 3.25 (3.11–3.35) | 1.04 (1.01–1.25) | 2.37 (2.30–2.48) | 6.84 (6.63–6.97) | 64.5 (63.4–65.6) |
| pattern | 10.7 (8.3–11.1) | 5.70 (4.73–6.35) | 11.2 (9.0–15.0) | 32.3 (27.5–34.2) | 294 (269–334) |
| counted | 29.8 (29.5–30.4) | 9.40 (8.73–10.1) | 22.5 (21.7–23.4) | 66.5 (65.0–67.4) | 576 (574–580) |
| priced | 0.34 (0.33–0.41) | 0.62 (0.60–0.66) | 1.14 (1.09–1.22) | 4.52 (4.45–4.61) | 48.5 (47.6–49.6) |
| sorted | 4.46 (4.09–4.60) | 2.73 (2.62–2.91) | 6.05 (5.43–6.61) | 15.5 (14.8–16.9) | 143 (131–148) |

The driver held each of the eight to `acq`'s count of matches for
`ask-times.py`'s words, and each matched as `acq` does.

Two runs of one thing disagree: the warm `empty`, `counted` and
`total` over the owner's copy (15.3, 29.8, 16.1 ms) are slower than
the same asks over the same corpus in the sweep, where every worker
count's range lies below them (empty 12.4–13.8, counted 25.8–27.1,
total on 10 workers 13.6–14.5); at 113,000 the warm `empty` (23.5–24.7)
lies above the sweep's (19.6–21.5). The warm asks go through the
crate's own choice of workers and the sweep through `answer_on`; why
they differ by 10 to 20% is **unexplained**. Both are given.

## Decision 7: the workers' sweep

`sweep` (in `all`): every ask over scopes of 4, 8, 22, 44, 113
thousand and the whole, on 1, 2, 4, 8 and 10 workers, 11 runs each;
the whole of each world's grid is `data/<world>-sweep.tsv`. The least
scope where more workers pay (the median falls by over a tenth and the
ranges do not meet):

| Ask | owner | 22,600 | 44,000 | 113,000 | 1,000,000 |
| --- | --- | --- | --- | --- | --- |
| line, sorted, total | 4,032 (2) | 4,000 (2) | 4,000 (2) | 4,000 (2) | 4,000 (2) |
| pattern | 4,032 (4) | 4,000 (4) | 4,000 (4) | 4,000 (2) | 4,000 (4) |
| facts | 22,000 (2) | 8,000 (2) | 8,000 (2) | 8,000 (2) | 22,000 (2) |
| priced | 44,008 (2) | 8,000 (2) | 22,000 (2) | 22,000 (2) | 44,000 (2) |
| empty, counted | none found | none found | none found | none found | none found |

The whole million on 1 worker and at its best (ms, median): total
1,469 → 307 (10 workers), sorted 430 → 128 (10), line 413 → 110
(10), pattern 542 → 213 (4; 286 on 8 and 270 on 10), facts 212 → 62
(10), priced 88 → 49 (10), empty 214 → 210, counted 589 → 581. Past
four workers `pattern` slows and its ranges widen at every world; the
machine has four performance cores. Where the rule names a size for
`facts` and `priced` it moves between worlds by a scope step, so read
it as "a few to a few tens of thousands".

A scope that names its places costs per place: over the owner's copy
the 44,000 scope is the whole copy as 3,359 places, and answers
`priced` in 13.0 ms against 0.83 unscoped. The smaller scopes carry
that cost too.

## Decision 8: the reloads

`reload` (in `all`): one holder, 40 loads alternating `live` and
`all`, each read; then 200 landings of one tab (the synthetic worlds
alone hold the responses they were written from; the owner's copy
does not). Footprint and zones in MB; the curves are
`data/<world>-reload.tsv`.

| World | Footprint: first, least, most, last | Zones allocated: first, last | Live load: first, median ms | All load, median ms | Run's peak |
| --- | --- | --- | --- | ---: | ---: |
| owner | 327, 100, 1,215, 969 | 284, 328 | 89.6, 118 | 702 | 1,699 |
| 22,600 | 161, 54, 733, 649 | 139, 169 | 30.8, 43.3 | 330 | 965 |
| 44,000 | 300, 83, 1,315, 1,006 | 266, 326 | 54.4, 84.2 | 648 | 1,801 |
| 113,000 | 749, 279, 1,906, 1,417 | 681, 828 | 128, 217 | 1,699 | 3,076 |
| 1,000,000 | 6,360, 6,360, 23,684, 14,997 | 6,013, 7,301 | 1,097, 3,107 | 19,760 | 14,682 |

| World | Landings: footprint first, last | Zones: first, last | Median ms | Run's peak |
| --- | --- | --- | ---: | ---: |
| 22,600 | 167.4, 167.7 | 142.1, 142.3 | 3.9 | 173 |
| 44,000 | 306.2, 306.6 | 269.8, 270.0 | 5.5 | 312 |
| 113,000 | 735.2, 741.2 | 684.1, 684.3 | 11.0 | 771 |
| 1,000,000 | 6,424, 6,430 | 6,013, 6,013 | 98.6 | 6,563 |

`acq-mcp` over stdio, 40 searches alternating membership
(`data/<world>-mcp.tsv`):

| World | Footprint: after first, most, last | Zones: live, all | Live call median ms | All call median ms | Peak |
| --- | --- | --- | ---: | ---: | ---: |
| owner | 331, 1,278, 1,037 | 279, 323 | 133 | 713 | 1,764 |
| 22,600 | 163, 583, 583 | 138, 166 | 49.7 | 337 | 875 |
| 44,000 | 304, 1,264, 961 | 265, 322 | 92.9 | 662 | 1,752 |
| 113,000 | 760, 1,904, 1,430 | 678, 823 | 232 | 1,721 | 3,110 |
| 1,000,000 | 6,517, 25,581, 23,808 | 6,013, 7,301 | 4,062 | 19,194 | 16,264 |

Landings do not grow a process: 200 of them move the footprint by
under 0.1%. Whole reloads do. The zones' allocated bytes stay at the
two corpora's (live and all), so nothing leaks; what grows is memory
the allocator keeps after a corpus is replaced (decision 5): the
footprint at its most is 3.5 to 4.3 times the larger corpus's
allocated bytes over the owner's copy, 22,600 and 44,000, 2.3 times at
113,000 and 3.2 to 3.5 times at the million. It is given back
unevenly: below the million the least readings (54 to 279 MB) are
under one corpus. An `all` load costs 0.84 to 1.17 times a derived
load at the same world; whether it derives, this record does not
say.

## Against the figures before it

- **`ASK-TIMES.md`, "Stage 1 on a Mac"** (`7dd0e628`, this machine).
  Confirmed: a holder's load at 113,000 items 127.9 ms against 121, a
  landed tab 11.0 against 10.5 ms (each within 6%). Its peak of a
  one-shot ask, 715 MB at 113,000 and 295 at 44,000, is `acq`'s
  through mimalloc; the example's on the system allocator is 754 to
  764 and 305.5 to 312: a difference of allocator and program, not
  explained here.
- **`prior/ask-times-1m.txt`** (taken beside a live refresh). Its peak
  of 6.2 GB is `acq`'s through mimalloc against the example's 6.49 to
  6.59 GB after a kept read; its holder's load 1,128 ms and landed tab
  114 ms against 1,117 and 98.6; its first ask 17.6 s against a
  derived load of 16.9 s. Its "near in proportion" is confirmed for
  one process that loads and answers, and corrected for a process that
  reloads (decision 5).
- **M7** (`search/MEASUREMENTS.md`): 214 MB, 9.5 KB an item, over a
  22,623-item copy, a load that always derived. Confirmed in kind: a
  derived one-shot peak over today's 44,008-item copy is 9.3 KB an
  item. Its unmeasured steady figure is now measured: 7.4 KB held,
  7.6 KB at a kept read's peak.
- **M8**: "one held corpus is 195 MB resident" over 22,623 items, 8.6
  KB an item by `ps`. Confirmed for one corpus (7.5 KB an item of
  footprint after the first search here), and corrected for one that
  is replaced: alternating membership grows `acq-mcp` to 1.28 GB over
  the copy. M8's 9 to 15 ms warm calls were over a corpus that never
  changed; here each call loads (133 ms live, 713 all).
- **`prior/README.md`'s vocabulary.** Confirmed by the deriver's own
  rule: 2,150 templates over 33,560 lines (its 2,178), 8,174 line texts
  (8,179), 3,618 of 4,551 rares' names, and no icons in the bodies.

## What this does not say

- One machine, one day, one run of each step: each peak is one
  process's reading, each load time the median of 18, each warm ask and
  sweep cell 11 runs. A difference smaller than its range is none.
- The example and `acq-mcp` run on the system's allocator; `acq` runs
  on mimalloc, and nothing here measures it. The reloading figures in
  particular are the system allocator's, and the million's were taken
  under the compression the process itself caused.
- The owner-shaped million is arithmetic over one account's copy, with
  each kind's footprint assumed at the copy's ratio to its walk. The
  copy's vocabulary is one account's, not the game's.
- The walk misses what its list names; over the owner's copy 15.5 MB
  and 187,859 allocations past the rounding model stay unexplained.
- Where it is unexplained, it says so: the footprint's rest past the
  zones, the warm `priced` ask's 21% at a million, the warm asks
  against the sweep, the derivation leaving less footprint over the
  copy, and what an `all` load spends its time on.
