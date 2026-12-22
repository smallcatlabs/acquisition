**a47351a46^..455bf3737 — The brief’s done-when partially holds.** The measurement and selection are recorded, but the committed coverage falls short of R0 as specified.

### Findings

1. **P2 · Shapes 1, 10 — `crates/acquisition-search/tests/kept.rs:1564–1572`.** The new test covers builders shared across files, while decision 4 requires any builder shared across tests.
   - `counts.rs:57` defines `stash()`, used by separate tests at lines 299 and 342 and fourteen other sites. Its loads through `counts.rs:217` have lost the reference comparison entirely.
   - The report at `98d6af80`, lines 174–177, acknowledges this narrower interpretation. The brief grants no such exception. The corrected retirement line in `9bec22757` and C98 repeat the broader claim.
   - Hold each shared fixture once, or obtain an explicit narrowing of decision 4 and measure that definition. A test author encounters this coverage gap on every gate run. Test input only.

2. **P2 · Shape 10 — `crates/acquisition-search/tests/common/mod.rs:209–221,238–241`.** The retirement names `read_back` as a continuing holder of the fresh-answer comparison, but no current caller reaches that comparison.
   - All six call sites are in `next.rs:436,444,485,749` and `offers.rs:29,39`. Their tests load `worked()` without setting the mark. The generated continuation property and the new shared-world test use other answering paths.
   - Exercise a route or continuation through `read_back` in a marked test, including its removal of `before`, or explicitly retire that comparison and correct the retirement claim. Every gate run loses this coverage. Test requests only.

3. **P3 · Shape 1 — `audits/test-cost-2026-12/reports/search-reference-check.md:76–81,88–91` at `98d6af80`.** The report says ordinary assertions caught the hand-written faults aimed at the listed checks, then identifies four such faults caught by neither form.
   - `table.csv` records `h07` and `h13` as missed cut faults, `h09` as a missed reading fault and `h10` as a missed worker fault.
   - Say that replacement faults for those properties were caught. A reader evaluating the experiment encounters this discrepancy each time. Experimental evidence only.

4. **P3 · Shape 1 — `crates/acquisition-search/tests/kept.rs:1556–1563`.** The new test’s comment says other tests do not hold these worlds again, although `all_of` still unconditionally calls `held_to_fresh` at `common/mod.rs:851`.
   - `next.rs:86,144` independently hold `orders()` under membership `all`.
   - Describe the new test as the dedicated shared-world comparison and retain the existing explicit comparisons. This affects maintainers reading the coverage claim.

### Cases the brief accepts

- R0 deliberately drops automatic comparisons for hand-written tests’ own loads and asks. A fault unique to such a fixture can escape.
- The 27 faults caught by neither form remain outside the step.
- Product-only documentation still describing universal coverage remains unchanged under decision 8. The report identifies the conflict with decision 5.
- Test-only product entry points remain available pending the owner’s decision.
- The generated route fixture remains separate from the common fixture. Both now invoke `held_whole`.
- The experiment’s switch remains an unapplied audit patch outside the landing range.

### What I did not check

- Execution, timings, mutation outcomes, test counts and gate status — **not verified**, as instructed.
- I inspected the pinned report, experiment switch, driver and relevant CSV rows. I did not independently reconcile every one of the 170 patches.
- No production client, persisted-input, upstream-response or daemon traffic path changed in this range.

### Nitpicks

Findings 3 and 4 are wording issues. Findings 1 and 2 concern coverage removed from the gate.

### Brief and prompt

- Decision 4 should specify whether sharing means reuse across test functions or across files. Its current wording includes both.
- Decisions 5 and 8 conflict over documentation inside product source files.
- The retirement review would benefit from requiring one reachable caller for each retained comparison, since preserving a helper alone does not establish coverage.
