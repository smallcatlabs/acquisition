d82258b4 — the brief is partly met: #394’s refresh sequence and #402’s Item tooltip are corrected, but two wording defects remain.

- **P3 — `crates/acquisition-mcp/src/server.rs:980`, shape 1:** “a daemon not reached” promises a JSON-RPC error, although ordinary daemon absence returns an `isError` result. Concrete client input: `cancel_job {"id":1}` with no daemon running; `attach()` produces `Fault::NoDaemon`, which `failed()` returns as a tool refusal. The instructions must distinguish absence from connection failures and describe the actual error fields, or omit this classification.
- **P3 — `crates/acquisition-cli/src/web/page.rs:2774`, shape 3:** The Base tooltip and its sibling at line 2782 still explain their limitation by saying the search orders rows by a number. Hovering Base or Location now contradicts the adjacent Item tooltip and the implemented `sort: name`. One cause holds both: the numeric-only explanation survived outside Item. State that those specific sort keys are unavailable, or remove that explanation; update the shared comment and corresponding goldens together.

- **Not checked:** Builds, tests, gate results and runtime behavior — not verified, as execution was prohibited. Review covered the committed diff, affected callers, generated wording changes and relevant checklist rows.
- **Nitpicks for unlikely cases:** None; both findings concern ordinary wording, without an observed behavioral regression.
- **Brief:** It supplies no explicit done-when list; I treated its stated outcomes and the supplied issues as acceptance criteria.
- **Plan:** No separate plan was supplied.
- **Prompt:** No change needed.
