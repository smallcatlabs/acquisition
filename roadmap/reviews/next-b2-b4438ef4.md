085074e2^..b4438ef4 — the brief’s done-when does not fully hold: some MCP remedies never reach the reader.

- **P2 — [crates/acquisition-mcp/src/told.rs:582](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-mcp/src/told.rs:582), shapes 2 and 3:** The new table bypasses production’s `failed` routing, hiding remedies discarded by its JSON-RPC error branches. Concrete client input: `submit_job {"kind":"profile","account":"GERWARIK"}` against a running daemon that rejects that selector returns “see `accounts`” but no accounts offer; an incompatible daemon similarly loses the newly added `next`. Both share one cause: those branches never consume the refusal document. Preserve the existing error codes while carrying the shared remedy fields, and pin them through production routing.

- **P2 — [crates/acquisition-verbs/src/fault.rs:212](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-verbs/src/fault.rs:212), shapes 3 and 6:** The new human-action commands omit the provider and store they must repair. Concrete reading: an MCP configured with `ACQ_PROVIDER=mock` and a custom `ACQ_STORE_DIR` receives client request `tabs {}` against an empty persisted index; its `next` tells the person to run bare `acq auth`, which from an unconfigured terminal opens the default real world and leaves this refusal unresolved. `STOP_DAEMON` has the same scope loss. Human remedies must name the frontend’s captured world, as the existing no-daemon remedy does.

- Execution-dependent criteria, including tests and the gate: **not verified**, because execution was prohibited.
- Not checked: live GGG behavior or current CI; neither is evidence contained in this committed range.
- Nitpicks: neither finding; separately configured MCP and terminal environments are supported usage.
- Brief: distinguish parameter parsing from acceptance by the receiving verb in the table’s criterion.
- Plan: no separate implementation plan was supplied.
- Prompt: no impediment.
