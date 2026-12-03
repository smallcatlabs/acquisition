1f967c3a^..bf1d3d73 — The fix round’s done-when does not fully hold: both layout fixes are present, but user scrolling is not pinned.

- **P2 — crates/acquisition-desktop/tests/window.rs:1662 (shape 2):** Directly setting `scrollTop` still reveals content that a user cannot scroll to, preserving the weakness the prior review named. With the existing client-input fixture of 60 long-named searches at 800 × 500, changing the strip to `overflow-y: hidden` would still satisfy the helper: programmatic scrolling works, and `scrollHeight > clientHeight` remains true. The pin must drive wheel input over the strip and check that it moves and exposes the controls.

- **P3 — audits/desktop-2026-11/window/README.md:772 (shape 3):** The historical worsts retain their old ordering while referring to the reordered opening measurements. Following that reference assigns the build’s 85 ms to the burst, 81 ms to any keystroke and 171 ms to scrolling; the cited record assigns those 81, 171 and 85 ms respectively. Name each measurement explicitly, reorder both lists, or remove the comparison.

- **Not checked:** Browser behavior, tests, gate and performance judge are **not verified**, because execution was prohibited; source, callers and committed measurement records were inspected.
- **Nitpicks:** The historical measurement ordering is a wording nitpick; the scrolling pin affects the required regression coverage.
- **Brief:** State how overflowing tabs must remain reachable.
- **Plan:** No separate concern.
- **Prompt:** Nothing impeded the review.
