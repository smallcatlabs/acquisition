777797ecb^..e2214b264 — The issue’s done-when holds by inspection. The window uses the shared migration path, and the regression test covers the released schema version.

### Findings

- **P3 — `crates/acquisition-verbs/src/login.rs:163`** — Startup now requires an annotation writer’s lock even when both persisted files are current. Hold an immediate transaction on an account’s WAL-mode annotations database beyond the five-second default wait. The previous window could read the committed state, while `account.open()` now fails in `Annotations::prepare` at `annotations.rs:960`. Preserve read-only access to current annotations and take the writing path only when needed. A real account can meet this with a stalled concurrent writer, rarely.
- **P3 — `README.md:354–357` (shape 1)** — The update instructions promise migration on the first read and an older daemon’s departure within an hour of last use. An intent-only read such as `acq policy show` leaves old facts untouched, and `ACQ_IDLE_SHUTDOWN=7200` permits a two-hour idle wait. Name the first facts read and describe the hour as the default idle timeout, subject to outstanding work. Ordinary users meet the first distinction, and users with customized settings meet the second.
- **P3 — `AGENTS.md:145`, `crates/acquisition-desktop/src/main.rs:13` (shape 3)** — The workspace entry still describes the desktop account as read-only, and the revised module heading says “read and not written.” Starting over an alpha.1 account now writes its facts database before serving the window. Distinguish startup migration from subsequent read-only access in both summaries. Every maintenance agent encounters the workspace entry.

### Cases the brief accepts

- An older daemon holding the world prevents migration. The window can still exit before displaying anything until that daemon stops.
- Migration makes the facts file unreadable by the older release. The README discloses that cost.
- A missing annotations file still leads to Sign in. Signing in recreates empty intent, with the existing advice to restore a backup first.
- The verbs test changes the schema stamp on a current database. That isolates the frontend’s choice of opening path. The store’s existing migration tests separately exercise the missing columns and indexes of populated older files.

### What I did not check

Execution, the gate, and the reported rehearsal against the released archive — not verified, as requested.

### Nitpicks

The concurrent annotation writer is unlikely in practice. The two documentation findings are wording-only.

### Brief and prompt

The issue was sufficient to judge the change. No change to the review prompt needed.
