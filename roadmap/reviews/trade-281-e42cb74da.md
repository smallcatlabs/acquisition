`03f035fb9^..e42cb74da` — The amended done-when holds in the committed tables. The issue-side record remains unconfirmed.

### Findings

- **P3 — `crates/acquisition-search/src/describe.rs:266`, `src/answer.rs:2039` (shape 3).** The description of `scope.tables_game` still gives `3.30.0.2.2`, while a search now reports `3.30.0.6`. Anyone consulting the CLI or web description encounters the discrepancy. Remove the fixed version or explicitly identify it as an example, and update both description goldens.
- **P3 — `crates/acquisition-search/tests/trade_forms.rs:37` (shape 1).** The comment says 2,711 of 6,639 joined texts have forms, but the generated header counts 2,707. `FormsTable::walk` counts distinct site spellings before stripping ` (Local)`, whereas the generator counts normalized texts. State the two populations separately. This affects maintainers interpreting the coverage counts.
- **P3 — `search/repoe/MANIFEST.md:18` (shapes 1, 3).** The updated provenance paragraph retains “590 commits since 2025-06-07.” The pinned export's Git history contains 375 commits since that date. Correct the count or remove it. This affects researchers consulting the manifest.

### Cases the brief accepts

- All six remaining reflected-damage texts have negative-only conditions, a `negate` handler and `trade_stats: null` at `df587d90`. They retain hand-rule coverage.
- The export supplies the join. The regeneration intentionally removes hand-generated alternatives where the game supplies no corresponding form.
- The original sibling checkout remains at the previous pin by design.

### What I did not check

- Gate, tests and regeneration execution — not verified, as instructed.
- The supplied issue text contains no follow-up listing the six exceptions individually. Their names and shared explanation are supported by the committed data and pinned export, but I could not confirm their publication on the issue.

### Nitpicks

All three findings concern wording or measurement. None establishes a wrong search result.

### Brief and review prompt

Include the issue follow-up containing the six exceptions when its publication is part of the amended acceptance criteria.
