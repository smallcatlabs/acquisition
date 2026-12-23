b769a3e08620a33a311704683936caca7754c921 — The fix round’s done-when holds on static review. All three previous findings are addressed.

**Findings**

- **P3 · Shape 1 · `crates/acquisition-verbs/tests/documents.rs:4363–4364`** — The test’s documentation claims every offer naming a place is sent and answers there, but line 4404 skips `Way::Characters`. The new eleven-league case checks all ten character requests structurally without executing them. Narrow the documentation to describe which offers are executed and which are checked structurally. This affects maintainers only.

**Cases the brief accepts**

- A stash-capable league takes precedence over PoE2 for bare `tabs` under C236.
- An unreadable persisted policy falls back to stored facts under C236, as in the eleven-league fixture.
- Direct stash jobs retain their endpoint refusals.
- Manually priced PoE2 items remain blocked from shop rendering.

**Not verified** — Builds, tests, gate status and runtime behaviour, as required by the read-only review.

**Nitpicks** — The P3 finding concerns an existing documentation overstatement. It does not undermine the regression coverage requested by the previous review.

**Brief and prompt** — The cited review made the fix round’s acceptance criteria clear. No change needed.
