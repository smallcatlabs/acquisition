`66f9bf5c9^..9f27e3481` — The brief’s done-when is partly met. One retired assertion is weaker, and the runner does not consistently enforce its stated rules.

### Findings

- **P2 · `crates/acquisition-search/tests/cases/acceptance.cases:251` · Shape 10.** AQ5 loses the requirement that each sorted row carry exactly one value. The old `sort_value` rejected anything except a singleton array. The new nested wildcard flattens the arrays, so `[110,95]`, `[]`, `[92]` across the three rows passes. Check `/rows/*/values/# [1,1,1]` alongside the values. This affects an agent reviewing a real search regression that assigns sort values to the wrong items.
- **P2 · `crates/acquisition-search/tests/cases.rs:111,209,276–280` · Shape 1.** A missing dependency between questions discards every difference already collected for the row. For example, remove `zero.offers.explain` from AQ3’s answer and its checks at lines 215–216 fail, then `follow` panics and replaces those failures with a panic message. The independent context request and later queries are skipped too. Preserve accumulated differences, report the unavailable dependency beside its question and continue independent checks. An agent meets this whenever a regression removes an offered request or a field used by `as`.
- **P2 · `crates/acquisition-search/tests/cases.rs:224–258` · Shape 1.** A row containing only `case a`, `why the rule` and `@ use acceptance` passes without asking anything. Deleting a row’s last question and its checks can therefore silently retire its coverage while leaving its ruling citation intact. Require every row to execute at least one checked question. This is an ordinary fixture-editing mistake.
- **P3 · `crates/acquisition-search/tests/cases.rs:138` · Shape 1.** The count step ignores the remainder of its path. `/rows/#/id 1` passes on any one-row answer without reading `id`. Require `#` to terminate the path, or evaluate the remaining path against the count. Only a hand-written malformed check meets this.
- **P3 · `crates/acquisition-client/tests/harness/world.rs:213–215,349–367` · Shape 1.** The highest placeholder number does not establish that every argument was consumed. `shape tab2 {"id":"$2"}` followed by `tab2 ignored t1` accepts an unused first argument. Require every supplied position to be referenced, or reject gaps in shape definitions. Only a hand-made shape meets this today.
- **P3 · `crates/acquisition-client/tests/harness/world.rs:323–331` · Shape 1.** The claim that these are the daemon’s request parameters is too broad. A fetch of `pc/Standard/m1/s1` records only realm and league, omitting the tab and substash identifiers the daemon uses. The previous acceptance fixture supplied both identifiers. Narrow the comment to the parameters needed for successful fixture ingest, or supply the complete request parameters. This affects test evidence, particularly a future malformed-response fixture, and has no demonstrated effect on ordinary account searches.

### Cases the brief accepts

- The printed-ID loop and whole-total comparison remain in Rust because the row language cannot express them completely.
- The additional fixture syntax and relative timestamps in seconds carry the design’s stated readability cost.
- CLI and MCP case conversion, the other seeds, metamorphic tests and trade oracle remain outside this step.
- The one-time equivalence comparison was removed as the brief requested.

### What I did not check

Execution evidence, including the gate, `ACQ_CASES=full`, planted faults and the removed equivalence comparison, was **not verified** under the read-only review instructions.

### Nitpicks

The count-path suffix, skipped shape argument and request-parameter wording are nitpicks for unlikely cases. The three P2 findings warrant correction.

### Brief and review process

The brief would benefit from naming the planted faults or a fixed record of them, so a reviewer can distinguish the intended coverage from the commit message’s aggregate count.
