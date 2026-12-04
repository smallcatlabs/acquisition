# What one tab's ingest costs

A measurement for the design under study in which an OS file lock is held
from before a GGG request is sent until its body is ingested: how long
`Store::record` takes for one stash-tab response when the store already
holds a large account, and how long `Store::open` takes on that store.
Outside the workspace (its own `[workspace]` table); it links the store
crate by path and calls only its public API.

Hypothesis, stated before measuring: one tab's record takes well under
50 ms even at 113,000 items, and does not grow much with the store's
size. Refuted by a record of hundreds of milliseconds, or by a time that
grows in proportion to the whole store.

## What it does

`src/main.rs` takes the synthetic worlds `tools/ask-times.py` writes
(`~/.cache/acq-investigation/worlds/w<n>/`) and never writes to them:
each case runs on a fresh copy of the world's `mock/` files under
`--scratch`, removed at the end. The bodies are the world's own, from its
`responses.jsonl`. Every world's tabs hold 100 items each (226, 440 and
1,130 tabs), so the typical tab and the largest are one size; a full quad
tab of 576 items (24 by 24, the most a regular tab holds), made of the
world's own bodies under fresh ids, stands in for a large tab.

Each case, at each size, on its own copy: one record after an open
("first after open"), then `--reps` more on the same connection.
`Instant` around the `record` call alone, its commit included. Every
record's `Ingest` is checked to be what the case says, or the run fails.

- **unchanged**: a tab the store holds, its same body again.
- **every item changed**: the same tab, every item's mod numbers moved
  (or, for an item with no number in its lines, a note no world writes),
  distinctly each rep, so every item is `changed`.
- **every item replaced**: the same tab, every item under a fresh id, so
  every item is `added` and the old ones `removed`.
- **new tab**: a tab id the store has never seen, items under fresh ids.

Then a short-lived process's share, `--reps` + 1 times: open, one record
of the world's tab, close (the last connection's close checkpoints the
WAL into the file and removes it), each timed apart. And a probe of the
scratch disk apart from SQLite: `sync_data` of a fresh 4 KiB file.

`--cache warm` reads each copy through once before timing, so the OS page
cache holds it, as it holds a store in daily use. `--cache cold` (the
default) leaves the copy as `std::fs::copy` made it: on btrfs that is a
reflink (`filefrag` shows the extents `shared`), a new inode with nothing
in the page cache, so its first reads go to the disk.

## Running it

```sh
cargo build --release --offline \
  --manifest-path audits/hindsight-2026-12/poc/ingest/Cargo.toml \
  --target-dir ~/.cache/acq-investigation/target-poc
W=~/.cache/acq-investigation/worlds
~/.cache/acq-investigation/target-poc/release/ingest \
  --scratch ~/.cache/acq-investigation/ingest-scratch --cache warm \
  $W/w22600 $W/w44000 $W/w113000
```

About 17 s for the three worlds; progress on stderr, the tables on
stdout. `--reps N` (30), `--opens N` (20), `--keep` (leave the copies).
`--scratch` decides the disk: a tmpfs one hides every fsync.

## What it measured, 2026-12-03

One machine: Linux 7.3.6 (Fedora 45), Intel Core Ultra 7 270K Plus, 30 GB
RAM, nothing else running. Store copies on `/home`: btrfs
(`compress=zstd:1`, CoW) on an NVMe SSD (SHGP31-2000GM), the filesystem a
user's store lives on here. `sync_data` of a 4 KiB file there: median
0.55 to 0.66 ms, first 2 to 3.3 ms. The store's own settings: WAL,
`synchronous=NORMAL` (a commit writes the WAL and does not fsync; a
checkpoint, every 1,000 WAL pages by SQLite's default, fsyncs the WAL and
the file). Store at `e07081d7`.

### `Store::record`, warm page cache, NVMe

Milliseconds; median, p95 and max over the 30 records after the first.
"WAL frames" is the pages the first record appended (4 KiB each).

| Items in store | Case | Tab items | First after open | Median | p95 | Max | WAL frames |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 22,600 | unchanged | 100 | 4.30 | 2.64 | 3.83 | 6.53 | 38 |
| 22,600 | every item changed | 100 | 6.24 | 3.85 | 4.63 | 10.32 | 51 |
| 22,600 | every item replaced | 100 | 5.45 | 4.15 | 10.20 | 10.47 | 101 |
| 22,600 | new tab | 100 | 5.51 | 4.10 | 9.32 | 12.19 | 67 |
| 22,600 | unchanged | 576 | 20.74 | 17.43 | 21.81 | 22.82 | 271 |
| 22,600 | every item changed | 576 | 28.27 | 27.16 | 32.75 | 33.63 | 300 |
| 22,600 | every item replaced | 576 | 30.11 | 32.00 | 37.65 | 42.94 | 580 |
| 22,600 | new tab | 576 | 25.87 | 25.55 | 34.99 | 37.27 | 333 |
| 44,000 | unchanged | 100 | 5.96 | 3.54 | 7.56 | 7.83 | 71 |
| 44,000 | every item changed | 100 | 8.58 | 5.62 | 11.65 | 11.67 | 82 |
| 44,000 | every item replaced | 100 | 6.07 | 4.81 | 12.51 | 15.25 | 154 |
| 44,000 | new tab | 100 | 6.75 | 4.81 | 11.39 | 12.15 | 96 |
| 44,000 | unchanged | 576 | 21.07 | 17.73 | 22.22 | 23.38 | 267 |
| 44,000 | every item changed | 576 | 28.26 | 26.92 | 34.81 | 37.35 | 300 |
| 44,000 | every item replaced | 576 | 30.46 | 32.10 | 36.72 | 38.23 | 587 |
| 44,000 | new tab | 576 | 26.60 | 25.47 | 34.14 | 35.40 | 329 |
| 113,000 | unchanged | 100 | 5.32 | 3.44 | 4.25 | 8.64 | 53 |
| 113,000 | every item changed | 100 | 6.96 | 5.11 | 5.97 | 12.55 | 65 |
| 113,000 | every item replaced | 100 | 5.93 | 4.63 | 10.00 | 10.18 | 128 |
| 113,000 | new tab | 100 | 5.63 | 4.37 | 10.69 | 13.13 | 84 |
| 113,000 | unchanged | 576 | 22.15 | 18.02 | 22.96 | 23.45 | 267 |
| 113,000 | every item changed | 576 | 29.02 | 26.62 | 33.19 | 33.24 | 297 |
| 113,000 | every item replaced | 576 | 29.43 | 31.82 | 36.95 | 41.38 | 591 |
| 113,000 | new tab | 576 | 31.59 | 25.83 | 32.07 | 32.25 | 340 |

A second warm run gave the same medians within 0.85 ms (within 0.07 ms
for the 100-item tab); its largest max was 41.78 ms (113,000, replaced,
576), and a 100-item tab's 16.35 ms (113,000, new tab).

### The first record after an open, three conditions, 113,000 items

| Case | Tab items | tmpfs | NVMe, warm | NVMe, cold |
| --- | ---: | ---: | ---: | ---: |
| unchanged | 100 | 3.78 | 5.32 | 26.69 |
| every item changed | 100 | 5.46 | 6.96 | 35.71 |
| every item replaced | 100 | 4.37 | 5.93 | 20.37 |
| new tab | 100 | 4.29 | 5.63 | 16.52 |
| unchanged | 576 | 18.20 | 22.15 | 20.80 |
| every item changed | 576 | 25.93 | 29.02 | 28.22 |
| every item replaced | 576 | 26.17 | 29.43 | 30.81 |
| new tab | 576 | 24.09 | 31.59 | 41.80 |

(The 576-item tab's cold column is less cold: its setup record ran on the
copy, through another connection, before the timed open.) On tmpfs the
medians after the first are within 0.2 ms of the NVMe ones for the
100-item tab and 1 to 5 ms under them for the 576-item one; its max sits
within 2.3 ms of its median, where the NVMe's for the 100-item tab
reaches 2 to 3 times it.

### A short-lived process: open, one record, close

The world's 100-item tab, NVMe, warm. Median / p95 / max over 30 reps,
ms.

| Items in store | Case | Open | Record | Close | Total |
| ---: | --- | ---: | ---: | ---: | ---: |
| 22,600 | unchanged | 0.20 / 0.43 / 1.17 | 4.16 / 5.77 / 6.53 | 2.48 / 3.06 / 5.43 | 6.88 / 9.69 / 9.80 |
| 22,600 | every item changed | 0.25 / 0.49 / 0.72 | 6.69 / 7.67 / 8.54 | 2.81 / 3.52 / 3.72 | 9.74 / 10.94 / 12.34 |
| 44,000 | unchanged | 0.20 / 0.24 / 0.31 | 5.13 / 5.66 / 5.71 | 2.94 / 4.09 / 8.31 | 8.22 / 9.26 / 13.65 |
| 44,000 | every item changed | 0.21 / 0.28 / 0.35 | 7.12 / 7.93 / 10.97 | 3.00 / 3.78 / 8.96 | 10.44 / 14.61 / 16.16 |
| 113,000 | unchanged | 0.19 / 0.22 / 0.22 | 5.04 / 5.42 / 5.47 | 2.79 / 3.56 / 3.98 | 8.15 / 8.84 / 9.35 |
| 113,000 | every item changed | 0.20 / 0.22 / 0.24 | 6.78 / 7.31 / 9.36 | 2.95 / 4.49 / 8.39 | 9.94 / 12.57 / 15.43 |

On tmpfs the same totals are 3.0 to 5.8 ms (close 0.07 to 0.10 ms): on
the NVMe the close's checkpoint fsyncs, and so, it appears, does the first
commit into a fresh WAL. With the copy cold, the first rep's record was
19 to 39 ms.

### `Store::open`

Median of 19 opens after the first: 0.10 to 0.12 ms at every size, warm
or on tmpfs; the first open 0.26 to 0.35 ms warm, 0.78 to 1.94 ms cold.

## What it says

The hypothesis held. No record took 50 ms: the largest was 42.94 ms, a
576-item tab whose every item was replaced; a 100-item tab's largest was
16.35 ms warm, and 39.26 ms as the first record on a cold copy. From
22,600 to 113,000 items (5 times) the 100-item tab's median grew 7 to
33% (2.64 to 3.44 ms unchanged, 3.85 to 5.11 ms changed, 4.10 to 4.37 ms
new tab) and the 576-item tab's −2 to +3%: the cost follows the tab,
about 30 µs an unchanged item and 44 to 56 µs a changed, new or replaced
one, not the store.

What surprised: an unchanged tab costs two thirds of a changed one and
writes 38 to 71 WAL pages, since every item's row is rewritten to stamp
the response that saw it. The tail is the disk's: a checkpoint every
1,000 WAL pages fsyncs inside the commit that crosses it, and a cold page
cache made the first record 2 to 5 times a warm one's (13 to 36 ms for
100 items).

Not measured: a cold page cache made by dropping caches (needs root; the
reflinked copy is the stand-in), another OS or disk, a store whose WAL a
crashed process left behind, a contended lock, or tabs with socketed
items (these worlds hold none).
