445dc9679 — #621’s functional done-when holds on static review, with two documentation qualifications.

### Findings

- **P3 — `crates/acquisition-cli/src/cli.rs:1003`, `README.md:230` (shape 1).** The new wording promises daemon startup and keyring clearance too broadly. With two known accounts, no daemon and no `--account`, logout refuses without starting one. With `ACQ_NO_KEYRING=1`, it succeeds without clearing anything. Qualify startup on selecting an account and clearance on an enabled, successful keyring operation. Real multi-account users can encounter the first case routinely.
- **P3 — `crates/acquisition-cli/src/cli.rs:1007–1009` (shape 1).** Help promises a command that clears the entry on every index-write failure. When keyring deletion succeeds but the persisted account index cannot be updated, `daemon/login.rs:681–703` reports the successful deletion and failed write without a retry command. Promise a retry command only where clearance remains outstanding. This requires an uncommon filesystem failure.

### Accepted cases

- Startup restores credentials without refreshing them. Previously queued jobs may independently refresh and send before logout lands.
- A repeated logout of the sole known account succeeds even without a live session.
- An ambiguous account selection with no running daemon refuses without spawning one.
- A selected account uses the normal connection policy, including replacement of an incompatible daemon.
- A disabled keyring leaves credentials untouched and reports that outcome.

### Not checked

Execution, gate status, test counts and platform-specific keyring behaviour — not verified, as required by the read-only review.

### Nitpicks

The second finding is a nitpick. The first concerns an ordinary multi-account configuration, though its defect is confined to wording.

### Brief and prompt

The issue gives no explicit done-when list. I used successful logout without a running daemon and its two requested startup-cost checks as the acceptance criteria.
