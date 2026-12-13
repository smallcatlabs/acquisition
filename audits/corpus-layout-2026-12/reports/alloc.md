## alloc: why a reloading process keeps memory, and which allocation shape gives it back

Goal: C229 counts memory after many reloads, so the new layout has to come back to about one corpus after any number of reloads. I changed nothing tracked. I added no example file to the repo. All programs are standalone projects in scratch with their own target dirs. Every run is single, 40 loads unless noted, macOS 27.2.1 on this Mac. I held the big-run lock for every w113000 run and every shape run, and I am not holding it now.

### The measurement itself is misleading (this changes how the audit should be read)

`footprint` (phys_footprint) counts no page that the allocator has marked reusable, even after that page holds live data again. So footprint can fall below the live heap.
- **owner, system allocator, load 3 (measured):** footprint 102 MB, vmmap dirty 389 MB, zones allocated 284 MB. The footprint JSON puts 489 MB of the Malloc Small zone under "reclaimable" while the live corpus sits in it.
- **Consequence:** the audit's "least" readings (100 MB at owner, "given back to under one corpus") are a ledger artefact, not memory given back.
- **Same artefact under `MallocLargeCache=0` / `MallocSpaceEfficient=1`:** footprint reads 14–23 MB with a 330–830 MB live heap.

So I report vmmap TOTAL dirty beside footprint. Dirty is an upper bound because it also counts free pages marked reusable. Zones allocated is the live heap.

### 1. What is retained today (owner, w113000)

| Run | Footprint first/least/most/last, MB | Dirty first/least/most/last, MB | Zones allocated, MB |
| --- | --- | --- | --- |
| owner, my copy of the reload mode | 326/102/1,220/1,046 | 327/327/1,718/1,503 | 284→328 |
| w113000 | 745/271/2,056/1,475 | 745/745/3,221/2,684 | 681→828 |

The owner footprint figures reproduce the audit's 327/100/1,215/969 (measured).

**What sits in that memory (measured):**
- **Owner:** "Malloc Large (empty)" grows 215 → 447 → 829 → 983 MB at loads 2/10/20/40, all dirty and none reclaimable. It is the bulk of the growth and real kept memory. The small zone keeps a further ~500 MB, marked reclaimable.
- **w113000:** Large (empty) reaches 1,503 MB.

**Size threshold (probe, measured):** blocks up to 2 MB land in Malloc Small, and 4 MB blocks land in Malloc Large.

**Which allocations (traced with an interposer that records every allocation of 8 KB and up with its stack; `runs/owner-trace.txt`, `runs/w113000-trace.txt`):**
- **The `all` load (the derived path) is the source.** Per load it allocates 343 MB at owner and about 770 MB at w113000 in blocks of 4 MB and up, all freed before the next load:
  - `Vec<Held>::grow_one` in `Store::read_corpus_of` → `Corpus::read`: a push-grown doubling chain of 14–15 reallocations, 224 MB a load at owner (largest 112 MB) and 449 MB at w113000 (largest 224 MB).
  - Two `corpus::timed`/`Gathered` vectors in `Corpus::read`: 77 + 38 MB at owner, 195 + 98 MB at w113000.
  - Smaller: a 10–26 MB vec in `Corpus::read`, and hash-map rehashes of 3–6 MB.
- **The `live` load (from the kept file) has almost no large blocks.** At owner, ≈95 MB in blocks of 8 KB and up, nearly all under 1 MB. The largest site is the kept blobs from `acquisition_store::derived::Store::kept` in `gather_kept`: 1,155 blobs, median 20 KB, up to 0.93 MB.

**Which pattern causes the growth (measured in the model):**
- **Repeated realloc-doubled growth leaks:** one 64 MB Vec grown by push per reload adds about 67 MB of Large (empty) every reload, linearly. That is 2,470 MB of Large (empty) and 3,543 MB dirty after 40 reloads, with 185 regions.
- **The same 64 MB allocated at its exact size each reload stays bounded:** +107 MB, flat.
- **Inferred:** the realloc chain is what the large cache never reuses, and it explains the more-than-proportional growth at a million.

### 2. Allocator or pattern? Both, but the pattern decides

| World | Allocator / knob | Footprint first/least/most/last, MB | Dirty most, MB | What it means |
| --- | --- | --- | --- | --- |
| owner | mimalloc | 313/313/576/527 | 576 | 1.76× the larger corpus (328 MB) |
| owner | mimalloc + `mi_collect(true)` after each load | 292/292/349/349 | 349 | 1.06× |
| w113000 | mimalloc | 716/716/1,373/1,183 | 1,396 | 1.66× (corpus 828 MB) |
| w113000 | mimalloc + `mi_collect` | 685/685/839/839 | 839 | 1.01× |
| owner | system, `MallocLargeCache=0` | footprint unreliable (19) | 349 | 1.06× |
| w113000 | system, `MallocLargeCache=0` | footprint unreliable | 859 | 1.04× |
| owner | system, `MallocSpaceEfficient=1` | footprint unreliable | 343 | about one corpus |

All rows are measured. For the mimalloc rows, the corpus size is taken from the system-allocator run's zones, because mimalloc is not a malloc zone.

These made no difference or made it worse at owner (dirty most, MB, measured):
- `MallocMediumZone=1`: 1,503
- `MallocAggressiveMadvise=1`: 1,611
- `MallocNanoZone=0`: 1,611
- `MallocDeferredReclaim=0`: no change in the probe
- `malloc_zone_pressure_relief(NULL, 0)` after each load: worse, 2,166 footprint and 1,933 dirty

I found the knob names by grepping the shared cache. `MallocLargeCache` is undocumented in `man malloc`.

**Probe (measured):** after freeing 128 MB of 256 KB–16 MB blocks, the system allocator kept all of it for 10 s and after relief. mimalloc also kept it while idle, until `mi_collect`, then returned everything.

### 3. Does the proposed shape give memory back?

Model: N immutable buffers, about 420 MB in total, plus 50 MB of 256 KB table chunks that survive and grow by one chunk a reload. Corpus 472→482 MB. All rows measured.

| Variant | System: dirty most / footprint last, MB | mimalloc: footprint most / last, MB |
| --- | --- | --- |
| owner mix, drop old first | 615 / 155 | 600 / 596 |
| owner mix, build new while old alive | 1,074 / 230 | 1,048 / 1,040 |
| owner mix, carry 95% by Arc | 591 / 591 | 591 / 591 |
| synthetic, drop old first | 574 / 574 | 536 / 536 |
| synthetic, build while old alive | 1,074 / 1,082 | 1,000 / 992 |
| synthetic, carry 95% by Arc | 599 / 599 | 556 / 556 |

- **Every variant is flat after the first few reloads.** No growth was seen with either allocator: the shape, with buffers under 2 MB and no realloc-grown large vectors, does not reproduce the leak.
- **Building while the old is alive keeps the 2× peak forever** with both allocators. That costs 1.0 GB here, and 2× is already over C229's budget at a peak anyway.
- **Drop-first and carry-over sit at 1.1–1.3×.** Part of that is the 10 MB of table growth and bookkeeping I did not count in "corpus".

Cures on the system allocator, build-while-alive (dirty most, MB, measured):
- **Arena per generation** (4 MB mmap chunks, unmapped on drop): 495 owner, 487 synthetic, about 1.03×. This is the best result. But with 95% carry-over it reaches 1,288, because the carried buffers pin every old arena. An arena only works for a whole replace.
- **mmap for buffers of 16 KB and up:** 571 synthetic (good), 925 owner (the small buffers still sit in the small zone). The 64 KB cutoff gives 1,074 owner, no help.
- **`MallocLargeCache=0`:** 595 owner, 573 synthetic, and it also neutralises the doubling scratch (595 vs 3,543).
- **`malloc_zone_pressure_relief`:** no effect.
- **mimalloc with `mi_collect`** (build-while-alive owner): 695.
- **Doubling-grown buffers (`--grow`):** 1,288 under both allocators, still bounded.
- **The 64 MB doubling scratch under mimalloc:** bounded at 1,181. **Under the system allocator:** linear, 3,543.

### 4. Linux glibc and Windows (not measured; from documented behaviour)

- **glibc:** blocks of 128 KiB and up are mmapped. But the threshold rises dynamically to the size of the largest freed mmapped block, up to 32 MiB on 64-bit. So after one reload frees its big vectors, the next reload's 1–32 MB blocks come from the heap and stay there.
  - Free space is trimmed only from the top of the main arena (above M_TRIM_THRESHOLD). Holes inside the heap, and the per-thread arenas that decode workers create, are kept until `malloc_trim(0)`, which madvises free pages.
  - Expected: today's doubling vectors retain memory on Linux too, but bounded near the peak. The buffer shape behaves as on macOS (bounded by the peak).
  - Setting M_MMAP_THRESHOLD explicitly disables the dynamic rise. `malloc_trim` after a drop returns memory.
- **Windows:** Rust's System allocator uses HeapAlloc on the process heap. Blocks over about 508 KB on x64 go straight to VirtualAlloc and are released on free. Smaller frees go to the LFH and segments, which decommit free blocks above HeapDeCommit thresholds.
  - Expected: neither the large-block leak nor the doubling leak happens. Small-block fragmentation stays bounded by the peak.

### Recommendation

1. **Shape, not allocator, is what gives memory back.**
   - Replace a corpus in place:
     - Drop the old one before building, or carry unchanged location buffers over by Arc.
     - Never hold two whole corpora at once.
   - Allocate each buffer at its exact final size.
   - Never let a corpus-sized vector grow by push or realloc on any reload path. Precount, use `with_capacity`, or use chunked tables, which the proposed tables already are.
   - Today's `Vec<Held>` and the `Gathered` vectors break this rule. Fixing them, even before #202, should remove most of the growth (inferred from the model; not run on the real code).
2. **An arena per generation is the strongest structural cure** for a whole replace: 1.03×, independent of the allocator. It conflicts with carry-over, so choose by whether reloads mostly carry over (landings) or mostly replace (realm or membership switch). A hybrid is possible: an arena for a fresh load, Arcs for an advance.
3. **Allocator:**
   - Once the shape holds, an allocator change is helpful but not needed: shape runs were flat under both allocators.
   - It is a cheap safety net against a future realloc-grown big vector. mimalloc keeps both today's code and the bad pattern bounded: 1.66–1.76× today, 1.0× with `mi_collect(true)` after a corpus drop.
   - `MallocLargeCache=0` also works on macOS, but it is an undocumented knob, environment-only, and it wrecks the footprint ledger. I would not rely on it.

### What I could not determine

- Why the large cache never reuses a realloc chain while an exact repeat stays bounded. That is libmalloc-internal; I did not read its source.
- How much of the "reclaimable" small-zone memory is truly free and how much is live but mis-accounted. So the true cost lies between footprint and dirty, except where the two agree.
- Real-code confirmation that precounting `Vec<Held>` alone removes the growth (I did not edit the code).
- The million: not run.

### Principles applied

- **Explain the Number:** the footprint figure was checked against vmmap dirty and the zones, which is how the ledger artefact turned up.
- **Build the Lever:** an allocation tracer, a checkpoint driver and a parameterised model program.

### Scratch paths

Root: <scratch>/alloc/

- **Programs:**
  - <scratch>/alloc/reloadx/src/main.rs (the reload mode; builds as system, mimalloc or tracer)
  - <scratch>/alloc/shape/src/main.rs (the shape model and the probe)
  - binaries in <scratch>/alloc/bin/
- **Tools:**
  - <scratch>/alloc/drive.py
  - <scratch>/alloc/summarize.py
  - <scratch>/alloc/analyze.py
- **Run scripts:** q2-owner.sh, q2-113.sh, q3.sh, q3-base.sh and q3-cures.sh, in <scratch>/alloc/
- **Readings:**
  - <scratch>/alloc/runs/ (owner-* and w113000-* jsonl, each with a .raw directory of vmmap and footprint files)
  - <scratch>/alloc/runs/q3/ (shape runs)
  - <scratch>/alloc/runs/probe/
  - traces: <scratch>/alloc/runs/owner-trace.txt and <scratch>/alloc/runs/w113000-trace.txt
- **Target dirs:** ~/.cache/acq-investigation/alloc-target and ~/.cache/acq-investigation/alloc-target-shape
