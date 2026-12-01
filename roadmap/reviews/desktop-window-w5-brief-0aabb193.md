`roadmap/briefs/desktop-window-w5.md` at `0aabb193` — not ready to build as written; the panel shape and completeness criteria need resolution.

- **Changes what gets built — Decisions 1–3:** The flat key-and-separator table cannot reproduce separators inside a property array. The saved template renders `displayMode: 4` as a separator, while `derive.rs::property` discards it; `tests/derive.rs::properties_and_requirements_are_displayed_strings` already contains this input. Preserve divider positions during derivation, support them in the panel, and require a property/divider/property case.

- **Changes what gets built — Goal, Decision 2, Done when:** Allowing any template key to be declined “with why” makes the completeness promise unenforceable. The mock map carries `monsterLevel: 83`, which the template displays, but neither the proposed part variants nor the completeness checklist includes it; a builder could decline it and meet every done-when line while omitting displayed text. Limit declines to explicit scope exclusions and resolve `monsterLevel` before building.

- **Changes what gets built — Decisions 3 and 6:** The brief leaves the panel’s complete-item input unresolved at the existing card seam. `Window` obtains a `ShownItem`, but `show.rs::ShownItem::of` moves `item.lines` into `shown.lines`; `panel(&shown.item)` would therefore omit every mod. The first integration guess is where those lines come from. Specify the call on the complete item already available as `held.item`, or explicitly adapt the seam to supply the separate lines.

- **Changes what gets built — Decision 7, browser done-when:** The named harness operations cannot deliver the required successful image load without contacting its server. `Cdp::hold` pauses, `fail` aborts, and `let_go` uses `Fetch.continueRequest`; no fulfil operation exists. Specify a harness operation that fulfils the intercepted request with a small image fixture, and use it for the held-then-loaded case.

- **Changes what gets built — Done when:** The browser criteria omit checks for Decision 6’s row breaks and frame/kind colours, despite C187 requiring browser checks for presentation rules. A renderer can preserve newline characters in `textContent` while collapsing them visually, and can leave every line uncoloured while passing the listed checks. Require rendered multiline geometry and computed-colour checks, including the unknown-kind fallback.

- **Changes what gets built — Find first, card readers:** The second command misses a reader that must change with the card document. `tools/window-bar.py` compares `.section` elements against `drawn.card.sections`, assuming one kind per section; the proposed blocks have kinds per line. Add that tool to the discovery command and explicitly require adapting its whole-card comparison while preserving what the measurement verifies.

- **Wording — Find first, reference and art searches:** The third command cannot find the tests it promises, and the fourth does not locate browser interception. The third searches only `src`, missing the capture comparisons in `tests/trade_catalogue.rs`; the fourth returns icon fixture references but no harness interception code. Include the relevant tests in the reference search and search the browser harness for `hold`, `fail`, and `let_go`.

- **Not checked:** I did not build, run tests or generators, launch browsers, measure performance, or query CI, as requested. Buildability findings are based on static reading; the local saved bundle’s hash matches its manifest.

- **Form:** The inherited measurement contract required following W5 through W4c and W2b.
- **Prompt:** Nothing in the prompt prevented the review.
