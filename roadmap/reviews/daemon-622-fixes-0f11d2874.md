**0f11d2874 — The fix round’s done-when holds by inspection.** The P2 remedy is corrected and pinned, and the P3 finding is explicitly declined with a reason.

### Findings

None.

### Cases the issue accepts

- A missing index remains an empty index, preserving first login.
- A failed profile job retains its upstream body without publishing a session or saving credentials.
- An index that becomes unwritable after a successful read remains a later failure.
- The declined P3 remains possible. A sufficiently long store path loses the filename from the bounded diagnostic.

### Not checked

Execution, gate status and test counts — **not verified**, as requested.

### Nitpicks

The previously reported P3 remains a nitpick for unusually deep store paths.

### Brief and prompt

Nothing impeded the review. The prior review and commit message identify both findings and their dispositions clearly.
