e95fb26c — The brief’s functional done-when holds on inspection. The commit identifies a replacement for each retired test.

- **P3 · Shape 7 · `crates/acquisition-search/src/price.rs:299`** — `stack_of` repeats the rule in `Classed::names` for which classes are established. For an upstream Energy Blade whose frame picks no class, both matches must agree that its candidate classes establish none. Keep the exhaustive match in `stack_of` as the brief requires, but have its `Is` and `All` arm obtain the names from `class.names()` so it does not also implement their extraction.
- **P3 · Shape 10 · `crates/acquisition-search/tests/seat_faults.rs:2005`** — The replacement stack test still checks class-specific details already held by class tests. For example, an upstream item with numeric `frameTypeId` is checked for the same unread field at line 1042. Keep the cross-field checks for the unknown base and absent base required by the brief. The other stack cases need only establish that `site` gives the shared reason and hint. Keep any uniquely covered class detail in a class test.
- **P3 · Shape 1 · `crates/acquisition-plan/src/site.rs:32`** — The module doc says a stack with an unestablished class is undecided “for that alone,” even when an earlier rule decides the answer. The same unknown-base stack in a private PC tab yields `site=none`. Qualify the sentence to apply when evaluation reaches the stack rules.

**Not verified:** gate status, generated-suite results, and deliberate test failures. This was a read-only review.

**Nitpicks:** All three findings concern maintenance or wording. I found no incorrect runtime verdict.

**Brief:** Decision 1 requires an exhaustive match in `stack_of` while `Classed::names` already exhaustively answers which names are established. I’d require one exhaustive owner for that decision and let the builder choose its location.
