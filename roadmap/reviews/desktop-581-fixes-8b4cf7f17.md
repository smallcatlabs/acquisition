cd3304cc0..8b4cf7f17 — The second fix round’s done-when does not fully hold. All five previous findings are addressed in their reported cases, but account identification still has an ambiguity.

## Findings

- **P2 — `crates/acquisition-verbs/src/login.rs:382–387` (shapes 1, 7)** — When the persisted index contains two accounts with the same username, `another` falls back to comparing names and suppresses the explanation that the window still shows a different account. Open the window for `u-a` named `Twin#1`, then sign in as `u-b` named `Twin#1`. The index correctly refuses the ambiguous selector, but the fallback declares the names equal. The daemon already exercises this upstream and persisted state in `c210_two_accounts_under_one_name_each_send_as_themselves`. Determine identity from reliable account IDs where available, preserve uncertainty otherwise, and pin the ambiguous case. This affects a rare real multi-account state involving name reuse.

- **P3 — `crates/acquisition-desktop/tests/window.rs:3847–3852` (shape 3)** — The existing test name and comment still claim that a refusal survives every reading until another click. The new successful-login reading is an explicit counterexample. Qualify the claim to cover readings that do not complete a successful login. Maintainers encounter this when reading the adjacent tests.

- **P3 — `crates/acquisition-desktop/tests/window.rs:4099` (shape 10)** — The browser test repeats the exact success sentence already held by the verbs golden. A wording-only change now requires another desktop test edit. Assert the successful outcome and disappearance of the refusal, leaving the sentence to the golden and the DOM comparison to `draws_login`. This affects maintenance only.

## Cases the brief accepts

- The cancellation test runs only on Linux, using the kernel socket list and process signals.
- The source scan covers whole, single-line command occurrences and explicitly excludes constructed or continued spellings.
- A window retains its original account after another account signs in.
- A concurrent terminal login can supersede the window’s login.
- Multiple persisted accounts without a selector still prevent launch.
- `--no-window` requires opening the displayed link manually.
- Sync policy editing still requires the terminal.

## What I did not check

Execution, gate status, browser behavior, test counts and deliberate rule-breaking checks — not verified, as requested.

## Nitpicks

The stale test description and repeated golden wording are nitpicks. The same-name account case is rare but affects what a user is told about the inventory displayed.

## Brief and review prompt

The six-cell login table covers file-opening outcomes well. I would add an explicit identity case for two UUIDs sharing one username, which the daemon already supports.
