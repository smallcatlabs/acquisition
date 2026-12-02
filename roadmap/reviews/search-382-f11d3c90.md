fa3e249c^..f11d3c90: implementation done-when holds; optional #392 is explicitly left unchanged; review response and close remain pending.

- **P3 — crates/acquisition-search/src/derive.rs:91 — shape 3.** The module description still presents `Item Level` as universal after introducing the corpse exception. For persisted input `{"frameTypeId":"Necropolis","ilvl":76}`, it predicts `Item Level: 76`, while the card, `show` and phrase search use `Monster Level: 76`. Document the frame-dependent wording here too, or remove the universal example.
- No behavioural or invariant defects found in the changed paths and affected callers.
- Gate/test execution and measured byte totals: **not verified**, as requested; the captured site bundle was also unavailable for independent inspection.
- Nitpicks: the P3 documentation finding above.
- Brief: the optional scope of #392 was clear.
- Plan: no separate plan was supplied.
- Prompt: distinguish implementation acceptance from review-response and close bookkeeping, which this range still awaits.
