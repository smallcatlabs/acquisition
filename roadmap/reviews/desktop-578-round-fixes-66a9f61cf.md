`66a9f61cf` fixes both runtime regressions and strengthens the idle-exit test. The fix-round done-when holds only in part because the failed-apply golden can still be regenerated without the failure reason.

**Findings**

- **P3 · [daemon.rs:1142](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-verbs/tests/daemon.rs:1142) · Shape 2.** For the restored apply whose seven children fail without a session, a report containing only `job 27 failed:` and `each failed child's own result says why` passes the fact assertions after regeneration. The checked-in fixture shows the child rows, but the assertions never require a row to identify a child and say why it failed. Require a staged child’s target and no-session reason in the rendered report. The false pass is test-only. The input is a persisted job resumed without credentials, a case a real account can meet after restart.
- **P3 · [daemon.rs:846](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-verbs/tests/daemon.rs:846).** The scripted-peer setup reads the real daemon’s handshake without a deadline. If that daemon accepts the local IPC connection and never completes the reply line, both new tests can wait until the outer runner intervenes, before either reaches its intended fault. Bound the handshake read with the harness’s hang ceiling and identify the setup failure. This affects tests only, during a daemon regression or stall.

**Cases the brief accepts**

- A terminal result recovered from the ledger can lack progress times the round never observed.
- A spent plan can name another submitter’s job. Stop leaves that job alone.
- Readings less than one poll apart neither confirm nor clear a halt.
- One click starts one round, even when its result reveals more work.

**Execution** — Gate status, test counts, and runtime behavior were not verified because the review was read-only.

**Nitpicks** — The handshake timeout concerns an unlikely test-setup stall. The missing failure-reason assertion bears directly on the prior review’s acceptance condition.

**Brief and prompt** — No change needed for this fix round.
