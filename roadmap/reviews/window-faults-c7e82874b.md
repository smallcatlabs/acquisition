ce24b15c6..c7e82874b — the brief’s done-when does not fully hold.

Findings, most severe first:

- **P2 — [page.css:393](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-desktop/src/page/page.css:393), shape 2:** The exclusion warning can remain outside the visible card pane. Pick a tall card, scroll it to the bottom, then submit a client-side filter that excludes its item: the unchanged card retains its scroll position, while `#unlisted` appears above it inside the same scrolling pane. The added browser test performs this sequence but checks only `textContent`. Keep the warning visible when exclusion changes and pin its visibility at that scroll position. Real accounts can meet this during ordinary inspection and filtering.

- **P3 — [draw.js:111](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-desktop/src/page/draw.js:111), shape 3:** The league dropdown omits the current league’s counts even when its menu is open. With Standard selected, its option contains only its name while other options include their holdings; the separate initial chooser’s test does not cover this surface. Decision 3 requires counts for each league: preserve them in the opened chooser, including the selected entry. This occurs on every ordinary league selection.

- **P3 — [frontends.md:58](/Users/tom/Development/GitHub/smallcatlabs/acquisition/decisions/frontends.md:58), shape 1:** The accepted cost of closing a search is understated as retyping “the form’s few texts.” Closing a customized search also discards its stat groups, added columns, ordering, layout, opened places, name and selection; retyping its texts does not reconstruct those. Describe that cost accurately or remove the minimizing sentence; undo remains outside scope. Ordinary users who customize searches meet this case.

Cases the brief accepts:

- Closing searches without undo is explicitly accepted; the finding concerns its stated cost.
- Empty Price cells for absent or unresolved prices are intentional; provenance and site information belong on the card.
- Keyboard controls that open places remain outside scope.

What I did not check and why:

- **Not verified:** gate status, test execution, and browser tests failing against old code; execution was expressly prohibited.

Nitpicks:

- The reconstruction-cost wording is a documentation nitpick. None of the findings requires an unlikely handmade state.

Brief/prompt friction:

- Include fixed copies of the referenced issue bodies and comments; otherwise their additional context is unavailable to an offline reviewer.
