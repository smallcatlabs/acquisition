`48ced9ae` — The fix-round done-when is partly met. The notice now describes current holdings and survives a refused search, but its commands still fail for an account with an existing policy outside PC Standard.

- **P2 · Shapes 1 and 6 · `crates/acquisition-verbs/src/frontend.rs:413`** — The page tells every account with no held league to run the same two commands “in this order.” For a persisted policy covering only PC Hardcore, the create-only write fails its revision check, then the Standard refresh fails because the policy does not cover Standard. The desktop test installs the example policy itself, so it misses this case. Give an account with an existing policy a refresh for a scope it actually covers, and pin the case with a policy different from the example.
- **P2 · Shape 3 · `crates/acquisition-desktop/src/page/draw.js:545`** — The chooser puts both commands in a paragraph inside a pane with `overflow: hidden`. In a narrow window, the policy JSON is a single long word that can extend beyond the pane and be clipped. The browser assertion reads `textContent`, which includes clipped characters. Give the chooser the wrapping and scrolling needed to read the entire command, as the list notice already has.
- **P2 · Shape 3 · `crates/acquisition-verbs/src/frontend.rs:408`** — In PowerShell and cmd.exe, pasting either command changes `ACQ_PROVIDER` and `ACQ_STORE_DIR` for subsequent commands in that terminal. A user who pastes the window’s mock-world command into a terminal configured for another store will send their next bare `acq` command to the mock store. Use command-local settings or disclose their persistence as `Frontend::act` already does.

**Execution** — not verified. The requested read-only review excluded the build, tests, browser, and gate.

**Nitpicks** — None. Each finding affects a user following the displayed instructions.

**Brief and prompt** — The fix-round brief would be sharper if its existing-policy case named a league different from the first-run example.
