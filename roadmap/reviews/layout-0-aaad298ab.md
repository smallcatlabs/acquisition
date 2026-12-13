4648d5dfa^..aaad298ab — the brief’s done-when does not fully hold: the row generator can accept incomplete measurements.

Findings, most severe first:

- **P2 — [corpus-bytes.rs:1907](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/examples/corpus-bytes.rs:1907): a landing error hangs the process.** After the answering thread starts, a failed `store.record`, corpus load, or validation returns before setting `stop`; the thread scope then waits forever for the answering loop. Concrete case: SQLite reports disk full during recording while the previous corpus remains answerable. Stop and join the worker on every exit path. This affects an audit agent encountering a storage failure or the valid persisted-input case below; ordinary players do not run this example.

- **P2 — [measure.py:924](/Users/tom/Development/GitHub/smallcatlabs/acquisition/audits/corpus-memory-2026-12/measure.py:924), shapes 1 and 8: `row` accepts partial failed runs as complete evidence.** `drive` saves checkpoints and the nonzero exit before refusing a run, but `row` checks neither exit status nor the required reload count, and treats an unexplained missing landing as “none.” Concrete persisted measurement input: successful phases, warm and one-shot readings followed by a reload process that errors after its twentieth checkpoint; `row` still prints a row for a table defined as forty reloads. Require complete successful readings and either complete landings or an explicit permitted omission. An audit agent can meet this during a failed million-item measurement without editing any files.

- **P2 — [corpus-bytes.rs:1920](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/examples/corpus-bytes.rs:1920): landing validation rejects valid socketed items in the newly supported owner-shaped worlds.** The corpus includes socketed gems as separate items, while `ids(body)` collects only top-level ids and the expected count assumes popping one entry removes one item. Concrete persisted input: the selected tab contains socketed equipment followed by a loose item; removing the loose item leaves the gem in `in_tab` but absent from `ids(body)`. Compare the identities and counts of the complete ingested item trees, or explicitly select an eligible tab. This affects audit agents whose copied account has socketed equipment in the selected tab; it also triggers the first finding’s hang.

Cases the brief accepts:

- Repeating the owner’s vocabulary provides a floor; the record states that limitation and the omission of intent and removed items.
- Cutting at a whole location permits a small overshoot of the requested population.
- The owner copy lands no tab because it has no response file; that omission is explicitly permitted and recorded.
- Worker sweeps, MCP curves, and platform measurements are deferred as specified.

Execution, gate status, measured counts, timings, and row 0’s numerical readings: **not verified**; this was a read-only review, and the private raw readings are outside the commit.

Nitpicks: none of the findings above; their inputs arise from ordinary account data or failed audit runs.

Brief/prompt: make successful completion and reading completeness explicit requirements for `row`, alongside its existing commit-consistency requirement.
