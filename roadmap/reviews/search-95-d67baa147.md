86,590
d67baa147 — #95’s allocation change is implemented; complete done-when satisfaction is not established by static review.

Findings, most severe first:

- **P2 — crates/acquisition-store/src/corpus.rs:818:** The unconditional count makes every partial reader traverse the entire matching dataset before its callback runs. Concrete case: client input asks `show` for the first item in a large, valid persisted store; `show.rs:712` previously stopped upon finding that item, but now first counts every live and removed row across all realms. The same cause makes an omitted-realm refusal under `all` scan the items before refusing, contradicting `corpus.rs:1897` (**shape 1**). Make counting optional or lazy for callers that need preallocation, preserving partial reads and header-only refusals. Real accounts encounter this through ordinary CLI, web and MCP item inspection.

- **P3 — crates/acquisition-mcp/src/main.rs:81 — shape 3:** The documentation explicitly flagged by the issue remains stale: it says a refresh, price or policy write pays a corpus load, although `Holder` advances the existing corpus for the same scope. Concrete reading: a maintainer diagnosing resident memory attributes ordinary live-basis changes to full reloads. Describe advance versus reload consistently with `Holder::corpus`, or remove the duplicated implementation account. This affects maintainers reading the module; it requires no malformed input.

Cases the issue accepts:

- Changing membership or realm still reloads; the requested improvement concerns memory retained across those reloads.
- Resident programs retain their system allocator under C213; changing allocation shape is within scope.

What I did not check and why:

- Execution, gate statuses, test counts and the measured resident-size bound: **not verified**, as requested for this read-only review.

Nitpicks for unlikely cases: none; the P3 finding concerns documentation alone.

What I would change: The issue should state an explicit acceptable memory bound and the resident driver required to measure it.
