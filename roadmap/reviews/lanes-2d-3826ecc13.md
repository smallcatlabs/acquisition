425dcaba8^..3826ecc13 — lanes-2d’s substantive done-when holds by inspection; its literal grep criterion has an unrelated match.

- **P3 — [crates/acquisition-cli/tests/goldens/web/jobs_opened.txt:12](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-cli/tests/goldens/web/jobs_opened.txt:12), shapes 1 and 3:** The updated page promises that the next daemon “resumes them” while listing a job the new restore deliberately excludes. Concrete persisted input: waiting job 24, kind `no-such-kind`; an earlier build’s open `probe` has the same behavior. Remove or qualify the resumption promise in its producer, `web/page.rs:5056`, and update the golden; no recovery machinery is needed. A real user upgrading with an open old probe can meet this on every subsequent offline Jobs visit.

- Cases the brief accepts:
  - Open unknown-kind rows remain untouched and are logged again at each start; readable open jobs in their trees fail.
  - Finished unknown-kind rows remain until normal retention and answer by id with their kind.
  - Schema-7 plans are refused and must be compiled again.
  - Live-run drivers’ terminology remains outside this step’s scope.

- Not verified: builds, tests, gate statuses, breaker results and runtime behavior; execution was expressly excluded.

- Nitpicks: the sole finding is a wording nitpick; no P1 or P2 defect found.

- Brief improvement: narrow the literal `"probe"` grep to job-kind uses; it currently also matches the unrelated timing measurement at `tools/window-bar.py:989`, so its stated output condition cannot hold as written.
