`3f16e5255` — The brief’s done-when does not fully hold. The CLI and MCP tests cover replay with a twin already present, but the verbs table omits the required no-selector case.

**Findings, most severe first**

1. **P1 · [search_cmd.rs:715](crates/acquisition-cli/src/search_cmd.rs#L715) · shape 6.** A printed request can silently run against a different account. Print a request for UUID `u-a` while its unique name is `Alice#1`, rename A, then record B as `Alice#1`. The file contains only `Alice#1`. Replaying it with `--request` selects B and returns B’s inventory. An ordinary route without a basis has the same problem. This is client input replayed after a rare but supported change to the persisted index. A request printed as bound to A must still select A or refuse. The test should replay the **original** request after reassignment.
2. **P2 · [answer.rs:3411](crates/acquisition-search/src/answer.rs#L3411) · shapes 1, 6.** The shared search code treats an admitted account spelling as safe to repeat, but the web page admits a shared name when its selected account is among the matches. Open a page for A, obtain a CLI continuation naming `Alice#1`, then add a twin under that name. The page accepts the client token at [web/mod.rs:1151](crates/acquisition-cli/src/web/mod.rs#L1151) and now emits `Alice#1` in its follow-ups. Replaying one through MCP is ambiguous. This affects users transferring a continuation between frontends across a second login. After checking the incoming token, the page’s outgoing requests need to carry the served UUID, as decision 5 specifies.
3. **P3 · [documents.rs:726](crates/acquisition-verbs/tests/documents.rs#L726) · shapes 1, 2.** The test explains away the missing `None` row by claiming an entry no selector picks must lack an ID. In a hand-made persisted index, hold A by `u-a`, add a twin with A’s username, then add an account named `u-a#2`. The twin matches A’s username and the third account’s discriminator-free name matches A’s ID. `by_id` still finds A, but `Index::selector` returns `None`. Add that transition to the existing table and assert that `names` succeeds and clears `scope.account`. The brief accepts the fallback here, but explicitly requires this pin.

**Cases the brief accepts**

- Saved searches store no account. Selection happens when the saved search runs.
- The `show` refusal for an item that was not shown may use the UUID. The places pages and desktop window do not need a new selector interface.
- If neither spelling resolves uniquely, decision 3 accepts an absent selector and the existing search fallback. That exception limits the promise that every printed command can select its account alone.

**Not verified:** The gate, seeded search runs, CI and runtime replay. The review was restricted to reading the commit.

**Nitpicks:** Finding 3 concerns a hand-made index. Findings 1 and 2 involve real account transitions.

**Brief:** State whether a printed request binds its account only at emission or also at replay, and distinguish a page-built form from a continuation supplied by another frontend.
