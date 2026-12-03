b42eed52^..d6f92cfb — done-when partly holds: the basis and place pins landed; #367(1)’s requirement to derive the stated size remains incomplete.

- **P3 — `crates/acquisition-mcp/tests/search_tools.rs:687`, shapes 2 and 7:** The test accepts a manually chosen size within ±25%, rather than deriving the stated number from the measured section. For the issue’s 9,436-byte document, `answer 8 KB` would also pass if both literals were updated. Derive the expected KB number using one rounding rule and check the description against it, or remove the numerical claim.
- **P3 — `REVIEW-CHECKLIST.md:83`, shape 3:** The rename leaves the current “Held by” column pointing to the deleted `derive::Place`. A reviewer following that reference cannot find its holder; update it to `derive::NumberAt`.

- Execution checks, including the gate and an actual old-token CLI run: **not verified**, as requested.
- By inspection, an old token retains a readable JSON shape and receives `basis_changed`, naming both builds and offering the same search from its start.
- Nitpicks: the stale checklist reference is a documentation nitpick; the size pin is an explicit acceptance gap.
- Brief: clarify that #367(3) is outside this step’s duplicated-fact shape.
- Plan: `search-language-applier-p1.md` was unavailable in the supplied tree, so I could not assess adherence to it.
- Prompt: no changes suggested.
