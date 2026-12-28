464db55a6^..1e558e88a — the done-when does not fully hold: returning to the former search fails when other searches follow it.

- **P2 — [crates/acquisition-window/src/state.rs:542](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-window/src/state.rs:542), shapes 1 and 2:** `more_like` appends the new search, so closing it returns to the last existing search rather than necessarily its launcher. Concrete client-input sequence: open searches 1 and 2, show 1, click “Find more like this,” then close search 3; `close_search` selects 2. A fix must restore the launching search with its contents intact, regardless of its position, and pin that case; both added tests start with only one existing search. A real account meets this during ordinary use whenever the launcher is not the last search.

Cases the brief accepts:

- A card-only button avoids making a query for every displayed row; table-row buttons remain outside scope.
- Unmatchable terms are omitted and counted, and no remaining terms means no query; an unread numeric line may retain only its template and source.
- Minimum bounds and exclusion of price, place, flags, sockets and properties intentionally produce an editable query with broader matches.

What I did not check and why:

- Execution, test results, gate status and the release-time card cost: **not verified**, as this was a read-only review with execution prohibited.

Which findings are nitpicks:

- None; the finding concerns ordinary navigation.

What I would change about the brief or prompt:

- Update decision 5 and its done-when in the brief to state the amended close-search behavior explicitly, so the return contract does not depend on reading the final commit message.
