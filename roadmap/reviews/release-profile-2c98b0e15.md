2c98b0e15 — #201’s implementation is present; its full done-when remains unconfirmed.

- **P3 — Cargo.toml:108, shape 1:** “Searches and starts gain a few hundredths” overstates the commit’s evidence: startup is reported as 3 ms with either profile. A maintainer reading this receives an unsupported startup claim and no unit for “hundredths.” Remove the startup claim and either quantify the search improvement or leave measurements in the commit. This affects maintainer guidance only; no client, persisted, or upstream input triggers it. No behavioral defects found.
- **Cases accepted:** #201 permits declining Tokio’s feature trim with a number; the commit records comparative compilation timings and declines it.
- **Not verified:** gate status, measurements, release-matrix smoke results—including the pending macOS jobs—and runtime behavior of hashing and fault recovery, because execution was prohibited. Their implementations and affected callers were inspected.
- **Nitpicks:** the sole finding is wording only.
- **Prompt changes:** none.
