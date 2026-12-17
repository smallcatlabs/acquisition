# The prototype

A record, not a design. It was built to measure three ideas and is
kept so the numbers in `../README.md` can be taken again.

## `acquisition-pacing/`

The daemon's limiter (`src/limiter.rs`, copied whole from
`crates/acquisition-daemon/src/ratelimit/limiter.rs` at `cc7541aba`)
and the pure half of its header grammar (`src/policy.rs`) as a crate
with no I/O, and beside them:

| File | What it is |
| --- | --- |
| `src/interlock.rs` | The safety interlock: 163 lines of code that share only the parsed `Policy` with the limiter, and can only refuse |
| `tests/sim/model.rs` | A model of GGG's server, written from the ground-truth claims and nothing in the limiter |
| `tests/sim/mod.rs` | The seeded generator, the faults, the driver that calls the limiter in the choke point's order, and the checkers |
| `tests/sim/scope.rs` | The renderer that draws a run as a text timeline |
| `tests/simulation.rs` | The simulation as tests |
| `tests/timelines.rs` | Three scripted runs held as pictures |
| `tests/exhaustive.rs` | Every ordering of events in three small worlds, against the interlock alone |

It stands alone and is no member of the workspace. From this
directory:

```sh
cd acquisition-pacing
cargo test                                   # 1,000 seeds and the timelines
SIM_SEEDS=10000 cargo test simulation        # more worlds
SIM_SEED=47 SIM_MIXED=1 cargo test simulation -- --nocapture   # the mixed-scope defect
UPDATE_EXPECT=1 cargo test timelines         # redraw the pictures
EXH=1 cargo test --release exhaustive -- --nocapture           # about two minutes
```

`SIM_MIXED=1` lets the generator build a policy with both an `Account`
and an `Ip` rule. With it, some seeds fail by design: they show the
defect `../README.md` describes.

## `daemon-uses-kernel.patch`

The daemon's side of the extraction against `cc7541aba`: it depends on
the crate and loses its own copy of the limiter. On the tree it was
made in, the crate sat at `crates/acquisition-pacing` as a workspace
member, and the daemon's 78 `spec.rs` tests passed unchanged.
`tools/arch-check.sh` does not pass on that tree: it names the
limiter's old path, and a new crate needs its row in C1's table, which
is a ruling.

## What it is not

The interlock keeps every send and report for good, so its memory
grows with uptime. The model and the driver had one author. Section 7
and 8.4 of `../reports/poc-kernel.md` list the rest.
