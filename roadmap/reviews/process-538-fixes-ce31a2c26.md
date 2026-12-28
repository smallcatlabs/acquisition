ce31a2c26 — both prior findings are fixed and pinned by inspection; the full done-when is not established without execution evidence.

- Findings: none. The timeout path checks for browser exit before retrying; the new fixture stages inherited stderr and checks refusal without relaunch. Cleanup assertions now wait for termination and accept zombies. These concern local subprocess state, not client requests, persisted store input or GGG responses.
- Cases the review accepts:
  - Up to three startup attempts, with nominal waits totalling 60 seconds, before any page test runs; the test body remains single-run.
  - A killed child awaiting reaping counts as terminated even while its PID remains.
- What I did not check and why: builds, tests, gate status, runtime timing and test count are **not verified**, because execution was prohibited.
- Nitpicks for unlikely cases: none.
- Brief, plan or prompt friction: none; the named review supplies clear acceptance criteria for this fix round.
