`e7b3977dc^..9c92a1254` — the brief’s done-when does not hold: the committed row reports missed load-time targets.

- **P2 — [STEPS.md:420](/Users/tom/Development/GitHub/smallcatlabs/acquisition/audits/corpus-layout-2026-12/STEPS.md:420):** The recorded kept loads exceed row 3 at both million-item worlds, and the owner-shaped warm one-shot exceeds it by 76%. Concrete readings: 3,705 versus 2,132 ms, 1,081 versus 1,055 ms, and 3,620 versus 2,053 ms respectively. These affect ordinary searches and reloads on large accounts. Completion requires meeting the stated medians or an explicit change to the acceptance criteria; explaining the pricing contribution does not satisfy them.

- **P3 — [block.rs:918](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/src/corpus/form/block.rs:918), shape 2:** Wide-number presence tags are accepted as unrestricted words, so malformed persisted bytes can decode instead of becoming a miss. Change a present number’s tag from `1` to `2`: validation succeeds, but `Fixed::six` silently reads the number as absent. The panic property passes this case without pinning the brief’s vocabulary-refusal requirement. Validate every discriminant in the list grammar and pin rejection. Only corrupted or hand-made kept bytes meet this case; frontend requests and ordinary GGG responses cannot produce it.

- **P3 — [form.rs:7](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/src/corpus/form.rs:7), shape 3:** The module doc still says kept loads decode into `Kept`/`Item` structs before making their normal form, contradicting the new direct block-to-body path. An agent reading the required module doc receives the old architecture. Update or remove that description; this affects maintainers reading the module.

Cases the brief accepts:

- Trusted stored hashes may cause duplicate stored values; equality is checked before reuse.
- The 1,074 MB worst case beside `named` and the dirty-memory ceiling are recorded without a bar for this step.
- Derived one-shot peaks above 1,000 MB fall outside the cap specifically imposed on loads from kept bytes.

What I did not check: gate, test, CI, timing and memory execution are **not verified**; this was a source-only review, without external-world inspection.

Nitpicks: the malformed-tag case is unlikely in practice; the stale module description is a documentation nitpick.

Brief: state explicitly whether the ask-regression cap includes `owner`; the new record assumes it does not.

Plan and prompt: nothing else obstructed the review.
