`dbaf7b147^..d4b4315a5`: done-when is not fully met; the record reports misses at 1,074 MB dirty and 549 B/item, with stopping permitted by decision 8.

- **P1 — [answer.rs:2687](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/src/answer.rs:2687): Place ranking merges items whose displayed leagues differ.** Persisted removed character items retain their last-seen league, while live items use the character’s current league, but the new grouping key includes only the location. Concrete case: character `c` has removed equipped item `z` from Hardcore and live equipped item `a` in Standard; a client request with membership `all`, sort `place`, ascending and limit 1 returns `a`, although Hardcore sorts before Standard. Grouping must preserve every component of the original comparison, including each item’s league, and pin this through the answer boundary. Real accounts meet this after league migration or Hardcore death when searching retained history.

- **P3 — [transients.md:229](/Users/tom/Development/GitHub/smallcatlabs/acquisition/audits/corpus-layout-2026-12/reports/transients.md:229), shape 1:** The claim that `named` “reads no text to order” exceeds what landed. `ranked` constructs and compares `Written` texts once per distinct key; reading this sentence as describing an entirely numeric ordering is incorrect. State that texts are read once per group, or remove the clause. This affects agents consulting the implementation record, without a runtime consequence.

- **Cases the brief accepts:** Decision 8 permits stopping with the documented memory misses after recording the allocator experiments.
- **Cases the brief accepts:** Increased kept-load time belongs to `layout-4k` and has no passing threshold here.
- **Cases the brief accepts:** Unbounded removed-item history is outside the memory promise.

- **What I did not check:** Execution-dependent done-when conditions are **not verified**; no builds, tests, measurements, recorded commands or remote CI checks were run, and external scratch evidence was not inspected.
- **Nitpicks:** The P3 record wording is a nitpick; the place-order regression is not.
- **What got in the way:** Nothing material; no brief, plan or prompt change is requested.
