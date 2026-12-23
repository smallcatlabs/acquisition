27f10396c — The fix round’s done-when is partially met. Both previous findings are addressed in code, but the second lacks a regression case.

**Findings**

- **P3 · Shape 4 · `crates/acquisition-plan/src/place.rs:646`** — The fallback still produces no character offer when the realm is inferred. With no policy and only persisted PoE2 characters whose upstream listing omitted `league`, bare `acq tabs` reaches `no_tabs` with `realm == None`. `find` excludes those characters because they have no league, and the fallback collects an empty list. Use the inferred realm when no league resolves and pin that case. This requires an uncommon upstream state that the store explicitly supports.
- **P3 · Shape 2 · `crates/acquisition-verbs/tests/documents.rs:4690–4701`** — The corrected helper accepts the trailing policy offer, but no committed tabless case exercises it. Eleven persisted PoE2 leagues without a policy would exercise the original failure. Add that case to the existing table and verify ten character offers followed by the expanded policy offer. This is a test coverage gap only.
- **P3 · Shape 3 · `crates/acquisition-verbs/tests/documents.rs:4423–4424`** — The comment says an empty store without a policy leaves a read with nothing to offer, contradicted by the new fixture immediately below. Qualify the comment or remove that clause. This affects maintainers only.

**Cases the brief accepts**

- A stash-capable league takes precedence over PoE2 for bare `tabs` under C236.
- Direct stash jobs retain their endpoint refusals.
- Manually priced PoE2 items remain blocked from shop rendering.

**Not verified** — Builds, tests, gate status and runtime behaviour, as required by the read-only review.

**Nitpicks** — All three P3 findings. The first affects an uncommon account state, the second concerns regression coverage, and the third is wording alone.

**Brief and prompt** — The cited review clearly identified the two fixes to assess. No prompt change needed.
