`d0b7c721e^..d7f8ce705` — all four reported defects appear corrected; the fix round’s done-when is incomplete because the multi-item doubling fix lacks its requested regression pin.

Findings:

- **P3 — [corpus-bytes.rs:784](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/examples/corpus-bytes.rs:784), shape 2:** No committed test pins the corrected doubling stimulus, so removing the per-item word would leave every added test green. The concrete case is the prior finding’s synthetic 100-item tab: identical descriptions are interned once, defeating the filler calculation. Add a small test, run by the gate, using the actual stimulus across multiple items and landings and checking distinct stored payload growth. The commit explains why example tests would not run, but supplies no alternative pin. This concerns required maintainer measurement tooling, not client requests or ordinary upstream responses.

Cases the brief accepts:

- Decoding kept structs before constructing the normal form remains `layout-4k`’s load-time cost.
- Answering allocations and their peak have no memory bar here; they belong to `layout-4t`.
- Membership `all` with removed items remains outside the million-item memory bar.

What I did not check and why:

- Builds, tests, the gate, CI and measurements: **not verified**, as instructed.
- Unchanged daemon, OAuth and transport implementations were outside this focused review.

Nitpicks: none concerning unlikely account states; the missing pin concerns explicitly required acceptance tooling.

Nothing in the brief, plan or prompt obstructed this review.
