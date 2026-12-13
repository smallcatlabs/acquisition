## precount: removing the push-grown vectors stops the growth

**Answer (measured):** Yes. When the corpus-sized vector and maps are given their exact size up front (round 1), the reloading process stops growing. TOTAL dirty rises for the first 3–4 loads and then stays flat through load 40, in both worlds. Round 2 also removes the two exact-size but temporary corpus-sized copies in `as_they_lie`, which lowers that flat level further. Neither round got the level down to one corpus.

### Before and after
All numbers are measured. Each run is one 40-load reload loop (live and all by turns) on the system allocator, read by the earlier experiment's `drive.py` after every load. Each cell is first/least/most/last in MB.

| run | footprint | TOTAL dirty | Malloc Large (empty) dirty | zones allocated |
|---|---|---|---|---|
| owner, before | 317/43/1,168/1,164 | 318/318/**1,718**/1,718 | 3/3/1,181/1,181 | 284/284/328/328 |
| owner, round 1 | 327/95/493/269 | 327/327/**766**/761 | 3/3/216/212 | 284/284/328/328 |
| owner, round 2 | 325/72/325/158 | 325/325/**582**/582 | 3/3/100/100 | 284/284/328/328 |
| w113000, before | 744/470/1,710/1,515 | 744/744/**3,114**/2,899 | 26/26/1,718/1,503 | 681/681/828/828 |
| w113000, round 1 | 748/89/1,152/557 | 748/748/**1,718**/1,718 | 26/26/519/512 | 681/681/828/828 |
| w113000, round 2 | 748/95/882/274 | 748/748/**1,396**/1,396 | 26/26/226/220 | 681/681/828/828 |

- **Baseline reproduces:** owner dirty most is 1,718 MB, as expected. w113000 reached 3,114 this time against 3,221 earlier.
- **Before:** owner dirty climbs 805 → 958 → 1,074 → 1,288 → 1,396 → 1,611 → 1,718 across the 40 loads, and Large (empty) climbs about 100 MB every two loads.
- **Round 1:** owner holds at 764–766 MB from load 4 to load 40, and w113000 at 1,718 from load 6. Large (empty) moves between two fixed values, about 228 and 330 MB at owner, and does not rise.
- **Round 2:** owner holds at 579–582 MB from load 4, and w113000 at 1,396.
- **What the remaining level is (owner, round 2):** "Malloc Small" goes 304 → 462 MB and Large (empty) 3 → 100 MB, and both are flat from load 4. Zones allocated end at 328 MB in every run, so the live data is the same before and after.
- **Level against one corpus:** dirty ends at 1.8x the first load at owner and 1.9x at w113000. Before, it was 5.4x and 4.2x.

### What a load still allocates (blocks of 4 MB or more, from the traces)
Owner, all load:
- **Before:** 8 blocks, 343 MB. The doubling chain of `Vec<Held>` is 5 blocks and 217 MB; the `keyed` copy is 76.9 MB; the sort's scratch buffer is 38.5 MB; one 10.3 MB block.
- **Round 1:** 4 blocks, 202 MB. `items` sized exactly is 76.2 MB, plus `keyed` 76.9, scratch 38.5 and the 10.3 MB block.
- **Round 2:** 2 blocks, 86.6 MB: `items` at 76.2 MB and the 10.3 MB block in `Corpus::read`.

w113000, all load: 771.6 MB before, 523.3 MB after round 1, 230.4 MB after round 2 (193.5 + 26.2 + 6.4 + 4.3 MB). The live load allocates only one or two blocks of 4 MB or more, 10–26 MB, before and after.

The 38.5 MB block is half of `keyed`, which is what a stable sort's scratch buffer takes, so I believe that is what it is; I did not confirm it in the trace.

### The edits
Patch: `<scratch>/precount/precount.patch`. Two files change, 56 lines added and 15 removed.

**Round 1** (sites that grow by push or rehash given their size first):
1. `acquisition-store/src/corpus.rs` (about 18 lines). `CorpusItems` gets a count, filled by `SELECT count(*) FROM (<items sql>)` inside the same transaction, and read through `pub fn total()`. It is set to 0 in `Located::items`, which never exposes it.
   - **Trap:** I first named the method `count()`. Because `&mut CorpusItems` is itself an iterator, the call `rows.count()` went to `Iterator::count`, which consumed every row and left the all corpus empty. I caught it from the run (0 items), renamed the method, and discarded that run.
2. `Corpus::read`, the all/removed path: `Vec::new()` becomes `Vec::with_capacity(rows.total())`. This is the site behind the 224 MB doubling chain (1 line). Under a named realm or `removed`, the capacity can be larger than the rows kept.
3. `name_sockets`: the map built by `collect` from a filter becomes `HashMap::with_capacity(count of holders)` (about 10 lines).
4. `laid`: `removed_leagues` becomes `Vec::with_capacity(removed)` (about 6 lines).

**Round 2:**
5. `as_they_lie`: instead of building `keyed: Vec<(usize, Held)>` and stable-sorting that copy, it stable-sorts a `Vec<usize>` of indices with the same key, then moves the items into that order in place by walking each cycle once (about 25 lines). The order is identical because the sort is stable on the same key.

Left alone because they are sized by locations, not items: `items_at`, `first`, `ranges_of`, the blocks of `price::join`, and `Located::items`. Already exact-size: `ids_of`, the `Arc` collect, and the `joined` vector of `join_blocks`.

### Behaviour checks
- **Tests:** in the private copy I ran `cargo test --release --locked -p acquisition-search -p acquisition-store` at the round-2 state. Exit 0: 483 passed with 1 ignored, plus 218 and 55 passed. Log: `<scratch>/precount/test-r2.log`.
- **Same corpus out:** `orderx` is a small program I built twice, once against the unedited repo and once against the edited copy. It hashes the item order, and each item's Debug of item, place, class, category and price, for realm pc under live and all. The hashes match between builds and are stable between runs:
  - owner live: 44,008 items, order 23038ee4…, whole fb38245b…
  - owner all: 44,528 items, order d1dabbdd…, whole 76062c39…
  - w113000, live and all: 113,000 items, identical.
  - w113000 has no removed items, so its all path holds the same items as live; owner is the world that actually exercises the all path.
- **Load time:** median of 19, measured with vmmap running between loads. Owner all went from 727 to 721 ms and w113000 all from 1,733 to 1,715 ms. I saw no cost from the extra count query, but this was not a timed benchmark.

### What I could not determine
- **What the remaining flat level is made of.** After round 2, dirty still ends near 1.8x one corpus. It is about 160 MB of small-region pages at owner (Malloc Small dirty 462 MB against 328 MB of zones allocated) plus 100 MB of Large (empty): the freed 76 MB `items` buffer and the 10 MB block, kept by the allocator. Both are flat, but I did not test whether, for example, building the all corpus as `Arc<Held>` directly instead of `Vec<Held>` would remove the 76 MB block. That would be the next round.
- **Each round-1 site alone.** I did not measure them one by one. The trace makes the `Vec<Held>` chain the dominant one; the map and `removed_leagues` sites are small.
- **Beyond these two worlds and 40 loads.** I did not run w1000000 or more loads.
- **Other allocators.** This was the system allocator only, not mimalloc.

### Housekeeping
- The w113000 runs, warm-ups and the order checks all took the big lock and released it.
- After each edit I warmed the world copies with 2 loads before the measured run, because a changed build makes the first loads re-derive and rewrite the kept file; I did not measure that rewrite.
- I removed the tree copy, the world copies and `~/.cache/acq-investigation/precount-target`. The repository and the original worlds are untouched.
- Nothing private is in the files or this report. One error message from my own checker printed the owner's account name to my terminal, but no file and nothing here holds it.

Files are in `<scratch>/precount/`:
- `precount.patch`
- `table.md`
- `runs/` (the `{owner,w113000}-{before,r1,r2}.jsonl` runs and their `-trace.txt` traces)
- `run.sh`, `warm.sh`, `table.py`, `perload.py`, `big.py`
- `orderx/src/main.rs`
- `test-r2.log`