1ffe7a81..20eea1f9 — the brief’s done-when is only partly established; the main paths and references landed, with these defects remaining.

- **P2 — `crates/acquisition-verbs/src/frontend.rs:692`, shape 4:** Clearing an absent policy tells the user to create one. **Failing client input:** `acq policy clear` on an account with no policy, including immediately after a successful clear. Returning `Fault::NoSyncPolicy` invokes the compilation remedy in `ways.rs`: “declare one first”, followed by a policy-setting command. A clear-specific absence response must explain that nothing remains to clear without directing the user to recreate it.

- **P3 — `crates/acquisition-verbs/src/frontend.rs:699`:** A clear naming the correct revision cannot remove a policy whose stored value is malformed JSON. **Failing persisted input:** a live policy at revision 1 whose value is `{`, followed by `policy clear --if-revision 1`. `at_revision` returns `AnnotationError::Unreadable`, so execution never reaches the store’s deletion path that deliberately accepts unreadable values. Hold C151’s recovery rule, as price and saved-search clears do: permit deletion at the named revision and return an unreadable prior with no undo.

- **P3 — `crates/acquisition-verbs/src/frontend.rs:596`, shape 6:** A conflict can offer a merge that predictably fails when replayed. **Failing persisted/client combination:** a stored version-99 policy at revision 1 and a valid version-3 merge submitted with revision 7. The offer changes the revision to 1 but preserves merge mode; replay then fails with `StoredUnreadable`. Offer generation must consider whether the stored policy can be merged, suppressing that retry and explaining the whole-replacement option when it cannot.

- **Not verified:** build, tests, gate, execution-dependent done-when lines, the external delegation issue, and completed review/close requirements; this was a read-only review, and the range contains no close.

- **Nitpicks:** The third finding is an uncommon compatibility edge case. Malformed-row recovery is also uncommon, but explicitly required by C151.

- **Brief:** Both #214 optimizations already exist at the base commit; remove that stale work item.
- **Plan:** No further objection.
- **Prompt:** No change needed.
