b126bb49^..f9d4297e — source-level done-when requirements hold; execution-dependent requirements not verified.

- **P2 — `crates/acquisition-window/src/outline.rs:158`, shape 7:** Heads use raw place names while cards use normalized names, leaving unnamed unique-tab pages without usable labels. **Persisted input:** a page named `""` produces a blank head; `" (Remove-only)"` produces only that suffix, although its card names the page by id. Reuse the store’s `coverage::location_name` rule with an id fallback, and pin both cases in the window tests.
- **P3 — `crates/acquisition-window/src/window.rs:110`:** Every subsequent act clears a move’s reveal, including acts specified to change nothing. **Client input:** with seeded `t1` open and rows requested from 0, `[Move(Last), Toggle("missing")]` picks `r2` but returns no reveal; the move alone reveals row 5. A no-op act must preserve the preceding move’s reveal; pin this with a batched request.

- **What I did not check:** Builds, tests, gate execution, browser behavior, and live traffic, following the read-only review instruction.
- **Nitpicks:** The reveal finding’s unknown-place example is unlikely during ordinary interaction; I would call that case a nitpick.
- **Brief:** Add unnamed pages and batched no-op acts to the boundary cases.
- **Plan:** No additional change suggested.
- **Prompt:** Nothing impeded the review.
