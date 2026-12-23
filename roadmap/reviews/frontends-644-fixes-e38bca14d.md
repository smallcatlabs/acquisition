e38bca14dcde902dd4fb08cdb26539b28069a560 — Fix-round done-when incomplete. The account-selection defect is removed and pinned. The previous review’s P3 remains unresolved.

### Findings

- **P3 — `crates/acquisition-cli/src/store_cmd.rs:1008` (shape 3).** Live text still prints `-` for an absent upstream realm while stored text and JSON identify it as `pc`. An upstream `{"id":"Standard"}` reproduces the discrepancy. Apply and pin the same absent-realm default in both text renderers, preserving raw JSON, or explicitly explain why the discrepancy is accepted. The commit explains removing disk enrichment but does not address this finding. Only users receiving the uncommon upstream shape encounter it.

### Cases the brief accepts

- Live `acq leagues` now reports GGG’s answer alone. The stored command retains PoE2 discovery, and the transcript pins the distinction.
- No first contact with `/account/leagues/poe2`. The existing admission refusal and unchanged-journal assertion remain.
- Live JSON preserves GGG’s response. Stored JSON carries disk evidence.
- Before the relevant listing is fetched, the policy receipt explains the missing evidence and the plan may omit the unknown-league note.

### What I did not check

Gate, test execution and live GGG behavior — **not verified**, as requested.

### Nitpicks

The remaining P3 is a nitpick for an uncommon upstream response.

### Brief or prompt

The fix-round criterion could explicitly allow removing the operation that caused a defect when a boundary test pins its absence. That approach resolves the previous P2 here.
