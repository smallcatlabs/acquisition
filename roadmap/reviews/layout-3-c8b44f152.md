`2a8648da0^..c8b44f152`: the brief’s done-when does not fully hold; the handle migration is present, but recorded reload peaks exceed its tolerance.

Findings, most severe first:

1. **P2 — [STEPS.md:176](/Users/tom/Development/GitHub/smallcatlabs/acquisition/audits/corpus-layout-2026-12/STEPS.md:176): the recorded measurements do not satisfy the fixed 5% reload-memory limit.** The real `owner` world peaks at 689 MB against 643 MB, 7.2% higher, on both takes. The million-item retake fixes `priced` but peaks at 14,066 MB against 12,992 MB, 8.3% higher. Allocator variability may explain these results, but does not satisfy the brief’s acceptance rule. Completion needs measurements meeting that rule or an explicitly revised acceptance rule. This concerns resident reloads over a real account’s ordinary data and its synthetic million-item repetition; the record does not establish a code-caused regression or its frequency.

2. **P3 — [corpus.rs:2351](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/src/corpus.rs:2351): the public API migration exceeds the brief’s stated exceptions.** `Corpus::items` changes from a slice to an iterator, `Held` becomes crate-private, and `Kept::of` changes its parameter type, although “Not in scope” permits only `Held`’s fields and `Corpus::held`’s return. A previously valid external caller using `corpus.items().first()` now fails to compile. Preserve compatibility or explicitly authorize these additional changes. All affected callers in the tree were migrated; this case concerns only an external library consumer.

Cases the brief accepts:

- Removing the byte walker and its dependent vocabulary and savings modes is expressly allowed; the yardstick’s modes remain.
- Document reads for rendering and the specified examples are allowed; matching, totals, counts and ordering use handles.
- Existing memory usage above the final million-item target belongs to later layout work.

What I did not check: execution, gate status, test count and measurement reproducibility are **not verified**, as required by this read-only review; I did not inspect the owner’s worlds or raw measurement directories.

Nitpicks: finding 2 has only a hypothetical external consumer; no existing application caller was left broken. Finding 1 is a completion blocker.

Brief change: explicitly enumerate the public signatures allowed to change and define how measurement noise may alter acceptance. The review prompt caused no additional difficulty.
