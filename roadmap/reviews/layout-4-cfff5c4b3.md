`92df26294^..cfff5c4b3` — the brief’s code and tool requirements do not yet hold; pending measured acceptance lines are excluded as requested.

Findings:

- **P2 — [corpus-bytes.rs:816](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/examples/corpus-bytes.rs:816), shape 2:** The doubling driver divides the filler size by the item count but gives every item the same text, which interning stores once. For `w1000000`’s 100-item first tab, description growth is approximately one hundredth of the intended amount, so the bounded run can end without reaching the required whole reload. Size the stimulus by distinct values, or give each item distinct text, and pin the multi-item case. This affects the maintainer’s required synthetic measurement, rather than a player’s request.

- **P2 — [form.rs:926](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/src/corpus/form.rs:926), shape 1:** The byte accounting counts several values only by their inline size, omitting their owned heap data. An ordinary priced item has strings inside `Joined`; the same omission affects strings and vectors inside classes, categories and unread reasons at line 399, and holder names inside `elsewhere`. Consequently the reported total cannot support the brief’s vocabulary ceiling, and `Tables::doubled()` also undercounts its tables. Count owned payload lengths once per stored value. Every account meets this through normal persisted items; no malformed client input is needed.

- **P2 — [corpus.rs:1930](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/src/corpus.rs:1930):** Body reuse still requires placement equality, although decision 4 requires carrying a body whose kept key stands. Below the doubling threshold, a listing that renames a tab while preserving its item digest causes its unchanged body to be decoded and interned again; renaming a parent can do this across its pages. Decide body reuse by its key, and decide placement reuse separately, with a pin for a metadata-only change. A real account meets this during ordinary tab renaming, through upstream metadata persisted by the store.

- **P2 — [form.rs:1520](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/src/corpus/form.rs:1520), shape 7:** Carried sockets are indexed by `hash_of(socket_words(...))`, whereas new sockets are looked up using `hash_of(SocketRec)` at line 1757. Advancing after a tab changes while retaining a socket such as group `0`, colour `R` therefore misses the existing value and adds duplicate socket records and dependent lists. Use one hash representation for both paths and pin reuse across segments. Real accounts meet this on normal refreshes of socket-bearing equipment; answers remain equivalent, but table storage grows unnecessarily.

Cases the brief accepts:

- Decoding the existing kept structs before making the normal form remains; its load-time cost belongs to `layout-4k`.
- Allocations made by an answering ask, and its unbounded answering peak here, belong to `layout-4t`.
- Membership `all`, including removed items, is outside the million-item memory bar.

What I did not check:

- Gate, test results, runtime behaviour, measurements and CI: **not verified**, because this review was read-only.
- I did not independently re-audit unchanged network, OAuth or transport implementations.

Nitpicks: none of the findings above; the synthetic doubling case is required acceptance tooling.

The brief would benefit from an explicit acceptance case distinguishing body reuse from placement reuse after a metadata-only change; nothing in the prompt blocked the review.
