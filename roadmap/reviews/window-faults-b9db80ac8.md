b9db80ac8 — the fix round’s done-when does not fully hold.

Findings, most severe first:

- **P3 — [draw.js:118](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-desktop/src/page/draw.js:118), shape 2:** The selected league’s counts remain absent from the opened dropdown. With ordinary persisted holdings, select Standard through the frontend and open the league menu: its selected option still contains only its name. Adding a title to the enclosing select answers a hover case; the new test checks that title without opening the menu. Preserve holdings for every option in the opened chooser, including the selected entry, and pin that surface. Ordinary users meet this whenever they compare leagues.

- **P3 — [list.rs:1113](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-window/tests/list.rs:1113), shape 3:** The existing test’s documentation still promises that a page “with a name keeps it,” contradicting the corrected naming rule. Two persisted upstream pages named `Uniques (Remove-only)` now become numbered pages, as the new test demonstrates. Qualify or remove the universal clause. Builders and reviewers meet this misleading sentence while reading the tests; the underlying page names occur in real accounts.

Cases the brief accepts:

- Closing a search without undo remains accepted; the revised wording now describes losing its configuration.
- Replacing repeated page names with numbered labels, and naming map pages from their maps, follows the correction explicitly identified in the prompt.

What I did not check and why:

- **Not verified:** gate status, test execution, browser appearance, and tests failing against old code; execution was prohibited.

Nitpicks:

- The stale test comment is a documentation nitpick. Neither finding requires an unlikely handmade state.

Brief/prompt friction:

- None beyond the unavailable original issue bodies; the saved review and explicit correction to decision 2 supplied enough context for this fix round.
