`e5c5ad397` — The fix round’s done-when holds in part. Startup now carries the strictly read dead-grant marks into the daemon, but the halt estimate, fetch test, and recovery advice still have gaps.

- **P2 · Shape 7 · `crates/acquisition-daemon/src/daemon.rs:944`** — A waiting job without a keyed route gets an ETA of zero even when the dispatcher holds it for the rest of the daemon’s lifetime. At a zero ceiling, a daemon-created `probe` or a client-submitted mock `whoami` therefore shows “starts next.” Use the dispatcher’s `sends_unrouted` rule when computing estimates. Pin one of those jobs alongside the existing local `sleep` case.
- **P2 · Shape 2 · `crates/acquisition-cli/tests/world.rs:580`** — The legacy-state test can fail on a healthy daemon because its wait ends one exchange too early. On a fresh mock route, `HEAD /fetch` returns 204 and increments `rails.sends` to one. If the status poll lands before `GET /fetch` completes, the immediate journal assertion finds no 200. Wait for a journal entry matching `GET /fetch` with status 200, then check the persisted account’s dead-grant mark.
- **P2 · Shape 1 · `crates/acquisition-store/src/world.rs:1250`** — Startup and diagnosis still advise deleting valid persisted state for recoverable read errors. For example, file-descriptor exhaustion prevents opening `rails.json` regardless of its contents. Following the printed remedy loses the dead-grant marks. For an I/O failure, direct the operator to resolve the reported cause and retry. Reserve removal for state that cannot be recovered.
- **P3 · Shape 2 · `crates/acquisition-daemon/src/rails.rs:1148`** — The permission test checks the remedy only if the function under test returns an error. A regression that treats `PermissionDenied` as a clean start also skips the assertion on an ordinary Unix account. Use an independent file read to determine whether the fixture actually denies access, then require the daemon reader to refuse it and name the access-preserving remedy.

**Not verified:** Runtime behavior and the gate’s exit status, as this review was read-only.

**Nitpicks:** None. The permission-test gap can conceal a fail-open startup regression.

**Brief and prompt:** The commit explicitly names and explains the closure wording it leaves in place. The fix-round instructions make that disposition reviewable.
