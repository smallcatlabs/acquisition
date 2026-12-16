`f034cf2dd` — The brief’s done-when does not fully hold. The round can hide a stalled daemon, and the golden omits reachable document states.

**Findings**

- **P2 · [refresh.rs:1183](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-verbs/src/refresh.rs:1183)** — A round can report healthy progress after its daemon connection has stalled. If the daemon answers job status and the child tally but stalls on `DaemonStatus`, `closures_over` returns an empty list and `stranded` treats the same connection’s error as no halt. The document then has no `fault` and asks for another read in one second. Preserve the typed stall for the round so it shows the fault and retries in five seconds. A real account can meet this during a daemon stall. The failing input is local IPC.
- **P2 · [jobs.rs:191](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-verbs/src/jobs.rs:191)** — The refactor makes delivery of an already-read progress line depend on a later IPC request succeeding. If the daemon supplies terminal status and the tally, then disconnects before answering `Result`, `wait` now returns the error without handing the callback the final line or its times. Previously it called the callback first. Preserve a completed progress reading across a subsequent error and pin that ordering with a failed result request. This affects a real CLI wait interrupted during that interval.
- **P3 · [daemon.rs:780](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-verbs/tests/daemon.rs:780) · Shape 2** — The idle-exit test accepts any child exit, including a crash on the first completed-round read, and can execute zero reads if the child exits between the two `try_wait` calls. Require the loop to exercise the completed round and check that the daemon exited successfully from idle shutdown. This is a test-only false pass.
- **P3 · [daemon.rs:910](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-verbs/tests/daemon.rs:910) · Shape 1** — The golden claims each document state, but it records neither an empty plan nor a failed apply. A fully fresh account takes the distinct `Apply::Nothing` rendering. A failed child exercises the failure reason and the rule that `landed` omits the remaining-work line. Add both to the existing golden with assertions for those facts. The empty plan is ordinary persisted account state. A child failure can arise from a real upstream response.

**Cases the brief accepts**

- A retained terminal result read from disk has no terminal progress times when the round never observed them.
- A spent plan may name another submitter’s job. Stop leaves that job alone.
- Readings less than one poll apart neither confirm nor clear a halt. One click starts only one round, even when its result reveals more work.

**Execution** — Gate status, test count, and runtime behavior were not verified, per the read-only review request.

**Nitpicks** — The idle-test exit race is unlikely in practice. The missing golden cases concern ordinary product states.

**Brief** — Decision 2 should specify when an already-read progress line reaches the caller if the next IPC request fails.
