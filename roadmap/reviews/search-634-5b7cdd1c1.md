`3d0e37701^..5b7cdd1c1` — The brief’s done-when holds on static review. Both shapes derive to the same searchable line.

### Findings

- **P3 — Shape 1 — `crates/acquisition-search/src/derive.rs:59` and `crates/acquisition-store/src/lib.rs:721`.** Both comments assert that GGG redraws the identifier on every fetch, although N63 explicitly says two fetches in the new shape have never been compared. N36 establishes volatility for the old strings. Describe the new `image` as treated as volatile on that evidence. This affects maintainers interpreting upstream behaviour, with no demonstrated runtime consequence.
- **P3 — Shapes 7 and 10 — `crates/acquisition-search/tests/acceptance.rs:893`.** The acceptance test repeats the entire limit sentence already held by `describe_at_a_terminal.txt`. Any wording change requires both fixtures to change. Compare `veiled["limit"]` with `acquisition_search::describe::VEILED` instead, retaining the assertion that `show` attaches the correct limit. This affects maintainers whenever the wording changes.

### Cases the brief accepts

- Persisted searches for `"Suffix#"` lose their old matches. The commit explicitly accepts this consequence of giving both shapes the same words.
- An upstream `null` remains unread and can leave a mod query undecided. The issue identifies this behaviour and supplies no evidence that GGG sends such entries.
- The new character fields require no corresponding search change. I found no production reader of `squire`, `passives.hashes` or `passives.skill_overrides`.

### What I did not check

Gate results, test counts, runtime behaviour and the reported live-store measurements — not verified, as required by the read-only review.

### Nitpicks

Both P3 findings are nitpicks. Neither demonstrates a wrong answer for a real account.

### Brief and review prompt

The supplied issue body does not contain the store census attributed to #634 in N63. Including the relevant issue comment would make those figures independently traceable during review.
