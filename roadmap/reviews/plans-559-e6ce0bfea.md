`e6ce0bfea` — The brief’s done-when does not fully hold. A concurrent listing update can invalidate a skip before the daemon records it, and the requested CLI golden omits the JSON apply report.

**Findings**

- **P1 — `crates/acquisition-daemon/src/daemon/kinds.rs:473`.** The dispatcher commits a skip after checking only that the job is still waiting. It can read persisted facts that omit tab `G`, then an upstream listing can land on another lane, restore `G`, and mark the waiting job unjudged. The first task can still end that job as skipped and let its parent report success without fetching `G`. Require the negative judgment to still be current under the final lock. Pin the interleaving in which the landing invalidates the judgment before `end`. This is a narrow race on a real account with overlapping listing and stash work.
- **P2 — `crates/acquisition-cli/src/jobs_cmd.rs:479`, shape 7.** Every successful offline text result reads the persisted job twice to choose its renderer. For a large stash result, the second read loads the outcome again just to inspect `kind`. For an apply, a ledger read error or concurrent retention prune on that second read silently selects the bare-payload renderer even though the first read obtained the complete apply record. Carry the kind from the record that supplied the outcome. The duplicate read affects ordinary offline use; the wrong rendering requires a race or read error.
- **P3 — `crates/acquisition-cli/src/cli.rs:459` and `crates/acquisition-mcp/src/describe.rs:27`, shapes 1 and 3.** Both surfaces describe a skipped job as unsent. An upstream 429 followed by a persisted listing that drops the target leaves one GET in the journal, exactly as the new daemon test requires. Describe the send or retry that the dispatcher withheld, and update both references where applicable. Users and agents meet the misleading wording when investigating this uncommon retry path.
- **P3 — `crates/acquisition-mcp/src/server.rs:943`, shape 1.** `job_result` says a parent carries `children`, `failed_children`, and `skipped_children`. An ordinary successful apply with one skipped child puts its tally at `payload.children` and omits `failed_children`. Specify the success and failure tally paths and when detail arrays are present, so an agent can read the result using the tool’s description.
- **P3 — `crates/acquisition-cli/tests/apply_loop.rs:529`, shape 2.** The test checks JSON from `acq result`, while the golden records only the text apply and text child result. A regression that drops `skipped_children` from `refresh --apply --json` can pass these checks. Capture the JSON apply report for the equivalent seeded state in the same golden. This is a test-coverage gap for an ordinary CLI client.

**Cases the brief accepts**

- A fresh client submission for an unlisted tab is refused before a job exists.
- An upstream 404 remains a failed fetch and fails its parent.
- Child detail stops at ten rows while the tally retains every skipped ID.
- The live driver’s interpretation of `skipped`, plan compilation, and broader web-page changes belong outside this step.

**Not verified:** Gate, tests, reference regeneration, and runtime behavior. The review was read-only.

**Nitpicks:** The 429 wording is the only finding I would call a rare-case wording nit. The concurrency window is narrow, but it can produce a wrong success.

**Brief or prompt:** No blocker.
