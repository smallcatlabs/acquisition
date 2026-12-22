`56f59d0e8..fb067985e` — The three previous findings are addressed, but the fix rounds’ done-when does not fully hold.

## Findings

- **P2 — `crates/acquisition-verbs/src/login.rs:147–149,232–237` (shape 3)** — The new several-account opening loses the warning that signing in can recreate missing prices and sync policy empty. In a persisted store containing Alice and Bob, remove Alice’s annotations file and launch without `--account`. The window names both accounts and invites a login. Signing in as Alice then creates an empty file without the backup warning that selecting Alice explicitly would have shown. Preserve decision 12’s warning before the writing door runs, including when opening over several accounts. This affects real multi-account users after a lost file or an interrupted first login. The new browser test at `window.rs:4241–4267` already constructs this state.

- **P3 — `crates/acquisition-verbs/src/login.rs:396` (shape 7)** — A known login UUID is passed through the human selector resolver, which also matches usernames. In a persisted index where one account’s username equals another account’s UUID, signing in as the latter produces `AmbiguousAccount` despite the daemon supplying its exact identity. Resolve a known UUID through `Index::by_id`, reserving name selection for an absent UUID. This requires a hand-made index or an exceptionally unlikely upstream name.

- **P3 — `crates/acquisition-verbs/tests/daemon.rs:1029–1036,1052–1063` (shape 10)** — The replacement tests named by `540c21653` hold less than the retired cases. The comparison with the plain login runs only with healthy files. The remaining damaged-file rows never show Bob while Bob signs in. The helper test also never exercises a completed login after logout through `SignIn::read`, or verifies that the same-name account’s files actually opened by UUID. Keep those boundary cases with outcome comparisons instead of additional golden sentences. These are test coverage gaps involving uncommon persisted states and logout timing.

- **P3 — `crates/acquisition-desktop/tests/login.rs:139` and `crates/acquisition-desktop/tests/window.rs:4222` (shapes 3, 10)** — Two sibling assertions still repeat the complete success sentence held by the verbs golden. A wording-only change to “the login succeeded” still requires both desktop tests to change. Assert the successful account and the adapter’s resulting state, leaving the sentence to the golden. Maintainers encounter this on a wording change.

## Cases the brief accepts

- A terminal login started while the window waits can be taken for its own.
- Two accounts sharing a name can be confused if the latest session disappears before the status reading.
- `acq auth` still opens account files by name pending the wire change.
- A window standing in no account accepts whoever signs in, including after an explicitly named account proved incomplete.
- An unnamed launch over several accounts requires a new login and may replace a live session.
- Signing in as another account leaves the displayed account unchanged.
- `--no-window` requires opening the link manually.
- Editing sync policy still requires the terminal.

## What I did not check

Execution, gate status, browser behavior, deliberate rule-breaking and live GGG behavior — not verified, as requested.

## Nitpicks

The UUID-selector collision and repeated success wording are nitpicks. The missing backup warning and weakened retirement coverage warrant fixes.

## Brief and review prompt

Decision 11 now requires neutral denial wording, but the done-when at `roadmap/briefs/desktop-581.md:112–114` still requires frontend-specific denial wording. Update that line to match the ruling.
