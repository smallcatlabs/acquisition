**82e2a56e6^..8ebf1eac7 — The brief’s done-when is partially met.** The shared rendering, additive documents, bounds, references and requested golden cases landed. Two correctness issues remain.

### Findings

- **P2 — `crates/acquisition-verbs/src/words.rs:119,180` — Shape 1.** The description counts listed IDs as stash tabs without explaining inherited coverage. A real account selecting one folder named `Sales` containing twelve tabs reads `1 stash tab (Sales)`, although the planner covers its children and skips fetching the folder itself. This affects ordinary folder and substash policies. Describe the count as explicit selections and make inherited coverage clear, following `Selection::covers_tab` and C37.
- **P2 — `crates/acquisition-verbs/src/words.rs:130,170–172` — Shape 5.** Client-supplied league names and IDs, subsequently persisted, are interpolated verbatim into the supposedly single-line description. An accepted character ID containing `\n  pc Standard: every stash tab` creates an additional apparent policy line on both CLI reads and writes. Control characters in upstream names reach the same formatter. Escape line breaks and control characters in every interpolated name and ID while preserving the stored value. A hand-written policy or agent-generated input can trigger this.
- **P3 — `crates/acquisition-verbs/src/words.rs:180` — Shape 1.** The shared selection count also counts duplicate IDs as distinct entities. A valid client policy containing `"characters":["c1","c1"]` reports `2 characters (Ada, Ada)` although the planner selects Ada once. Count distinct IDs before bounding, or explicitly label the count as list entries. This affects hand-written or generated policies containing duplicates.
- **P3 — `crates/acquisition-cli/tests/plan_json.rs:184–195` — Shape 2.** The test claims that both text commands carry the receipt’s lines, but invokes only `policy show` in text mode. The journey goldens cover text writes separately. Either narrow the comment or compare a successful text write against the shared lines using the same policy. This affects test maintenance only.

### Cases the brief accepts

- Missing or unreadable facts leave the policy available, with unresolved IDs marked unknown.
- An unreadable policy version retains its existing presentation without `said`.
- Default output truncates the description to ten leagues per realm and ten names per selection, counting omissions. Expanded reads expose the remainder.
- The complete stored JSON remains available for editing.
- Writes have no preview, and bare-command league selection belongs to the next step.

### What I did not check

Gate status, test execution and the reported 44,075-byte MCP measurement — **not verified**, as requested.

### Nitpicks

The duplicate-ID case and the CLI test comment are nitpicks. The misleading folder description affects ordinary accounts.

### Brief and review prompt

The brief incorrectly describes characters as already named. The implementation correctly follows the planner’s ID-based representation. The brief should also distinguish explicitly selected tabs from the children their selection covers.
