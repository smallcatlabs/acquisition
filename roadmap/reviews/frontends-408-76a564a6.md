`76a564a66b4d0b2cfb800bde12360acfb9878682` — Issue #408’s done-when is incomplete. The platform test checks that the URL is one argument, including `&` and `#`. The commit records that the Windows run opened no page.

- **P2 · Shapes 1 and 3** — `crates/acquisition-loopback/src/lib.rs:264` reports whether the opener process started, but `crates/acquisition-cli/src/web/mod.rs:607`, `crates/acquisition-cli/src/auth_cmd.rs:42`, and `crates/acquisition-desktop/src/launch.rs:179` tell the user the page opened. The commit records a concrete counterexample with a locally generated loopback URL in a Windows SSH session. All three callers should describe the launch attempt accurately and keep the printed address usable for manual opening.

**Not verified:** Test and gate results, and end-to-end delivery of the query and fragment to a Windows browser. This was a read-only review.

**Nitpicks:** None.

**Brief feedback:** The issue should name `acq auth` alongside the web and desktop callers because it uses the same opener.
