`2a7bb2b7..8e02bd58` — The fix-round done-when does not fully hold. The comparison counts omitted evidence correctly, the finished-sum test isolates its guard, and the final commit explains the precision deferral to #484. Two gaps remain in the evidence and help fixes.

- **P2 · Shape 3 · [eval.rs:1425](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-search/src/eval.rs:1425)** — A nested sum with no readable subtotal still loses its readable term evidence. On the committed `pair` fixture, sort by `sum(2*sum(0.0001*"#% of Physical Attack Damage Leeched as Life"))`. The stored upstream line supplies `0.25`, but the inner product `0.000025` is unrepresentable. The outer evidence walk skips the inner sum before visiting its terms, so nesting makes the `0.25` and its source line disappear. Descend into a nested sum even when it has no subtotal to print, and pin the rendered row for that case.
- **P3 · Shapes 2, 6 · [search_json.rs:424](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-cli/tests/search_json.rs:424)** — The help test accepts a client example with a missing closing shell quote because `trim_matches` removes the opening quote and passes the remainder directly as one argument. For example, printing `'sum("# to maximum Life")` still passes the test, while a shell waits for the closing quote. Check that the printed span parses as exactly one shell argument before passing that argument to `acq`.
- **P3 · Shape 1 · [pseudo.rs:944](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-search/tests/pseudo.rs:944)** — The new assertion pins a misleading reason: “ten whole digits, the most a number the search reads has.” The client query `ilvl<10000000000` is accepted, and the same test supplies two accepted 18-digit bounds. Scope the reason to the ten-digit limit on a weighted result.

**Execution — not verified.** The requested read-only review excluded builds, tests, and the gate.

**Nitpicks.** The shell-quote gap and the wording of the ten-digit limit. The nested evidence loss also occurs with an ordinary stored `0.25` modifier.

**Brief, plan, and prompt.** No changes suggested.
