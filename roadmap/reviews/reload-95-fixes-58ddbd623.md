d67baa147^..58ddbd623 — the counting fix is present; the prior documentation finding remains partly unresolved, so the fix round’s done-when does not fully hold.

Findings:

- **P3 — crates/acquisition-mcp/src/main.rs:81 — shape 1:** The replacement description promises incremental reconstruction after every refresh or price/policy write, although `all` and `removed` still reload and derive every retained item. Concrete client input: search with `scope.membership = "all"`, change a price, then repeat that search; `Corpus::advanced` supplies no earlier corpus to the full-read path. Qualify the description as applying to live membership and name the reload exceptions, or remove this duplicated implementation account. Maintainers diagnosing ordinary resident memory use meet this misleading description without malformed persisted or upstream input.

Cases the issue accepts:

- Changing realm or membership still reloads; this change addresses memory retained across reloads.
- Resident programs keep the system allocator; allocation shape changes are within scope.
- Some freed memory remains retained: the cited experiment reports a plateau around 1.8 times the first owner-shaped load.

What I did not check and why:

- Execution, gate statuses, test counts, and the resident-memory bound: **not verified**, as required by the read-only review.
- The separate #202 design’s feasibility and approval were outside #95’s implementation review.

Nitpicks for unlikely cases: the P3 finding is documentation-only, although its example is ordinary supported usage. No behavioural defect was found in the count or permutation changes.

What I would change: keep the unrelated #202 design brief outside this review range so one issue defines its done-when.
