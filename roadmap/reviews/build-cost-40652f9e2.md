70c1af40c^..40652f9e2 — the issue’s done-when does not hold: levers 1 and 2 remain unresolved, the yardstick is absent, and some measurement frames fall below five runs per side.

Findings:

- **P2 — .github/workflows/gate-windows.yml:80:** The required measurement yardstick is missing from the committed tree. A maintainer checking out this range gets the timing claims but no tool that reproduces their comparisons; `70c1af40c` explicitly leaves the scripts outside the tree. Commit the yardstick with its fixed inputs, comparison variants, and aggregation commands. This affects subsequent measurement sessions in ordinary maintenance; it concerns build/CI evidence, not client, persisted, or upstream input.
- **P3 — Cargo.toml:95, shape 1:** Lever 3’s recorded measurements do not satisfy the promised five-run median-and-range contract. `40652f9e2` reports three cold-build runs and four test runs per side, with no range for the latter. Complete those samples and ranges before treating this lever’s evidence as complete. Maintainers assessing the saving meet this gap whenever they use these records.

No functional regression or invariant bypass found in the changed paths and inspected callers.

Cases the brief accepts:

- None explicitly stated that dispose of these findings.

What I did not check and why:

- Execution—gate status, test counts, timing results, and platform behavior: **not verified**, as this review prohibited building or running anything.

Nitpicks:

- None; both findings concern explicit closure requirements.

Brief, plan, or prompt changes:

- Distinguishing an intermediate lever review from the issue’s closure review would make the expected completeness clearer.
