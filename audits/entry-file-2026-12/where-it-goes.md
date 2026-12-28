# Where each part of today's entry file goes

"Today" is `AGENTS.md` at `d348dc85d`; the draft is `AGENTS.md` as the
owner accepted it (#538).

| Today | Goes to |
|---|---|
| Intro, "What Acquisition is" | Kept, shorter. `README.md` is the users' document as its own first lines say; how to read a file's history before the root swap moves to `HISTORY.md` |
| Invariants, with their *Pinned:* lists | Kept, byte for byte |
| Hard rules: the build decides its world; rulings first; build order; the gate decides; outside text | Kept, shorter |
| Hard rules: no id in user-facing text | Cut: C116 has it, and `crates/acquisition-cli/tests/no_ids.rs` refuses one |
| Hard rules: tests at boundaries | Kept as a clause; `TESTING-NOTES.md` ("The journal is the contract surface") holds the one surface it names and C158 (a scenario crosses the frontend boundary) the other |
| The workspace table | Cut. Each crate's own module doc says what it holds and names its rulings; the draft says where to look |
| C1, C2, C4, C15 | `decisions/daemon.md` |
| C14 | `decisions/network.md` |
| C12, C46 | `decisions/frontends.md` |
| C34, C35, C47, C48 | `decisions/store.md` |
| C38 | `decisions/plans.md` |
| C79 | `decisions/trade.md` |
| C120 | `decisions/pricing.md` |
| C110, C122, C153, C154 | `decisions/process.md` |
| The part of C12, C34, C46, C47, C48, C79, C110, C120 that no check holds | A line each under "What no check will stop" |
| The part of C122 and C154 that no check holds | A line each under "Building and testing" |
| Principles | Cut. C182 holds the one in use |
| Where things live | The four homes a session needs mid-work are kept; the whole section moves to the `session-close` skill, which already points at it |
| Procedures | Cut: every session is shown its skills with when each applies. The draft names the three it depends on |
| Quality gate: the commands and the stage names | Cut: `tools/gate.sh` runs and names them. The check that kept the copy true goes with it |
| Quality gate: the breaker scripts | `tools/gate.sh`'s header |
| Quality gate: once per clone | `CONTRIBUTING.md`, which already sends a reader here for it. A Claude session's start hook sets the commit hooks |
| Quality gate: the Linux box | `.davit/setup.sh`'s header, which already points here for the commands |

Not in the note, and found while drafting: the crate table, the clone
setup and the Linux box had no fate there; today's "every ruling" is the
owner's, which C170 no longer says, so the draft leaves it out; and five of the moving rulings
(C12, C34, C46, C47, C48) are partly words that no check holds.

What the change then takes, in one step with its review: `tools/bothy.py`
and `tools/docs-check.sh` with their breaker scripts, the files under
`crates/` that sent a reader to `AGENTS.md` for rulings, and every pointer to a section that goes.
