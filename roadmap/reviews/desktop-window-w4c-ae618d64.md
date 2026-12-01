42d025b3^..ae618d64 — W4c’s done-when does not fully hold: allowed search names can make tab controls inaccessible.

- **P2 — crates/acquisition-desktop/src/page/page.css:43:** The tab strip clips overflow without providing pointer scrolling or overflow controls. Concrete client input: create two searches, then rename the first to 200 consecutive `W` characters in a 1000px window; its unbroken name forces the close button, second tab and Add button beyond the clipped edge. The same problem occurs with enough ordinary tabs. The fix must keep every search selectable and closable, and Add reachable, when the tabs exceed the available width; pin that behavior in a browser test.

- **Not checked:** Execution-dependent done-when requirements—tests, gate and performance judge—are **not verified**; this review used read-only inspection without execution.
- **Nitpicks:** None.
- **Brief:** Add a browser case covering tab overflow with long names and several searches.
- **Plan:** No other changes requested.
- **Prompt:** Nothing impeded the review.
