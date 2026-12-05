# Hindsight: a first-principles investigation, 2026-12-02

The record behind branch `hindsight` (`roadmap/briefs/hindsight.md` is
the programme it led to). One session studied the workspace at
`c235d676` as an outsider, then measured three ideas with prototypes
outside the tree. Nothing here reached GGG, and no real store was read:
the machine held none. Every number below was taken on a 24-core Linux
machine with other work running, release builds, and is a ratio to be
re-measured, never a budget.

The commit hashes cited here and under `poc/` are branch `hindsight`'s
own. The branch landed on `main` with new ones, and some of the
commits cited were folded into one there; the tag `hindsight-end`
keeps them all.

## What was found

- **GGG sets the pace, and nothing else does.** The stash policy is
  `15:10:60, 30:300:300` with hidden 5 s and 60 s buckets: about 30
  fetches in 361 s. The owner's full Standard refresh was 3,058 sends in
  about 10.5 hours (`RUN-LEDGER.md`, 2026-11-18).
- **The daemon costs code, not time.** Spawn plus handshake 58 ms, a
  round trip 2 to 4 ms, 10 MB idle. What exists only because it is a
  separate process (socket, handshake, replacement, lifecycle, persisted
  jobs) is roughly 10,000 production lines and 12,000 test lines.
- **Every ask derives the whole corpus.** A CLI ask reads and derives
  every item body; a resident frontend does it again whenever one tab
  lands.
- **A budget refuses a plan whole, and a plan is in listing order.**
  There is no way to spend thirty requests on the thirty tabs most
  likely to have changed.

## What was measured

Synthetic worlds: 8,028 real-shaped item bodies from
`search/pseudo-stats/data/bodies.json`, tiled with fresh ids and
jittered numbers, ingested through `Store::record`.

**Derive once** (`poc/proj`): a columnar segment per tab in a cache
file, keyed by what it was derived from. Its totals equal `acq
search`'s on all five asks at all three sizes. Whole process, start to
exit:

| Items | `acq search` | Prototype | Memory | Prototype |
| ---: | ---: | ---: | ---: | ---: |
| 22,600 | 501–532 ms | 2.2–5.8 ms | 236 MB | 8–13 MB |
| 44,000 | 959–1,019 ms | 3.0–10.7 ms | 442 MB | 10–20 MB |
| 113,000 | 2,504–2,644 ms | 6.2–24.2 ms | 1,097 MB | 16–38 MB |

One landed tab re-derived in 0.7 to 1.4 ms; every segment built from
nothing in 144 to 617 ms. The prototype's deriver is far thinner than
`derive.rs` and it answers five asks, not the language: the table shows
what leaving derivation out of an ask is worth, not what the finished
thing will cost.

**A limiter with no daemon** (`poc/nolimit`, 208 lines): an OS file
lock held across each send, limiter history in SQLite written before
the send leaves, the rotating refresh token spent only under the lock.
Seven processes against `poc/mock_ggg.py` (bucketed counting, time
divided by 20), two killed with SIGKILL mid-run:

| Run | Violations | Token collisions | Worst window of 30 |
| --- | ---: | ---: | ---: |
| shared lock and state, the last five runs | 0 | 0 | 29–30 |
| control: no bucket padding | 8 | 0 | — |
| control: no shared state | — | 185 | — |

Lock and admission cost 0.26 ms a send at the median. Linux, loopback
and a mock: it shows the shape can hold, and is no live run.

**Refresh order** (`poc/sim_refresh.py`): a simulation over assumed
behaviour, not a measurement. Of a day's touched tabs, an age-only
order fetched 9% the same day at 300 fetches a day; count-disagreement
first fetched 52 to 81%, by how often a change moves the listed count.
That rate is the owner's store's to say.

## Traps the prototypes met

- SQLite's first switch to WAL is a race no busy timeout covers: two
  processes opening a new file at once, and one fails. The store's
  `ensure_wal` knows it; the prototype crashed a worker before it made
  the file under the lock.
- GGG counts a hit for up to period plus bucket. Topping the local
  history up to the server's count over the bare period added phantom
  hits and wasted 40% of the budget; compare over the padded span.
- A read of one location must name `location_kind`, the live index's
  first column, or every read scans the table (a build of 113,000 items
  went from 97 s to 0.6 s).
- A monotonic `Instant` cannot be shared between processes. Linux has
  `CLOCK_BOOTTIME`; a reboot restarts it, so shared history needs the
  wall clock beside it.

## What an earlier review had already answered

`audits/whole-review-2026-11/PORTFOLIO.md`, "What died", weighed three
ideas this investigation also reached. Its reasons stand and change the
programme:

- **A persisted limiter history buys the daemon nothing**: the first
  probe of a lifetime reads GGG's own counters. So it is a means to
  sharing the limiter between processes, never a gain alone, and the
  report's "history lost on restart" overstated a fault.
- **A queue held only in memory breaks a promise**: a body that breaks
  the process must be sent once, which rests on a mark that outlives
  it. The wanted set this programme builds is durable and carries that
  mark.
- **A read-only SQL view re-decides the three-valued logic in every
  query.** The prototype's view matched the matched counts and silently
  dropped the undecided. It is held out of the programme.

## Running it again

The worlds and the timing of `acq search` are `tools/ask-times.py`,
which took the place of the investigation's generator, world writer and
timing script (`audits/hindsight-2026-12/poc/gen_corpus.py`,
`big-world.rs` and `bench_orig.py` at `34e4987c`). Its worlds are not
the ones measured above: its generator draws its numbers in one order
in every process, which the investigation's did not, and it prices an
eighth of the items. What it printed at each stage's close is
`ASK-TIMES.md`, beside this file.

`HINDSIGHT_DIR` (default `~/.cache/acq-investigation`) holds the build
outputs and worlds; the scripts are run with `python3 -I` from the
repository's root.

```sh
D=${HINDSIGHT_DIR:-$HOME/.cache/acq-investigation}; P=audits/hindsight-2026-12/poc
python3 -I tools/ask-times.py 44000
(cd $P/proj && CARGO_TARGET_DIR=$D/target-poc cargo build --release) && python3 -I $P/bench_proj.py 44000
(cd $P/nolimit && CARGO_TARGET_DIR=$D/target-poc cargo build --release) && python3 -I $P/trial_limiter.py shared 18431
python3 -I $P/sim_refresh.py
```

Every `acq` these run is in a mock world with no daemon reached
(`ACQ_PROVIDER=mock`, `ACQ_NO_SPAWN=1`, a store under `$D/worlds`).
