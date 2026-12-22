6893d9eef..50583fb0c — The fix round’s done-when does not fully hold. Both original P1 defects are structurally resolved, but the cancellation pin and two error paths have gaps.

## Findings

- **P2 — `crates/acquisition-desktop/tests/login.rs:319–349`** — The disconnect test starts a daemon without owning its cleanup. The first Sign in starts `acqd`, but dropping `Desktop` kills only the window. The harness allows the daemon 30 seconds before idle exit and gives scratch removal 10 seconds. A Windows runner can therefore fail cleanup while the daemon holds its files open. Ensure the daemon is stopped and awaited before scratch removal, including on failure. Every execution of this test starts the unmanaged daemon.

- **P2 — `crates/acquisition-verbs/src/login.rs:353–368` (shape 2)** — A successful login as another account loses the explanation of which account the window still shows when opening the new account’s files fails. With Alice displayed and Bob’s persisted intent file corrupt, signing in as Bob produces the success and storage warning but suppresses “This window still shows alice” because the error branch sets `other` to false. Determine account identity independently of opening its files and pin this combination. A real multi-account user with a damaged or inaccessible store can encounter it. The golden exercises the damaged file only with no account displayed.

- **P3 — `crates/acquisition-desktop/tests/login.rs:327–348` (shape 2)** — Sleeping five milliseconds after writing a client request establishes neither that the handler started nor that it was still running when disconnected. All twenty readings can finish before their connections close, or the final uninterrupted `over` can complete the login itself. Force an observable interleaving that holds the relevant work across disconnection and establish completion before permitting another reading to finish it. This is a test-only gap in the cancellation pin.

- **P3 — `crates/acquisition-daemon/src/daemon/login.rs:941–953` (shapes 1, 3)** — Every upstream OAuth error is described as a browser denial, although `error=server_error` and `error=temporarily_unavailable` are recognized outcomes that establish no denial. The callback page and the daemon’s corresponding failure sentence share this assumption. Reserve denial wording for `access_denied` and describe other errors as authorization failures. A real user can encounter this during a rare upstream failure.

- **P3 — `crates/acquisition-verbs/tests/daemon.rs:1187–1208` (shape 1)** — The source scan cannot establish its claim that every spelling of the login command is caught. A daemon refusal containing `"run acq \` followed by a continued source line beginning `auth"` produces `run acq auth` at runtime but matches neither scanned line. Other matching lines keep `named > 0` true. Test the rendered refusals or narrow the claim to literal single-line occurrences. This affects maintainers introducing a new spelling.

## Cases the brief accepts

- A window retains its launch account across subsequent successful logins, including another account’s login.
- Closing a window leaves its daemon login alive. A later launch with missing intent opens on Sign in and warns about starting empty.
- Multiple persisted accounts without a selector still prevent launch, pending #612.
- A concurrent terminal login can supersede the window’s login because the protocol identifies no starter.
- `--no-window` requires manually opening the displayed login link.
- Editing sync policy still requires the terminal.

## What I did not check

Execution, gate status, browser behavior, test counts and deliberate rule-breaking checks — not verified, as requested.

## Nitpicks

The source scan’s coverage claim is a nitpick. The OAuth wording concerns a rare upstream response. The cancellation test and daemon cleanup deserve correction.

## Brief and review prompt

The amended brief resolves the original conflict over callback wording. I would explicitly require the other-account explanation to survive a storage failure and require the disconnect test to establish the interleaving it claims.
