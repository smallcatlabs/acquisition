77caf7392^..5f3c28d8b — #463’s done-when: not verified.

- **P2 — [show.rs:449](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/src/show.rs:449):** The new public `site_stats` API exposes trade stat IDs outside the trade boundary, contrary to C99. An ordinary persisted `+50 to maximum Life` line now supplies its ID to the external census caller on every lookup. Keep the ID-returning helper private and expose only the translation predicate the census needs, preserving one lookup rule.
- **P3 — [derive-census.rs:7](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/examples/derive-census.rs:7), shape 6:** The printed store command fails as written because `<copy.db>` is parsed as shell redirection with no output target. Anyone copying this new recipe meets it; print a runnable workspace command such as `cargo run -p acquisition-search --example derive-census -- --store copy.db`, and give the stdin recipe the same executable invocation.

- **Cases the issue accepts:** Reading a store copy offline needs no live run or GGG requests; this path uses the read-only store door. Adding table rows remains separate work, as #463 specifies.
- **What I did not check and why:** Actual owner-store counts, snapshot provenance, gate status and test results require execution or the deliberately withheld report; this review used committed source only.
- **Nitpicks:** The command documentation finding is words alone. The public API finding affects the declared boundary on ordinary inputs.
- **Brief/prompt:** No obstacle; the supplied issue was sufficient for the source review.
