d3349b4e^..a3bb4025 — The fix round’s done-when does not fully hold: tab controls can still become inaccessible.

- **P2 — crates/acquisition-desktop/src/page/page.css:56 (shape 2):** The fixed `16em` name cap does not ensure a tab fits the available strip width, and `.search` retains its automatic minimum width. Concrete client input: two searches, the first named 200 consecutive `W` characters, in a 400px-wide window; the league and view controls leave insufficient room for that tab, pushing its close control beyond the strip. The fix must keep an individual tab’s controls reachable when the strip is narrower than its preferred width, pinned at that width.

- **P3 — crates/acquisition-desktop/src/page/page.css:51 (shapes 1, 2):** Unbounded wrapping eventually pushes tabs below the viewport and collapses the working panes while document scrolling remains disabled. Concrete client input: 60 searches with 200-character names in an 800 × 500 window. The fix must preserve access when wrapped tabs exceed the available height. Strengthen the existing browser pin without `scrollIntoView`, which can reveal otherwise inaccessible content programmatically, and check vertical bounds and scrolling as well as horizontal ones.

- **Not checked:** Browser behavior, tests, gate and performance judge are **not verified**, as execution was prohibited; measurement provenance was inspected from the committed records.
- **Nitpicks:** The second finding involves an unusually large collection of long-named searches, although the brief explicitly excludes a search-count limit.
- **Brief:** Specify overflow behavior when the tabs exceed the available height.
- **Plan:** No separate concern.
- **Prompt:** Nothing impeded the review.
