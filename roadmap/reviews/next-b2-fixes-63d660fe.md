63d660fe — the fix-round done-when does not fully hold: MCP routing is fixed and pinned; human commands still lose the captured provider in real mode.

- **P2 — [crates/acquisition-verbs/src/frontend.rs:373](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-verbs/src/frontend.rs:373), shapes 3 and 6:** Omitting `ACQ_PROVIDER` for `ggg` lets the remedy inherit the terminal’s provider. Concrete case: client request `tabs {}` against a real-mode MCP with an empty persisted index under `/tmp/acq-real` returns `ACQ_STORE_DIR=/tmp/acq-real acq auth`; pasted into a terminal exporting `ACQ_PROVIDER=mock`, it targets `/tmp/acq-real/mock`, leaving the real-mode refusal unresolved. The shared command maker must explicitly select the captured provider, including `ggg`, and pin this case with an opposing terminal provider.

- Execution-dependent criteria, including tests and the gate: **not verified**, because execution was prohibited.
- Not checked: live GGG behavior or current CI; neither is evidence contained in this commit.
- Nitpicks: none; independently configured MCP and terminal environments are supported usage.
- Brief: no impediment to reviewing this fix round.
- Plan: no separate implementation plan was supplied.
- Prompt: no impediment.
