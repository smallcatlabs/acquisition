4b9332af — the fix-round done-when does not fully hold: legacy credentials still permit the original P1 failure.

- **P1 — `crates/acquisition-daemon/src/auth.rs:577`, shape 2:** An entry without `account` passes the ownership check for every account, so credentials persisted by the parent commit can still restore the wrong session. Concrete persisted input: index rows `Twin#1/u-a` and `Twin#1/u-b`, with B’s pre-fix keyring entry under `Twin#1`. Both sessions restore B’s tokens; a valid client request for A can then write B’s inventory into A’s facts file. The added restart test writes only the new credential format. Restoration must establish ownership before installing a session: reject ambiguous legacy credentials and require login, or verify their profile UUID, with a regression case using pre-fix credentials.

- **Not checked:** Builds, tests, gate results and runtime behavior are **not verified**, because execution was prohibited; external issue contents were unavailable.
- **Nitpicks:** None; the remaining finding can corrupt account facts despite requiring an uncommon account-name collision.
- **Brief:** Legacy credential compatibility needs an explicit ownership rule alongside the exclusion of keyring entry names.
- **Plan:** Include a restart from credentials written by the parent commit, alongside the fresh-login restart.
- **Prompt:** No change needed.
