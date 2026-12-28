f63e0a386 — the fix-round done-when does not fully hold: the reported sequence is fixed and pinned, but another ordinary sequence still fails to restore the launcher.

Findings, most severe first:

- **P2 — [crates/acquisition-window/src/state.rs:588](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-window/src/state.rs:588), shapes 1 and 2:** Closing selects the current left neighbor, which need not remain the launching search. Concrete client-input sequence: from search 1, open an item’s search 2; return to 1 and open another item’s search 3, producing `[1,3,2]`; select and close 2, and search 3 appears instead of 1. The fix must preserve the launcher’s identity while it exists and pin sibling insertion between creation and closure. A real account meets this during ordinary comparison of multiple items; no malformed persisted or upstream input is needed.

- **P3 — [crates/acquisition-window/tests/update.rs:769](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-window/tests/update.rs:769), shape 3:** The test’s contract comment still promises the search after the closed search, contradicting the amended implementation and assertions. With `[1,2,3]` and 2 shown, it describes selecting 3 while the test now expects 1. Update or remove the obsolete sentence so the documented rule agrees with the pin. This affects maintainers reading the test, with no runtime consequence.

Cases the brief accepts:

- The button remains card-only; table-row buttons remain outside scope.
- A new search starts with clean filters while the launcher retains its contents.

What I did not check and why:

- Execution, test results and gate status: **not verified**, because execution was prohibited.
- Unchanged query-generation internals were outside this fix round. All source reads used committed blobs, excluding unrelated working-tree edits.

Which findings are nitpicks:

- The P3 comment mismatch only. The P2 concerns ordinary navigation.

What I would change about the brief or prompt:

- Replace the brief’s browser-Back promise with explicit close-search return semantics, including what happens after multiple searches are opened from one launcher.
