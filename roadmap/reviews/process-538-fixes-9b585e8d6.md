9b585e8d6 — the message’s acceptance claims are not fully met: an exited browser can be retried, and the cleanup test has a race.

Findings, most severe first:

- **P2 — [crates/acquisition-desktop/tests/browser.rs:76](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-desktop/tests/browser.rs:76):** The new test assumes that signalling a child guarantees its PID has disappeared. Concrete interleaving: `pkill` signals the sleeping child, `Proc::drop` kills and reaps its shell before that shell reaps the child, and `kill -0` succeeds for the orphaned zombie, failing the test despite successful termination. The harness waits for the parent only. Synchronize the assertion with child termination and distinguish a zombie from a running process. This affects the synthetic fixture on Unix gate runs, depending on scheduling and orphan reaping; a Linux container without a reaping PID 1 makes it particularly exposed.

- **P3 — [crates/acquisition-client/tests/harness/browser.rs:1069](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-client/tests/harness/browser.rs:1069):** A timeout is classified as a hang without checking whether the browser exited, so the new retry can conceal an exit. Concrete input: a stand-in’s first launch runs `sleep 600 &` and exits with status 2; the descendant keeps stderr open, producing a timeout rather than channel disconnection, and a second launch that listens is accepted. Refuse a confirmed browser exit regardless of whether descendants retain stderr, and pin that case. This is demonstrable with a hand-made process tree; its frequency with real Chromium is unknown. Both findings concern local subprocess state, not frontend requests, persisted store input or GGG responses.

Cases the message accepts:

- Retrying startup before any page test runs, up to three attempts with nominal startup waits totalling 60 seconds, is intentional; the test body remains single-run.

What I did not check and why:

- Builds, tests, gate status, runtime timing and test count: **not verified**, as execution was prohibited.
- The historical Chrome stack sample and switch experiments have only the commit message’s account as evidence.

Nitpicks for unlikely cases:

- The P3 inherited-stderr exit case is the finding I would call a nitpick unless reproduced with the actual browser. The new test’s cleanup race directly affects the gate.

Prompt or plan friction:

- With no brief or issue, I treated the message’s startup retry, child cleanup, exit refusal and single-run claims as the acceptance criteria.
