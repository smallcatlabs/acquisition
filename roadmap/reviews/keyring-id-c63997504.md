`caabecf6e^..c63997504` — The brief’s source-level done-when holds; execution is not verified.

- **P3, shape 10 — [crates/acquisition-daemon/src/daemon/tests/refresh.rs:1329](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-daemon/src/daemon/tests/refresh.rs:1329):** After removing held-name restoration, this test repeats the ordinary restore-load failure already pinned by `c144_restore_reads_through_the_credential_store_and_reports_a_failed_load` in `login.rs`. Its concrete case is persisted input naming an account whose keyring load returns `access denied`. Move its additional “no missing-entry message” assertion into the existing test and retire this redundant pin, preserving one holder per behaviour. Only test maintainers meet this duplication; both tests run in every full gate.

Cases the brief accepts:

- Legacy credentials under usernames remain untouched and restore nothing; the account must log in again.
- Index entries lacking a uuid restore no session; reauthentication supplies the identity.
- Real worlds belonging to one OS user continue sharing an account’s keyring entry.
- A mock username colliding with an id can lose an abandoned legacy item on save or clear; the brief explicitly accepts that cost.
- A rejected bearer’s failed rewrite preserves the refresh grant and warns; restarting before a successful refresh can send the rejected bearer once more.

What I did not check: builds, tests, gate results, OS keyring behaviour, release archives, or live GGG traffic, as instructed. I found no production defect by inspection.

Nitpicks: the P3 finding above is maintenance-only and has no demonstrated user-facing failure.

Brief, plan, and prompt: no obstacle encountered.
