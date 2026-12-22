**f64d7b33d^..5e5f4c58e — Done-when partially met.** The consolidation lands, but one retired assertion weakens and the full range adds more lines than it removes.

### Findings

- **P3 · Shape 10 · `crates/acquisition-search/tests/common/routes.rs:195`** — The new reader permits a missing realm where `seat_faults.rs::members` required an explicit one. Remove `request.scope.realm` from the failed `class:ring` route at `seat_faults.rs:200`. The single-realm fixture still loads PC and returns seven items, so the new assertion passes where the retired helper failed. Preserve the explicit-realm requirement for these routes. Only a test encountering malformed product output meets this case.
- **P3 · Shapes 1, 3 · `crates/acquisition-search/tests/common/routes.rs:4–6`** — The claim that every test follows routes here exceeds the consolidation. `answer.rs:2208–2210` still independently follows a count and compares its matched total, and `class.rs:337–339` does likewise for the all-realms undecided bucket. Move those count checks through the reader while retaining their additional assertions, or narrow the claim to the named helpers. Maintainers encounter this whenever extending those tests.
- **P3 · Shapes 1, 8 · `roadmap/briefs/search-routes.md:111–112`, close commit message lines 11–15** — The reported baseline and whole-range totals do not reproduce. The supplied range adds 654 lines and removes 630, a net increase of 24. The brief is 150 lines. Against the explicitly reported `0f8eb5888`, the difference is 6,345 additions and 2,028 deletions across 96 files. The search tests alone genuinely shrink by 177 lines against the range parent `455bf3737`. Correct the record and state which scope must shrink. Every reader checking the close meets this discrepancy.
- **P3 · Shape 10 · `crates/acquisition-search/tests/answer.rs:196–200`** — The explicit zero-count/request check duplicates the rule now enforced by `expected` at `common/routes.rs:76–80` through `partitioned`. Remove the loop for nonempty queries, retaining any distinct empty-query assertion needed. This is redundant work in an ordinary test run.

### Cases the brief accepts

- The reported 42% increase in summed test time exceeds the permitted tenth, so leaving the rule outside `common::answer` follows decision 4.
- The reference check remains untouched, and `common/mod.rs` gains only the module declaration.
- Product code, answer JSON, ask drivers and fixture storage remain outside the change.
- The earlier review’s order concern was reasonably declined. `common::ids` already sorted the returned IDs, and the new reader separately rejects duplicates.

### What I did not check

Execution evidence **not verified** — test results and counts, timings, the injected fault and the full gate, as this review was read-only.

I did not fetch the other branch’s audit records or inspect the worker’s separate report.

### Nitpicks

The missing-realm regression requires malformed product output. The redundant assertion is a maintenance nitpick. Neither changes runtime behaviour.

### Brief and review prompt

The brief should specify whether the deletion target includes its own working papers and identify the comparison commit explicitly.

The helper-name grep misses inline route readers, so it cannot establish the broader claim that every route follows one path.

The brief locates C115 in `decisions/search.md`, but its entry is in `decisions/frontends.md`.
