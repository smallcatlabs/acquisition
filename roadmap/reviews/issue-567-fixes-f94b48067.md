337ab7e90^..f94b48067 — Both prior findings are resolved by inspection; the fix round’s source-level done-when holds.

Findings: none. League reuse now follows one rule keyed by store path and facts revision, across league selections and refused forms. The strengthened existing test stages both previously missed client-input cases and checks invalidation after a recorded store change. The audit now identifies handler samples as its denominator, with consistent totals.

Cases accepted:

- A write after basis selection may leave an older, correctly labelled answer, as C98 allows.
- Separate league and revision reads may require a bounded retry during concurrent writes; a new transactional store API was explicitly declined.
- League caching excludes intent changes because its inputs are persisted facts alone; refused forms still require no corpus.

Execution, test results, benchmark measurements and gate status: **not verified**, as requested; no builds, tests or application runs were performed.

Nitpicks: none.

Brief, plan or prompt changes: none; the supplied issue summary and prior review were sufficient for this fix round.
