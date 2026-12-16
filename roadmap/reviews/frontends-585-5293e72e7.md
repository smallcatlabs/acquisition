`ed71ac79e` + `5293e72e7` — The source, fixture, and test conditions in “Done when” hold. Decision 5’s inventory of deferred wording is incomplete.

**Findings**

- **P2 · Shape 3 · `crates/acquisition-store/src/annotations.rs:664`** — The commit message omits production formatters that belong in the #589 inventory. Both `AnnotationError::Busy` arms tell the reader to run the command again when another process holds the annotations file. This is local write contention that a real CLI or MCP user can encounter. The same inventory gap includes a daemon refusal to a client logout request when keyring cleanup fails (`daemon/login.rs:648`), and the outcome written when the daemon restores a persisted profile-fetch job whose login was lost (`daemon/queue.rs:79`). Those are rarer local failure paths. Record the formatter and triggering condition for each in the #589 handoff. The runtime wording is explicitly deferred.
- **P3 · Shape 1 · `crates/acquisition-cli/tests/world.rs:810`** — The commit message overstates which caller the strengthened assertion covers. The test invokes `submit fetch`. If `apply_plan` alone passed `None`, this assertion would still pass and a CLI user whose apply hit the daemon ceiling would lose the `jobs` hint. Both callers are correct in the reviewed tree. Narrow the coverage claim to `wait_for_job`.
- **P3 · Shape 1 · `crates/acquisition-verbs/src/refresh.rs:1225`** — The new comment says every round text is made with no command. The same round fixture’s failed-child report contains `run `​`acq auth` from the daemon when a real account lacks a session. Scope the comment to the halt’s job-list hint or remove it.

**Cases the brief accepts**

- A desktop click in an uncovered league can give the cause alone. The chooser lists leagues held in the store and cannot promise a policy-covered choice.
- Desktop startup can still name `--account` on the launching terminal.
- Sign-in and policy editing can still direct the user to the terminal pending #581 and #302.
- A stopped or replaced daemon can require terminal action while a round is open. Update returns the open round and Stop attaches to cancel it. Recovery is deferred to #588.
- Client, store, and daemon remedies can still contain commands pending #589. The finding concerns their inventory.

**Not verified:** Gate status and runtime behavior. The review was read-only.

**Nitpicks:** Both P3 findings concern wording. The P2 omission affects the next worker’s inventory.

**Brief change:** Define the inventory unit as a production formatter and its distinct remedy branches. That makes two `Busy` arms, a persisted job outcome, and a command reused by two logout refusals straightforward to account for.
