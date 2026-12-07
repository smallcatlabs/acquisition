`55467c6e` — The fix-round done-when partly holds. The window no longer guesses a league, the chooser wraps and scrolls, and the notice discloses persistent shell settings. The first-run command sequence can still leave the window’s store.

- **P2 · Shapes 2 and 6 · `crates/acquisition-cli/src/plan_cmd.rs:113`** — In a POSIX shell, the window’s provider and store assignments apply only to `acq policy`. With no persisted policy, its answer prints a bare `acq policy set`. If the terminal defaults to another store, pasting that second line either fails to find the account or writes a policy in the other store if the same account exists there. Preserve the window’s world through the suggested write. The desktop test at `crates/acquisition-desktop/tests/window.rs:543` checks only the command prefix. Run the returned line from a terminal pointed at a different mock store and check which store received the write.
- **P3 · Shapes 6 and 7 · `crates/acquisition-verbs/src/frontend.rs:457`** — `ShowPolicy` and `FirstRead` separately format `--account` and its value, losing the leading-hyphen handling the previous notice got from `option_words`. For a persisted mock account named `-Newcomer#1`, shell quoting preserves the string, but clap still reads its leading `-` as an option. Give both acts one command builder using `option_words`, so that account is passed as `--account=-Newcomer#1`.

**Execution** — not verified. The requested read-only review excluded builds, tests, browser execution, and the gate.

**Nitpicks** — The leading-hyphen account case is unlikely in practice.

**Brief and prompt** — The fix-round brief would be sharper if its first-run case followed the returned write command from a terminal whose default store differs from the window’s.
