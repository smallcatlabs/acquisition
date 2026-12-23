`a455a71ee` — The fix round’s done-when is partly met. All six reported examples are addressed, but the dependency failure rule remains incomplete.

### Findings

- **P2 · `crates/acquisition-search/tests/cases.rs:108–109,241,289–293` · Shape 1.** A `follow` whose path exists but holds an invalid request still discards every difference collected for the row. For example, an AQ3 regression emitting `"request": null` reaches `from_value(...).expect(...)`, losing earlier failures and skipping the independent context request. Treat failure to deserialize a request obtained from an answer as a reported dependency fault and continue the row. Pin this alongside the missing-path case. An agent meets this when search answer serialization regresses. The input is generated search output.
- **P3 · `crates/acquisition-search/tests/cases.rs:136–144` · Shape 1.** The rule that `#` ends its path is enforced only when traversal reaches an array. On an answer with no rows, `/rows/*/matched/#/id []` passes because the wildcard never visits its suffix. Validate the path syntax independently of the answer and pin an empty wildcard case. Only a hand-written malformed check meets this.

### Cases the brief accepts

- The printed-ID loop and whole-total comparison remain in Rust.
- World-file syntax and relative timestamps retain the design’s accepted readability cost.
- CLI and MCP conversion, other seeds, metamorphic tests and the trade oracle remain outside scope.
- The one-time equivalence comparison remains removed as requested.

### What I did not check

The gate, `ACQ_CASES=full` and the claimed rerun of 35 planted faults were **not verified** under the read-only instructions.

### Nitpicks

The count-path suffix behind an empty wildcard is a nitpick. The loss of accumulated diagnostics warrants correction.

### Brief and review process

The prior review was identifiable from the issue number. Naming its file directly in the fix commit would make the review target unambiguous.
