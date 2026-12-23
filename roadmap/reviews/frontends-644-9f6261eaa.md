9f6261eaac660813e48192f6ca1b3805665aa3fc — The done-when holds for the reported case, but not for every supported league-list shape.

### Findings

- **P1 — `crates/acquisition-verbs/src/leagues.rs:484` (shape 1).** A fetched entry without a realm suppresses the separately identified PoE2 league. Given upstream `{"leagues":[{"id":"Standard"}]}` and a stored PoE2 character in Standard, even `--stored --expand --json` returns only the realm-less entry, with holdings summed across realms. The same wildcard match in `crates/acquisition-store/src/lib.rs:1117` suppresses a PoE2 note even without a PoE2 character. A PC list must not establish membership in another realm merely because its entry omits the realm. Preserve explicit disk evidence separately and reconcile the existing wildcard test in `ages.rs:56`. This requires an uncommon upstream shape already supported by the store.
- **P2 — `crates/acquisition-cli/src/run.rs:279` (shape 7).** The live command resolves its account again after waiting for the job. If the sole indexed account changes from A to B during that wait, the command can append B's stored leagues to A's fetched answer. If another account joins instead, the ambiguous second lookup silently drops the stored leagues. Retain the account selected for submission through rendering. A real multi-account user can meet this during concurrent account changes, though the timing is uncommon.
- **P3 — `crates/acquisition-mcp/src/describe.rs:78` (shapes 1, 3).** The store description still promises “null and no leagues if never,” although the new `documents.rs` test explicitly expects two leagues with `fetched_at: null`. Describe the absence of the fetched PC list separately from disk rows. Update the obsolete policy-note descriptions in `crates/acquisition-verbs/src/frontend.rs:1061,1384` as well. An MCP agent inspecting a PoE2 account before its first league fetch meets this in ordinary use.
- **P3 — `crates/acquisition-protocol/src/realm.rs:270`, `crates/acquisition-daemon/src/daemon/tests/sessions.rs:397` (shape 10).** The new refusal wording is pinned in three crates, including the CLI golden. A wording change now requires three edits. Keep the wording in the golden and retain the lower-level acceptance, refusal-kind and route checks. This affects maintainers whenever the refusal is reworded.

### Cases the brief accepts

- No first contact with `/account/leagues/poe2` is required. The daemon refuses unsupported realms without introducing another send path.
- Live `acq leagues --json` remains the complete upstream response. Stored JSON exposes the additional disk evidence.
- A plan omits an unknown-league note when its relevant list was never fetched. The policy receipt carries that warning under C126.

### What I did not check

Gate, test execution and live GGG behavior — **not verified**, as requested.

### Nitpicks

The duplicated wording pins are a maintenance nitpick. The account-selection race is uncommon but can mix two accounts' answers.

### Brief or prompt

The brief should explicitly settle whether the existing realm-less wildcard rule survives the new requirement to identify leagues by their own realm.
