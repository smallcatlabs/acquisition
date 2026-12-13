## pages: a normalised corpus (one page per location, tables shared across the corpus), measured

**Result.** Every item decodes back from its page equal to the original, in both worlds checked (owner, and the synthetic million). Every ask matches the crate's own answer. At owner x23 the form costs **222 B an item** by exact accounting and **251 B** of real footprint. At a million items every ask runs in **≤ 25 ms on 1 thread** and **≤ 10 ms on 4**.

Neither stop condition was hit. I made one tuning change, the resolve step (described below).

There is one caveat to keep in mind when comparing times. My asks compute only the matched count and the first ten ids. The crate's answer also computes the places, the fetch span, the terms and the undecided reasons. So the times are not like-for-like (detail under "What I did not do").

### The oracle
- **owner:** 44,008 items compared, 44,008 equal.
- **w1000000:** 1,000,000 compared, 1,000,000 equal.
- Each comparison checks `Item`, `Place`, class, category, price and site, each with its own `==`. Zero items were unequal in any part.
- `Held.note` and `note_unread` are `pub(crate)`. A `Held` cannot be built from outside the crate, so the oracle compares those six pub parts as a tuple.
- My form does not hold the raw note (`Item.note`, the normalised one, is held). A real build would need the raw note wherever it differs from `Item.note`, because the price is read from it.

### Bytes an item
Exact accounting: buffer lengths, with 4-byte-slot hash indexes included. The side tables of whole crate values are counted as their inline size plus their Debug text, which is an estimate of their heap.

| Component | owner (44,008) | w1000000 | owner x23 (1,012,184) |
|---|---:|---:|---:|
| pages, fixed (160 B record) | 160.0 | 160.0 | 160.0 |
| pages, variable part | 48.1 | 51.7 | 48.1 |
| per-page overhead (Arc, struct, the Vec of pages) | 5.0 | 0.7 | 4.9 |
| strings (bytes, offsets, role byte, index) | 102.7 | 109.3 | 4.5 |
| lines table | 33.4 | 7.1 | 1.5 |
| properties table | 17.3 | 0.3 | 0.8 |
| lists, socket lists | 3.1 | 0.1 | 0.2 |
| places (side table) | 52.7 | 6.4 | 2.3 |
| class, category, price, site, unread | 1.6 | 57.7 | 0.1 |
| **total (accounting)** | **424** | **393** | **222** |
| file on disk | 394 | 376 | 217 |
| **footprint over baseline, fresh process** | **461** (20.3 MB) | **389** (389.2 MB) | **251** (253.9 MB) |
| zones allocated, fresh process | 419 | 386 | 240 |

Distinct values:
- **owner:** 72,428 strings, 26,187 lines, 11,156 properties, 3,359 places, 63 classes, 67 categories, 77 prices.
- **w1m:** 1,112,517 strings. 1,000,000 of them are icons, because the generator gives every item its own icon (82 B an item); the owner has 4,975 icons. There are also 125,002 distinct prices (57.7 B an item); I did not verify why prices are distinct per item, my guess is that each one names its own item.

x23 is a floor. Its 77,257 pages share the owner's 3,359 places. A real world with 77k locations would add about 53 B an item, at the owner's ratio of about 690 B a place.

### Time
Milliseconds, median of 11 after one untimed run, at 1 and 4 threads. "Crate" is the crate's warm figure from the audit README (its own choice of workers).

| Ask | owner 1 / 4 | crate owner | w1m 1 / 4 | crate 1M | x23 1 / 4 |
|---|---|---:|---|---:|---|
| empty | 0.00 / 0.05 | 15.3 | 0.01 / 0.06 | 209 | 0.06 / 0.15 |
| facts | 0.09 / 0.11 | 3.25 | 2.95 / 2.50 | 64.5 | 3.55 / 2.88 |
| line | 0.69 / 0.39 | 4.32 | 20.1 / 6.26 | 125 | 18.6 / 5.70 |
| pattern | 3.07 / 1.19 | 10.7 | 15.4 / 7.47 | 294 | 17.4 / 5.53 |
| counted | 0.07 / 0.07 | 29.8 | 2.99 / 2.33 | 576 | 4.74 / 2.69 |
| priced | 0.04 / 0.06 | 0.34 | 4.24 / 2.48 | 48.5 | 3.80 / 2.62 |
| sorted | 0.73 / 0.41 | 4.46 | 20.8 / 6.58 | 143 | 18.7 / 6.97 |
| total | 1.52 / 1.18 | 16.1 | 24.3 / 9.96 | 337 | 21.0 / 7.17 |

**Cost per item at x23, 4 threads:** 2.6 to 7.1 ns.

**Resolve step (included in the times above):** at w1m, pattern 4.1 ms of 7.5 and total 4.1 ms of 10.0. At x23 it is ≤ 1.15 ms for every ask.

**Correctness checks:**
- **owner and w1m:** each ask's matched count and first ten ids equal the crate's answer over the same world. For `counted`, the whole class table is equal. `total` uses `pseudo.total_ele_res`; its definition was reachable through the pub `totals::TOTALS_TABLE_TOML` text.
- **x23:** each matched count is exactly 23 times the owner's, and the first ten equal the owner's (except `sorted`, whose ties cross copies).

**`empty`:** its time is just the page lengths, because my ask does no per-item work for it.

**The tuning round:** first time each string carries a role byte, and the resolve runs only over strings of that role, split across the workers. Before that change, at w1m:
- `pattern` was 61 to 66 ms and `facts` 12.6 ms, whatever the thread count.
- The cause was a regex or comparison run over all 1.1 M distinct strings, most of them icons that nothing displays.

### Build and read
- **Build from `Held`s, single thread:** owner 106 to 114 ms (2.5 µs an item), w1m 2.47 to 2.93 s.
- **Split:** nearly all of it is interning. Laying out records takes −2 to +19 ms, which is within noise, because every field passes through a table.
- **Fresh read, file streamed through a 1 MiB buffer:** owner 4.2 ms, x23 78 to 88 ms, w1m 86 to 128 ms. That compares with the crate's kept-form load of 1,117 ms at a million.
- My first reader held the whole file in memory, and the freed buffer stayed behind as dirty "Malloc Large (empty)" (17 MB at owner), so I switched it to streaming.

### Reloads (fresh process, system allocator, 40 reads)
Footprint over the baseline, MB: first / least / most / last.

| World | Drop, then read | Old held until new is read |
|---|---|---|
| owner | 20.3 / 20.3 / 23.1 / 23.1 | 20.3 / 20.3 / 44.3 / 44.3 |
| x23 | 253.9 / 111.0 / 253.9 / 111.2 | 253.9 / 253.9 / 405.3 / 281.5 (peak 508) |
| w1m | 389.2 / 272.3 / 389.2 / 272.5 | 389.2 / 389.2 / 663.5 / 663.5 (peak 779) |

- Median reload is 3.9 to 4.1 ms (owner) and 76 to 80 ms (x23, w1m).
- The allocated zones stay flat: nothing leaks.
- With the old form held, the most is about 1.6 to 1.7 times one form. That compares with the 3.2 to 3.5 times today's corpus reaches at a million (24 GB).
- At w1m, 159 MB of large empty blocks are kept.
- **Unexplained:** in the drop variant the footprint falls below the zones' allocated bytes (111 MB against 243 MB at x23). This was a single run and I did not chase it.

### What I changed from the hypothesis, and why
1. **Side tables of whole crate values** (class, category, price, site, unread, place), deduplicated by a Debug-text hash plus `==`. The reason: `Category` and `PriceOf` (its private `order`) cannot be built from outside the crate. In the fresh reader these tables are held as Debug-text bytes, so the fresh footprint counts them as bytes, not structs.
2. **The place, said once per page, minus container, socketed-in and cell.** Per item, flag bits mark "same as facts" or "none". Anything else is stored as a whole `Place` in the place table.
3. **Ids as 32 raw bytes inside the fixed record** (every id in both worlds was 64 lowercase hex). Text an item alone has still goes through the string table, which is what costs the synthetic world its icons.
4. **Role bytes on strings**, the tuning round above.
5. **Socket lists, flag lists and texts as interned lists**; the variable part is only id runs.

### What I did not do
- **Measure a landing:** replacing one page on refresh is unmeasured.
- **Scoped asks.**
- **The rest of the crate's answer:** my asks do not compute total places, the fetch span, term counts, undecided reasons or rows.
- **Exercise the three-valued unread paths:** both worlds have essentially no unread (0 at owner, 3 entries at w1m), so the undecided paths went untested. My `total` treats any incomplete contributor as "not matched".
- **x23 ids:** made distinct only in the records, not inside the place exceptions.
- **Count place exceptions.**
- **Try mimalloc.**
- **Shrink the 160 B fixed record:** it is now 72% of x23's bytes, and an obvious next cut. The three i64 times, 11 string slots and 8 id words could all compact.

### Cost in code and the three awkward parts
`crates/acquisition-search/examples/spike-pages.rs` is 1,779 lines after the repo's formatter: tables and index 224, record and encoding 527, decoding and oracle 191, asks 417, file 132, accounting 70, x23 36, harness/main 150.

The three awkward parts:
1. **Crate-private types.** `Category`, `PriceOf` and `Held` cannot be built outside the crate. The real build must sit inside it, with its own codec for the side values.
2. **The variable part's bit-dependent optional fields.** Decode, x23's id rewrite and any future reader must each re-walk the same layout. It wants one generated codec.
3. **Resolve cost follows the distinct strings, not the items.** Without roles (or tables per role), text no ask reads dominates. Resolving lines also needs care with multi-row mods, whose row templates nest inside the line record.

### Files
All under `<scratch>/pages/`:
- Raw outputs: `out/owner-3.jsonl`, `out/w1m-3.jsonl`, `out/read-{owner,owner23,w1m}-{drop,hold}.jsonl`
- Forms: `files/{owner,owner23,w1m}.pages`
- Scripts: `drive.py`, `reads.sh`, `locked.sh`, `summ.py`
- `raw/`

Every timed or over-2 GB run took the big-run lock. I changed nothing tracked.