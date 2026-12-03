b14056ff^..d34b41f8 — the done-when does not fully hold: unknown-source placement differs from decision 4.

- **P3 — crates/acquisition-search/src/panel.rs:118; shape 2.** `OtherLines` enters the bonded block when the conditional separator stands. Concrete persisted input derived from upstream: `explicitMods:["E"], bondedMods:["B"], omenMods:["O"]` produces `[E] | [B,O]`. Decision 4 requires unknown-source lines to stay last in the explicit lines’ block. Pin the complete partition; the bonded case in `tests/panel.rs:355` currently accepts this placement.
- **P3 — crates/acquisition-search/src/panel.rs:3; shape 11.** The module comments point readers to step W5, repeated at line 140, although `AGENTS.md` requires current code comments to describe the rule without step history. Remove those references and retain the extract citation and current explanation.

Execution-dependent done-when lines—including extraction reproducibility, browser behavior, measurements and the gate—are **not verified**; no code was executed, as requested.

Nitpicks: both findings are minor. The first requires an unknown source alongside explicit and bonded mods; the second concerns documentation alone.

Brief: spelling out fallback placement across the conditional separator would remove ambiguity. Plan: no other issue identified. Prompt: nothing impeded the review.
