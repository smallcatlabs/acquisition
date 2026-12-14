`002aa3e83^..0ec329767`: fix-round done-when is not fully met; the place-order defect is fixed and pinned, but the record still overstates the optimization.

- **P3 — [transients.md:229](/Users/tom/Development/GitHub/smallcatlabs/acquisition/audits/corpus-layout-2026-12/reports/transients.md:229), shape 1:** “makes and compares a group’s text once” incorrectly bounds comparisons. With two distinct name groups, `ranked` compares their texts during sorting and again when assigning equal ranks (`answer.rs:2836–2840`). State that text is **constructed once per group**, then compared to rank groups, or remove the comparison claim. Agents consulting the allocation record meet this reading; no runtime consequence.

- **P3 — [answer.rs:5581](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/src/answer.rs:5581), shape 11:** New test comments put review history into code, also at [membership.rs:588](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/tests/membership.rs:588). Both explicitly cite “the review of `d4b4315a5`, P1.” Remove those parentheticals and keep the behavioral explanation; the commit already records provenance. Maintainers encounter these references when reading the tests; no runtime consequence.

- **Cases the brief accepts:** Decision 8 permits stopping with documented memory misses after the allocator experiments.
- **Cases the brief accepts:** Kept-load time belongs to `layout-4k`, with no passing threshold here.
- **Cases the brief accepts:** Removed-item history is outside the memory promise.

- **What I did not check:** Gate status, test results and measurements are **not verified**; execution was prohibited, and external scratch evidence was not inspected.
- **Nitpicks:** Both P3 findings are wording and record-placement nitpicks. No remaining behavioral defect was found in the changed ordering path or its callers.
- **What got in the way:** Nothing material; no brief, plan or prompt change requested.
