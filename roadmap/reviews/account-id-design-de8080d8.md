04b9037f^..de8080d8 — the brief’s done-when does not fully hold; C210 and C211 still have unfilled `Pinned:` fields.

- **P1 — `crates/acquisition-store/src/index.rs:539`: Two persisted accounts sharing a recorded username still share one keyring credential.** Concrete case: A remains indexed as `Twin#1` after an upstream rename, then B logs in as `Twin#1`; both index entries survive, but B’s save overwrites the name-keyed credential. On restart, `load_reached` loads B’s tokens into both ID-keyed sessions, so a client requesting A can fetch B’s inventory into A’s facts file. The new same-name test stops before restart. The fix must bind restored credentials to the correct account ID and prevent one account’s save or logout from overwriting or clearing another’s credential.

- **P2 — `crates/acquisition-verbs/src/diagnose.rs:311`, shape 3:** Diagnostic redaction still discards a second account’s identity when its username matches an earlier row. With persisted entries `Twin#1/u-a` and `Twin#1/u-b`, and journaling disabled, the second row contributes no redaction needle, so the login log’s `u-b` survives in output advertised as ready to paste publicly. Retain every account’s UUID and facts-file stem regardless of shared usernames; deduplicate replacement needles afterward.

- **P3 — `crates/acquisition-cli/src/run.rs:40`, shape 3:** The `Ctx.account` comment still says `auth check` and `auth logout` send the selector as typed. A reader following that statement would send `Twin#1`, which the new daemon refuses. Update or remove the obsolete exception so the comment describes resolution to an ID.

- **Not checked:** Builds, tests, gate results and live behavior are **not verified**, as execution was prohibited; external issue text was unavailable.
- **Nitpicks:** The stale `Ctx.account` comment is a documentation nitpick; the persistence and redaction failures are not.
- **Brief:** Excluding keyring entry names leaves the same-name identity guarantee incomplete; the scope needs to permit collision-safe credential handling.
- **Plan:** Extend the same-name scenario through restart and logout.
- **Prompt:** No change needed.
