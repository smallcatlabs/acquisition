e0b71601^..6b57a226 — G2’s done-when holds by source inspection; execution-dependent conditions remain unconfirmed.

- Findings: none. The extraction preserves route ordering, guard behavior, refusals, and browser opening. The new account opener uses both read-only store APIs. Existing test assertions, goldens, and generated references are unchanged.
- Not verified: test results, breaker results, gate status, and CI; execution was prohibited.
- Nitpicks: none.
- Brief: decision 1 should leave token/Host/Origin construction to the builder’s API choice; the commit explains its departure from the prescribed arguments.
- Plan: no additional obstacle.
- Prompt: no change needed.
