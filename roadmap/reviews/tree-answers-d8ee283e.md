11b6223f^..d8ee283e — the brief’s done-when does not hold: scope equivalence and several handoffs remain incomplete.

- **P2 — [params.rs:132](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-mcp/src/params.rs:132), shape 1:** The MCP tells agents to put a returned row’s `place` into `scope.places`, but that object is refused. **Client input:** copying a stash row’s place includes `name`, `container` and `fetched_at`, which `ScopePlace` rejects as unknown fields; a character’s place also carries a forbidden league. **Fix rule:** document the exact coordinate projection on both MCP surfaces, or accept and normalize the advertised object.

- **P2 — [corpus.rs:923](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/src/corpus.rs:923):** A retired tab can be reported in `places_not_held` while its pages return matching items. **Persisted input:** fetch a map tab’s pages, retire the tab through its listing, then search that parent under membership `all` or `removed`; its pages have ranges, but the parent has neither a direct range nor a live location. **Fix rule:** determine whether a place is held from its retained coordinate and covered pages, separately from live coverage.

- **P2 — [answer.rs:3153](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/src/answer.rs:3153), shape 7:** The whole-corpus listing-age override replaces the correctly scoped coverage with evidence from outside the selected places. **Persisted input and client request:** a Standard stash listing seen at 100, a character listing seen at 10, and a request scoped solely to that stash with `league=Standard` produce `list_seen=10`; the same selection without that redundant term produces 100. **Fix rule:** derive scoped listing provenance exclusively from the selected places’ listing bases.

- **P2 — [error.rs:264](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/src/error.rs:264), shape 6:** Realm refusals still offer requests whose place coordinates contradict the offered realm. **Client input:** omit `scope.realm` over a store holding pc and poe2, while naming a place with `"realm":"pc"`; the refusal offers poe2 while preserving that pc place, and submitting it fails as `tree`. **Fix rule:** every offered request must satisfy the same coordinate validation as an original request; omit incompatible realm offers.

- **P3 — [corpus.rs:926](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/src/corpus.rs:926), shapes 2 and 7:** Coordinate ranges do not reproduce everything the promised `place_terms` selection matches. **Persisted mock input:** the first commit’s new fixture stores item `t2` in tab `t1`; `id:t2 league=Standard` returns it, while a scope naming tab `t2` searches only that empty tab and returns nothing. **Fix rule:** preserve the existing term semantics through indexed selection, or obtain a ruling narrowing the equivalence promise; extend the scope property with this already-pinned case.

- **P3 — [words.rs:978](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/src/words.rs:978), shape 3:** The terms heading still claims counts cover every item in every league after places narrow their denominator. **Client input:** `search --realm pc --place stash/Standard/t1 rarity=rare` prints “over all live pc items in all leagues” beside counts taken only over `t1`. **Fix rule:** render the denominator from the resolved scope, including its places.

Execution evidence—tests, gate, benchmark timings and CI status—was **not verified**; this review used committed source and diffs only, as requested.

Nitpicks for unlikely cases: the item/place ID collision finding; its demonstrated input is a mock fixture.

Brief: reconcile universal term equivalence with physical-location partitioning for that collision case.  
Plan: no separate change suggested.  
Prompt: nothing obstructed the review.
