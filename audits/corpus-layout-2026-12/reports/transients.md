## transients: what a landing, an ask and a load allocate and let go

`roadmap/briefs/layout-4t.md`, decision 1: the record this step's changes
are read against. "Before" is `0e86759c8` (row 4's code), "After" is the
step's last code commit. Bytes are decimal (1 MB = 10^6 B). One machine:
the owner's MacBook Air (`STEPS.md`'s first paragraph).

### How it was read

By an allocation tracer outside the tree: a C library interposed with
`DYLD_INSERT_LIBRARIES` over `malloc`, `calloc`, `realloc`,
`posix_memalign` and `free` in the release `corpus-bytes` example, which
attributes each block to its call site (24 return addresses, by the frame
pointers) and keeps, for each site, the bytes it allocated, the bytes it
holds live, and those it held at the process's peak. A phase ends where
the example passes a checkpoint under `--hold`: the driver signals the
tracer, which writes the phase and starts the next. A phase's "peak over
its start" is the live bytes at its highest (within 1 MB) less those at
its start, by site; "allocated" counts every block, a `realloc` as a new
block. A `realloc` chain shows as many blocks of one site. Blocks of
256 KB or more are counted apart: at the million they are four times the
size, and blocks of about 4 MB and up are what macOS's allocator keeps as
"Malloc Large (empty)" (`reports/alloc.md`). The tree ships no allocator
and counts nothing (C213, one program declares an allocator; decision 8);
the tracer is scratch, kept with its driver at
`~/.cache/acq-investigation/layout-4t/tools/` (`tracer.c`, built with
`clang -O2 -dynamiclib -o tracer.dylib tracer.c`; `run.py`, `table.py`).

The world is a quarter of the million: `owner-250000`, 250,000 items in
18,132 locations, made as `owner-1000000` is
(`measure.py world owner-250000`), under
`~/.cache/acq-investigation/layout-4t/worlds`. With `W` that world and
`T` the tools' folder, each phase was read so:

```sh
python3 -I $T/run.py out/load load $W -- load                     # a whole load, from the kept file
python3 -I $T/run.py out/land landing $W --responses $W/responses.jsonl --landings 4 --idle -- landing
python3 -I $T/run.py out/ask ask $W --ask all -- all              # each ask, `asks()` in the example
python3 -I $T/table.py out/land 3                                 # a phase's table: the second landing
```

The dirty bytes beside them are `measure.py reload owner-250000` (the
yardstick's `reload` step: 40 reloads, 40 landings beside `empty` and
idle, the worst beside `empty` and idle), cut by `$T/sumreload.py` from
its `reload.jsonl`; at the million they are row 4's.

### Before: where the bytes go

**The dirty bytes.** At `owner-250000`, at the most (MB): the reloads 290
(zones 99, Malloc Large empty 106); a landing beside `empty` 707 (zones
132, Large empty 501), idle 551 (115, 372); the worst beside `empty` 802
(205, 501), idle 569 (197, 295). At `owner-1000000` (row 4), a landing
idle reads zones of 418 MB and Large empty climbing 84 MB a landing to
971, dirty 1,611; beside `empty`, Large empty is 1,718 from the second
landing on. **The live bytes do not grow: what grows is the large blocks
the allocator keeps.** Each landing frees blocks of megabytes, many of
them the steps of a vector grown by pushing, whose sizes the next landing
does not ask again, and an ask answering in a loop beside it does the
same, many times a landing.

**One landing of one tab** (idle, the second landing; at the quarter):
peak 54.5 MB over its start, 217.0 MB allocated, 100.5 MB of it in 66
blocks of 256 KB or more. Its largest lines:

| Call site (innermost first) | Peak over start, MB | Allocated, MB | In blocks of 256 KB or more, MB (count) |
| --- | ---: | ---: | ---: |
| L1 the pricing frame's tabs, collected twice by pushing (`snapshot::read_pricing_tabs`) | 7.6 | 29.1 | 26.4 (10) |
| L2 the header's locations, pushed (`corpus::read_locations`) | 0.0 | 18.5 | 18.0 (5) |
| L3 the frame's listing entries parsed whole to keep `metadata` (`pricing_tab`, its JSON and clones) | 17.2 | 53.0 | 0.0 (0) |
| L4 the plan's maker over the whole frame (`Frame::new`) | 8.7 | 10.1 | 9.5 (3) |
| L5 a holding's columns in `gather_kept` (numbers, digests, carried, keys, found) | 3.7 | 9.4 | 8.3 (7) |
| L6 the holdings, collected by pushing (`corpus::read_holdings`) | 0.0 | 7.9 | 7.4 (4) |
| L7 the location table, the header's rows cloned (`table_of`) | 7.2 | 7.2 | 7.2 (2) |
| L8 the characters of the frame, their fetched bodies parsed (`read_characters`) | 4.6 | 7.2 | 0.0 (0) |
| L9 the read's by-item columns, made twice (`Corpus::read`'s `of_item` and `Form::of`'s) | 3.9 | 3.9 | 3.9 (1) |

Of the 217 MB, about 120 MB is the pricing frame (L1, L3, L4, L8): every
tab of the largest league and every character read and made into the
plan's maker, for one tab's prices.

**A whole load from the kept file** (the worst's last landing is one):
peak 143.7 MB over nothing, of which 92.5 MB is the corpus it ends with;
2,282 MB allocated, 287.9 MB in 512 blocks of 256 KB or more.

| Call site (innermost first) | Peak over start, MB | Allocated, MB | In blocks of 256 KB or more, MB (count) |
| --- | ---: | ---: | ---: |
| L10 the kept bytes' decode into the structs (`read_kept`, `Kept`) | 0.0 | 993.7 | 0.0 (0) |
| L11 the kept blobs handed over and copied (`gather_kept`'s closures) | 1.7 | 668.5 | 112.4 (288) |
| L12 a location's `Vec<Kept>` grown by pushing (`read_kept`) | 0.0 | 56.6 | 56.6 (96) |
| L13 the bodies made (the corpus itself) | 58.3 | 65.6 | 2.4 (9) |
| L1, L2, L4, L5, L7 as in a landing | 27.2 | 71.5 | 68.7 (30) |

The frame (L1, L3, L4, L8; about 38 MB live) is read after every body
is made, so it stands on top of the whole new corpus; beside a landing's
earlier corpus that is two corpora and a frame.

**Each ask** (`asks()`, at the quarter, each once over the held corpus):

| Ask | Peak over start, MB | Allocated, MB | In blocks of 256 KB or more, MB (count) |
| --- | ---: | ---: | ---: |
| `empty` | 14.9 | 65.4 | 43.4 (22) |
| `line` | 2.0 | 30.7 | 2.3 (2) |
| `total` | 5.2 | 461.8 | 14.7 (40) |
| `facts` | 4.1 | 15.4 | 4.3 (5) |
| `pattern` | 2.0 | 46.8 | 3.3 (5) |
| `counted` | 16.4 | 49.6 | 30.5 (17) |
| `priced` | 2.0 | 3.7 | 2.3 (2) |
| `sorted` | 2.0 | 31.5 | 2.3 (2) |
| `named` | 44.1 | 77.9 | 40.8 (19) |

The first ask's phase also holds the example's own `gone` line, which
reads the header (16.1 MB, 5 blocks); no ask does. The lines the asks
share, and `named`'s own:

| Call site (innermost first) | Peak over start, MB | Allocated, MB | In blocks of 256 KB or more, MB (count) |
| --- | ---: | ---: | ---: |
| A1 the matches, each a `(usize, Vec<Outcome>)`, pushed a run and joined by extending (`Matching::join`), in `empty` | 8.7 | 18.0 | 17.7 (7) |
| A2 each item's truth, pushed (`evaluated`), in `empty` | 4.1 | 16.8 | 0.0 (0) |
| A3 `named`'s order: a `Written` (two strings) a match, the order and its keys (`ordered`, `label`) | 29.3 | 33.0 | 14.0 (2) |
| A4 the rows' window and the subject (`answer`, `matched_on`) | 2.0 | 6.6 | 6.0 (5) |

`total` allocates most (461.8 MB) and keeps little: each line's text
tested by a pattern built per item (`bind::pattern_of`). The worst by peak
and by large blocks is `named` (44.1 MB, A3), the record's worst ask.

### What the fixed row holds

Of the owner's copy's 44,103 live items (`Fixed`, 184 B), the share that
has each field: every item has an id (all 64 hex digits), a base, a type
line, an icon, a container and a frame; `flags` 97.5%, `texts` 92.2%,
a cell 95.9%, `ilvl` and `item_level` 81.8%, `rarity` 81.0%, `descr`
76.0%, lines 70.5%, properties 66.4%, `requires` 43.8%, `reqlevel` 42.6%,
`name` 39.8%, `monster_level` 39.6%; `sockets` 15.3%, `socketed_in` and
its `holder` 4.1%, a stack 3.5%, `note` and `raw_note` 0.4%, an
unidentified tier 3 items; no item has `ages`, `unread`, `note_unread`
or a small number outside an `i32`. Both seen times fit 32 bits on every
item. The words: 6 containers, 10 frames, 4 rarities. Read by a test in
the crate over the copy's corpus, run once and not kept.

### The mechanisms, chosen through the calls and types there are

**Decision 2, a landing.** L2, L6 and L1's collections are made at their
size, never by pushing: the store's reads collect a statement's rows into
chunks of a fixed count and then into one allocation of their sum, so a
landing's large blocks are the same few sizes each time, which the
allocator reuses. L9 becomes one column: `Form::of` makes where each item
lies first, and the join asks through it. The frame (L1, L3, L4, L8) is
read for the holdings priced again alone:

- What a holding's prices rested on (`price::Rested`) becomes what the
  plan's reading of its container is a function of, the plan's own rule
  (`acquisition_plan::listing::Frame::container`, `tab_infos`,
  `tab_game_side`): the frame's realm and league, and the store's row of
  the tab and of its parent tab, every column the frame reads of each
  (`TAB_COLUMNS`); a character's id and whether it has a league.
- The store gains two reads (C108, what search needs): each live tab of
  a realm and league with a digest of those columns, streamed and
  checked to parse as the frame parses it, so a damaged row refuses as
  the whole frame did and nothing is held; and the frame narrowed to the
  tabs and characters named, with each tab's parent.
- A holding is carried where its rows' key, its place and that digest
  stand and the intent's buyout rows equal those it was priced under,
  which are read once a read, not once a league (they are one list);
  every other holding is priced, from a frame of it and its parents, in
  batches.

**Decision 3, an ask.** A1 and A2: a run's matches are numbers (`u32`,
the item's place in the corpus) and their outcomes one flat column, a
run's columns sized once by its items; the runs are joined into columns
of their sum, never by extending. A3: an order ranks numbers: each
distinct key (a name and type line, a base, a place) is made once and
ranked, and the matches sorted by their rank. Counts already pile by
bucket (`counts::field_table`); their per-match sum column is sized by
the matches.

**Decision 4, a load.** L12: a location's kept items are read into a
vector of their count. L11 and L10 are a batch, freed as each location is
made. The frame is read in batches of holdings after the bodies are made,
so what stands beside the corpus is a batch's frame, not the league's.
The header, the holdings and the location table are of their size (L2,
L6, L7).

**Decision 5, the fixed row.** From the counts above: `socketed_in`,
`holder`, `note`, `raw_note`, `note_unread`, `ages`, `unread` and
`sockets`, which few items have, go to a side column of the body found by
the item's row; rarity, frame and container are a byte, the vocabulary's
place, with one value that says the spelling is in the side column; the
two seen times are 32 bits with one value that says the same; the small
numbers hold the item level, the level requirement and the cell, and an
item with a stack or a tier is wide, as one outside `i32` is now.

### After

At `91347612d`, the step's last code commit, read as "Before" was, over
the same world.

| Phase | Before: peak over start / allocated / in blocks of 256 KB or more, MB (count) | After |
| --- | --- | --- |
| One landing (idle, the second) | 54.5 / 217.0 / 100.5 (66) | 18.6 / 81.8 / 48.1 (42) |
| A whole load from the kept file | 143.7 / 2,282 / 287.9 (512) | 128.7 / 2,024 / 222.8 (483) |
| `empty` (with the example's `gone` line) | 14.9 / 65.4 / 43.4 (22) | 14.3 / 33.0 / 21.0 (13) |
| `line` | 2.0 / 30.7 / 2.3 (2) | 4.2 / 32.3 / 2.3 (2) |
| `total` | 5.2 / 461.8 / 14.7 (40) | 7.3 / 463.6 / 14.7 (40) |
| `facts` | 4.1 / 15.4 / 4.3 (5) | 5.4 / 13.6 / 2.3 (2) |
| `pattern` | 2.0 / 46.8 / 3.3 (5) | 4.2 / 43.4 / 3.3 (5) |
| `counted` | 16.4 / 49.6 / 30.5 (17) | 6.4 / 14.5 / 10.3 (11) |
| `priced` | 2.0 / 3.7 / 2.3 (2) | 4.2 / 5.2 / 2.3 (2) |
| `sorted` | 2.0 / 31.5 / 2.3 (2) | 5.2 / 36.1 / 2.3 (2) |
| `named` | 44.1 / 77.9 / 40.8 (19) | 14.1 / 26.8 / 21.5 (18) |

An ask's peak of about 4 MB is now the subject's own columns, which the
tracer's 1 MB grain shows where before it fell under it; no ask holds
more than 15 MB at once.

What each change removed:

- **Decision 2** (`138e923ee`, `91347612d`): L1, L3, L4 and L8, the
  frame of the whole league, are gone from a landing; the frame is that
  of the holdings priced again, in batches (`Taker::price`,
  `Frame::item_in` now allocate 58 and 45 MB over a whole load and
  nothing that stays). L2 and L6 are made at their size; L5's columns,
  the location table's (L7) and the join's map by location are sized
  once by their count. L9 is one column. What is left of a landing is
  the header, the location table and the read's columns by location:
  one block of each size a landing, the same sizes each time.
- **Decision 3** (`203dc80ee`, `151edc034`): A1 and A2 are columns of
  numbers sized by their run, joined once; A3 is a rank by key numbers,
  the key a name's and a type line's places in the corpus's strings, so
  `named` groups the matches by number, makes a group's text once and
  compares groups to rank them, never a match's text (315 ms at the million before, 68 after).
- **Decision 4** (`1264fe77f`): L12 is gone (a location's items are read
  into a vector of their count); L11's copies are buffers the workers
  hand back. L10, the decode, still allocates 847 MB in small blocks over
  the load and holds 2.6 MB.
- **Decision 5** (`7bf1f545e`): the fixed row is 128 B, not 184: 56 MB
  less at the million, held.

**What is left at the million.** At `owner-1000000` the worst made to
happen beside `named` reads 1,074 MB dirty (`STEPS.md`, row 4t): the
zones hold 663 MB, which is the corpus before, the whole load after it
and the ask; "Malloc Large (empty)" holds 281 MB. The allocator keeps the
large blocks a landing and an ask free, as row 4 found, now of a few
sizes rather than every size. Decision 8's readings, the same `reload`
step at the same commit over a world made as `owner-1000000` (MB, dirty
at the most, with `footprint`'s peak beside it):

| Run | System allocator | `MallocLargeCache=0` | mimalloc, no collect |
| --- | ---: | ---: | ---: |
| reloads | 564 (410) | 324 (322) | 381 at the last (a first load derives, 2,313 peak) |
| a landing beside `empty` | 722 (675) | 404 (395) | 596 (596) |
| a landing beside `named` | 791 (701) | 434 (424) | 612 (612) |
| a landing, idle | 579 (495) | 377 (372) | 479 (479) |
| the worst beside `empty` | 988 (847) | 646 (541) | 795 (1,028) |
| the worst beside `named` | 1,074 (953) | 682 (569) | 811 (1,032) |
| the worst, idle | 830 (677) | 627 (517) | 700 (760) |

With the system allocator's large cache off, dirty is the zones plus
about 25 MB everywhere and every bar is met with room; mimalloc alone
meets dirty but its footprint's peak passes 1,000 at the worst. The
mimalloc build is a scratch copy of the tree whose example declares it
(`~/.cache/acq-investigation/layout-4t/spike-mi`); the tree ships
neither.

### The allocator, six ways

The owner ruled the allocator in play (#202, 2026-12-13), so it was
measured before it was changed. At `owner-1000000`, one scratch clone at
`0ec329767` and clones of the worlds under
`~/.cache/acq-investigation/layout-4t-alloc/`, each arrangement one run
alone on a settled machine under `caffeinate`, one take each;
`sum.py <arrangement> [world]` there reprints each figure. Cells are MB,
dirty bytes at the most and the process's peak footprint; nothing was
swapped. The asks are warm medians in ms.

| Arrangement | Reloads | A landing beside `named` | The worst beside `empty` | The worst beside `named` | `empty` · `counted` · `scoped` · `named` · `pattern` | A kept load |
| --- | --- | --- | --- | --- | --- | --- |
| 1. The system's allocator, as shipped | 578 / 407 | 814 / 756 | 736 / 867 | 811 / **1,006** | 12.0 · 22.9 · 31.4 · 70.0 · 198 | 6,427 ms, peak 550 |
| 2. The system's, `MallocLargeCache=0` in the environment | 323 / 329 | 435 / 421 | 655 / 530 | 683 / 556 | 15.4 · 26.4 · 36.1 · 76.4 · 193 | 6,472 ms, peak 507 |
| 3. The system's, `malloc_zone_pressure_relief(NULL, 0)` after a corpus replaces another | 619 / 404 | 795 / 745 | 736 / 860 | 812 / 969 | not run | not run |
| 4. mimalloc, the workspace's | 393 / 828 | 605 / 611 | 798 / **1,037** | 802 / **1,022** | 11.6 · 22.3 · 27.2 · 70.0 · 194 | 5,991 ms, peak 536 |
| 5. mimalloc, `mi_collect(true)` at the same point | 354 / 782 | 591 / 591 | 783 / **1,038** | 818 / **1,028** | not run | not run |
| 6. mimalloc, its purge delay 0 | 354 / 695 | 454 / 539 | 693 / **1,019** | 682 / 982 | 13.2 · 23.9 · 30.0 · 71.5 · 180 | 6,067 ms, peak 541 |

- **Only the second meets every bar,** at `w1000000` too (reloads 388 /
  373; the worst beside `named` 825 / 792). A program cannot set that
  variable for itself before it starts: it would start itself again
  with it set, or a launcher would. It does nothing off macOS, and the
  small asks cost 10 to 30% more under it.
- **The pressure relief frees nothing:** 0 bytes on each of 73 calls.
- **mimalloc does not hold the bar.** Its dirty bytes are lower and its
  peak is higher than the system's in every reading, a collect lowers
  no peak, and a purge delay of 0 leaves the worst inside the noise of
  one take. Its heap is not in malloc's zones: `vmmap` shows it as
  "IOAccelerator", the name of the VM tag mimalloc gives its memory.
- **`acq web` allocates through mimalloc (C213),** so the fourth row is
  nearer what that program does than the yardstick's, which reads an
  example on the system's allocator. No row of `STEPS.md` reads `acq
  web`, `acq-mcp` or the desktop window themselves.
- **One take each.** The control's worst beside `named` read 811 /
  1,006 here and 1,074 / 934 in row 4t: the worst dirty and the worst
  peak trade places between takes. `ru_maxrss` reads higher than
  `footprint`'s peak: 835 against 556 at the second arrangement's
  worst.

What it decides: no allocator is changed. What is over the bar is what
a whole load frees in large blocks, and the next step makes that load
anew.
