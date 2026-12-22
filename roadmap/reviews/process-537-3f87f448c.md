27f87edb7^..3f87f448c — #537’s history-based check is implemented, but the done-when is not fully met.

### Findings

- **P2 — `.githooks/commit-msg:48` (shape 1).** The hook accepts a movable Git ref as a review SHA if its name consists entirely of hexadecimal characters. A branch named `deadbeef` pointing at a saved review satisfies `Review: deadbeef` locally, then a clean CI clone without that branch can reject the same close. Resolve an unambiguous object-ID prefix independently of refs and pin the case alongside `HEAD~1`. This affects agents using unusually named branches or tags.
- **P2 — `tools/githooks-breakers.sh:118`.** `close_case` ignores a failed `fresh` and proceeds with commands that write files, commit, switch branches and potentially run `git reset --hard`. If scratch repository creation fails before `cd`, those commands run in the preceding working directory. Follow `run_case` and `check_case` by reporting setup failure and returning before any fixture command. This affects developers running the breakers under filesystem or Git setup failures.
- **P3 — `tools/committer-check.sh:52–58` (shape 1).** The CI check can report every close clean after a failed message read or incomplete revision enumeration. A failed `git log` leaves an empty message, which the hook accepts as an ordinary commit, and process substitution discards `git rev-list`’s exit status. Require successful enumeration and message extraction before reporting success. This needs a Git or filesystem failure after the initial committer scan.
- **P3 — `.githooks/commit-msg:38–44`.** Command substitution drops trailing empty review entries. A valid `Review: <sha>` followed by an unfinished `Review:` passes, whereas reversing those lines produces a refusal. Validate each supplied review line independently, including empty ones. An agent drafting a multi-review close can meet this accidentally.

### Cases the brief accepts

- A review saved under another step prefix qualifies. The check establishes that a review file was added, leaving its relevance to the reviewer.
- Deleting a saved review after committing it preserves the historical evidence.
- A review saved only after the close cannot qualify at close time.
- Documents or tests alone may carry a nonempty `No review:` explanation. Its truth remains a human judgment.
- The number of reviews remains the owner’s decision under C176.
- Existing closes are left unchanged. CI skips review validation when the push’s previous tip is unavailable.

### What I did not check

Gate, breaker execution and reported test counts — **not verified**, as requested.

### Nitpicks

The hexadecimal-ref collision and trailing empty review entry are unlikely in ordinary use. The scratch setup failure deserves correction despite its rarity because the fixture performs destructive Git operations.

### Brief and prompt

The issue leaves the history-based alternative’s precise SHA grammar unspecified. Stating whether abbreviated object IDs qualify would make its acceptance boundary clearer.
