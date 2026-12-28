0323e10a1^..df0758f0f — the brief’s done-when does not fully hold: the reported belt mismatch remains outside the approved markup exception.

Findings:

- **P2 — crates/acquisition-search/src/game_text.rs:105, shape 1.** The writer accepts tiered unidentified items without evidence for their clipboard format: persisted input with `identified: false, unidentifiedTier: 3` passes the unsupported-field check and receives ordinary `Unidentified` text. No captured pair covers this field, although the existing card renderer recognizes its displayed tier. Return a reason until its clipboard treatment is established and pinned. Real accounts meet this upstream shape; the ground-truth record documents three such items.

Cases the brief accepts:

- Older unreduced markup differs from the writer’s reduced text; explicitly accepted by the owner.
- Missing chart shapes and resonator sockets produce reasons instead of invented text.
- A skin line with no sign in the body is omitted; decision 3 permits that omission, although its equality bar remains unresolved.
- PoE2 cards have neither copy text nor a button.

What I did not check:

- Census results, browser-test execution, and the gate: **not verified**, as requested. I read committed files and affected callers, avoiding the unrelated working-tree edits.

Nitpicks:

- None of the findings above concerns only a hand-made state.

What I would change:

- Clarify whether decision 3’s permitted omissions count against its equality bar; the skin case currently satisfies the omission rule while failing the literal bar.
