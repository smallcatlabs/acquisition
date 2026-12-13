## keptload: what a load costs when the kept form is one self-contained page per location

Goal: measure the load path the layout design depends on and that nobody had run. Each location is kept as one independent blob with its own local tables, and a load in a fresh process turns the blobs into corpus-wide tables and pages.

**Result.** Both time bars are met by a wide margin. The best medians are **13.6 ms at the owner's 44,008 items** (bar 90) and **239 ms at a million** (bar 1,117). Every loaded form decodes back equal to the prototype's form built directly, in all three worlds.

The design has two costs it did not expect:
- **The blobs are 917-1,021 B an item.** That is 2.5x the prototype's file of corpus-wide tables, and close to today's 1,121-1,308 B.
- **Peak memory during a load at a million is 1.37-1.49 GB.** The whole file is held while the tables are built, which breaks C229's 1 GB during the load itself.

### What I built
I built one new file, `crates/acquisition-search/examples/spike-keptload.rs`. It copies the prototype's form, decode and oracle unchanged.

**The blob.** Each blob holds:
- its page: the same 160 B records and variable part as the prototype, with local ids;
- a local string table: each string's 64-bit hash, role byte, offset and bytes;
- local record tables for lines, properties, lists and sockets: each record's content hash, its words, and a bitmask of which words are string ids;
- local side tables (place, class, category, price, site, unread) as Debug text with a hash.

**Hashes.** A record's hash is computed over its strings' text hashes, not their ids. So the loader never hashes text or records; it only compares on a hash hit.

**The file.** One length-prefixed blob per location. Each blob decodes alone, and no blob names another or any corpus-wide id.

**The loader** works in four phases:
1. Read the file whole.
2. Decode on N workers. This locates the sections without copying, checks every string's UTF-8 and checks each blob's length.
3. Intern, in one of two ways:
   - **(a) serial:** one thread, in page order, looks up each local value and writes a local-to-global map.
   - **(b) sharded:** the hash space is split into N shards, and each worker interns only its own shard's values from every page, with no lock. The shard tables are then concatenated, each shard's index keeps its corpus-wide ids, and the maps are fixed up in parallel. Strings come first, then the four record tables in one pass, because record equality needs the global string ids. The side tables are done serially in both ways.
4. Build pages on N workers: copy the records and variable part, and rewrite every id word through the maps. This is array indexing, not hash lookups.

### The oracle (untimed runs, the same `load` code path)
| World | Ways checked | Items equal to direct form | Items equal to the world's `Held` |
|---|---|---|---|
| owner | serial 1/4, sharded 1/4 | 44,008 / 44,008 | 44,008 / 44,008 |
| w1000000 | serial 10, sharded 10 | 1,000,000 / 1,000,000 | 1,000,000 / 1,000,000 |
| owner x23 | serial 4, sharded 10 | 1,012,184 / 1,012,184 | not run (ids rewritten) |

- "Direct form" means the prototype's `build` (and `replicate` for x23).
- Each check also confirmed: zero index misses (every distinct value is found under its stored hash), zero duplicate strings, and the same distinct counts as the direct form (owner 72,428 strings and 26,187 lines; w1m 1,112,517 strings and 113,632 lines).

### Load time
All figures are measured: the median of 5 runs, each a fresh process, with the file cache warmed by one untimed run, under the big-run lock with no rustc running. Range is min-max in ms.

| World | Way | Workers | Total ms (range) | Read | Decode | Intern | Build |
|---|---|---:|---|---:|---:|---:|---:|
| owner (44,008 items) | serial | 1 | 26.0 (25.3-26.2) | 3.6 | 6.0 | 14.2 | 2.1 |
| owner | serial | 4 | 20.8 (20.4-21.0) | 3.6 | 2.4 | 14.0 | 0.9 |
| owner | serial | 10 | 20.4 (19.9-20.8) | 3.7 | 1.8 | 14.3 | 0.8 |
| owner | sharded | 1 | 27.5 (27.2-27.7) | 3.6 | 6.1 | 15.8 | 2.0 |
| owner | sharded | 4 | 14.2 (14.1-14.3) | 3.6 | 2.3 | 7.5 | 0.8 |
| owner | sharded | 10 | **13.6** (13.2-15.0) | 3.7 | 1.8 | 7.4 | 0.7 |
| w1m (1,000,000) | serial | 1 | 503 (496-523) | 77.2 | 101 | 292 | 32.2 |
| w1m | serial | 4 | 415 (410-416) | 77.4 | 29.1 | 294 | 12.9 |
| w1m | serial | 10 | 402 (399-407) | 77.2 | 18.3 | 294 | 11.2 |
| w1m | sharded | 1 | 488 (487-492) | 77.5 | 103 | 276 | 31.9 |
| w1m | sharded | 4 | 241 (240-243) | 77.6 | 29.1 | 122 | 13.0 |
| w1m | sharded | 10 | **239** (236-250) | 77.5 | 18.8 | 132 | 11.7 |
| owner x23 (1,012,184) | serial | 1 | 500 (495-505) | 84.7 | 149 | 220 | 46.8 |
| owner x23 | serial | 4 | 375 (371-378) | 85.1 | 48.9 | 223 | 17.7 |
| owner x23 | serial | 10 | 362 (355-363) | 85.9 | 36.5 | 222 | 15.2 |
| owner x23 | sharded | 1 | 523 (518-525) | 85.4 | 149 | 240 | 46.8 |
| owner x23 | sharded | 4 | **270** (269-277) | 85.5 | 49.3 | 117 | 17.9 |
| owner x23 | sharded | 10 | 284 (277-290) | 84.8 | 36.1 | 149 | 15.3 |

The sharded intern at w1m with 4 workers splits as:
- string shards 65 ms;
- string join and map fix-up 9 ms;
- record shards 34 ms;
- record join 1.4 ms;
- side tables 9.6 ms.

**Caveat for x23:** its blobs repeat the owner's pages 23 times. Its lookups are almost all hits on a table of only 72k strings, so it flatters the intern step against a real world of 77,000 locations.

### Bytes and lookups (measured)
| | owner | w1m | x23 |
|---|---:|---:|---:|
| Blob file, B an item | **1,021** | **917** | 1,021 |
| of which: string text | 352 | 268 | 352 |
| string offsets and roles | 52 | 45 | 52 |
| hashes | 126 | 111 | 126 |
| record tables (words, offsets, masks) | 225 | 222 | 225 |
| side tables | 53 | 59 | 53 |
| page records, fixed | 160 | 160 | 160 |
| page variable part | 48 | 52 | 48 |
| Distinct strings a page, mean / median / max | 137 / 42 / 4,035 | 898 / 938 / 1,782 | as owner |
| Distinct lines a page, mean / median | 32 / 7 | 290 / 299 | as owner |
| Distinct properties a page, mean | 22 | 129 | as owner |
| Table lookups an item, all tables | **15.7** (10.5 of them strings) | **13.9** (9.0) | 15.7 |
| Total lookups | 692,082 | 13,863,821 | 15,917,886 |

### What limits it
- **The serial intern runs on one thread and costs about 20 ns a lookup.** That is 14 ms for 692k lookups at owner and 292 ms for 13.9 M at w1m; x23's hits cost about 14 ns. Each lookup is one probe of an open-addressed table, a hash compare, then a byte or word compare, plus index growth when the value is new. More decode or build workers do not move it.
- **The sharded intern scales about 2.3x at 4 workers and no further at 10.** Two reasons:
  - Every worker scans every page's hash arrays to find its own shard, so the scan traffic grows with N.
  - The 6 efficiency cores are slower, and the slowest shard decides the time.

  A radix scatter of entries to shards first would remove the N-fold scan. I did not try it.
- **Read is now a third of the sharded total at a million.** 77-85 ms for 0.92-1.03 GB is about 12 GB/s, a memory copy from the page cache, and it follows the blob bytes directly.
- **Decode on one worker** costs 101-149 ms, mostly UTF-8 validation of the string bytes. It parallelises well (18-36 ms at 10 workers).

### Against the bars
- **At a million:** best 239 ms (sharded, 4-10 workers), against 1,117. The serial way also passes, at 402 ms.
- **At the owner's 44,008:** best 13.6 ms (sharded, 10 workers), against 90. Serial on one thread passes too, at 26 ms.
- No tuning round was needed for time.

### What the bars do not show
1. **Memory during the load (measured, one run each, 4 workers, `/usr/bin/time -l`).**
   - Peak footprint at w1m: 1.37 GB (serial) and 1.49 GB (sharded).
   - Peak footprint at x23: 1.47 GB.
   - Peak footprint at owner: 76 MB.

   This peak happens because the loader holds the whole blob file, the maps and the new tables at once. It breaks C229's 1 GB during the load. The fix is a load that streams: read a batch of blobs, intern them, drop them. Serial interning streams naturally; the sharded way would work in batches. The other fix is smaller blobs (next point).
2. **The blob bytes (917-1,021 B an item) are mostly local tables.** String text alone is 268-352 B, because every page repeats the text of the values it shares with other pages. That is 2.5x the prototype's corpus-wide file (376-394 B) and roughly matches today's kept file.

   The change that would remove both this and most of the read cost is the one the brief names: keep a corpus-wide table beside the facts too, and let a page name its values in it. The page's local table then becomes a fallback, used only for values the shared table lacks or when that table is missing or stale. C212's "a missing table is a miss" still holds, because the fallback keeps every blob loadable alone. Neither the size of the result nor how often the fallback is used is measured.
3. **I did not measure reading from SQLite.** The real kept form lives in SQLite beside the facts (C98), and fetching 3,359, 10,000 or 77,000 rows will cost more than one flat file. I also did not check whether today's 90 ms and 1,117 ms include opening the store, so the comparison is my in-process load from the page cache against those published figures.
4. **The stored hashes are trusted.** A wrong hash in a damaged blob would create a duplicate id, not a wrong value. Every resolve tests content, so an answer should still be correct, but I did not test it.

### Files
- Program: `crates/acquisition-search/examples/spike-keptload.rs`, a new untracked file. Nothing tracked was changed.
- Scratch: `<scratch>/keptload/`
  - Timed runs: `out/timed.jsonl` (90 lines), summarised by `summ.py`, driven by `drive.py`.
  - Oracle runs: `out/verify-w1m.jsonl`, `out/verify-x23.jsonl`. The owner's oracle was printed to the console only.
  - Blob statistics: `out/write-owner.jsonl`, `out/write-w1m.jsonl`.
  - Peak memory: `out/peak.txt`.
  - Lock wrapper: `locked.sh`.
  - Blob files: `files/{owner,w1m,owner23}.blobs`.

Every timed run and every run over 2 GB took the big-run lock, and no stale lock was seen.
