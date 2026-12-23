56bb1cfcea4d336c4569b296a9c211d65cf11991 — Issue #645’s done-when holds on static review, with two minor findings.

**Findings**

- **P3 · Shape 4 · `crates/acquisition-plan/src/place.rs:644`** — A stash refusal can leave the reader without a next step. With an empty store and no policy, client input `acq tabs --realm poe2` produces `Found::Nothing`, an empty list of places and no character offer. Offer the realm’s stored characters without a league when none can be resolved. A real account can encounter this before its first character listing.
- **P3 · Shapes 2 and 10 · `crates/acquisition-verbs/tests/documents.rs:4680–4691`** — The new test branch identifies the refusal by its English wording and assumes every offer is a character read. With eleven persisted PoE2 leagues and no policy, `Places::told` correctly appends the offer listing every league, which this helper would reject. Match `Listed::Tabless` directly and check the trailing offer separately when `left_out > 0`. This affects future test coverage, with no demonstrated production failure.

**Cases the brief accepts**

- A stash-capable league takes precedence over PoE2 when resolving bare `tabs`, including when only the policy’s PoE2 leagues are excluded and the store supplies the eligible league. C236 governs this choice.
- Direct stash jobs retain their existing endpoint refusals. The issue requires that the answers stop recommending those jobs.
- Manually priced PoE2 items remain blocked from the shop. The new answer explains that limitation and offers price status.

**Not verified** — Builds, tests, gate results and runtime behaviour, as required by the read-only review.

**Nitpicks** — Both P3 findings. The first affects an account without a known league, and the second affects a test case outside the committed fixture.

**Brief and prompt** — The issue’s done-when was sufficient to review the change. No change to the prompt is needed.
