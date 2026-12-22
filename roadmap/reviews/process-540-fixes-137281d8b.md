**af11dd801..137281d8b — The fix round’s done-when does not fully hold.**

### Findings

- **P2 — `tools/mock_world.py:54`, `tools/mock_world_test.py:80` — shapes 1, 2 and 8.** A definition truncated immediately after `ACQ_PROVIDER=mock` passes validation and starts the command without its private store, logs or keyring isolation. A tree build then defaults to the shared `target/dev-world`. The test truncates before the first assignment, and its normal-case expectations come from the same definition being tested. Require evidence that the entire definition was read, and pin a truncation after a valid assignment. An agent with a partially copied definition meets this on every invocation.
- **P2 — `tools/mock_world.py:142–146` — shape 1.** The deadline ends the caller’s wait while the approval thread continues reading and following redirects. A loopback responder that trickles a redirect body past the deadline can cause another request after `login()` has returned and killed `acq`. Bound and cancel the exchange itself, and pin the absence of subsequent requests. A faulty mock exposes this to long-lived Python callers such as the seat and bucket probe.
- **P2 — `tools/mock_world.py:192–195` — shape 1.** An `acq auth` that closes stdout without printing a URL and stays alive gets another five seconds regardless of the remaining deadline. With `deadline=0.5`, that path can take five seconds before cleanup. Use the remaining deadline throughout, and pin an EOF followed by a lingering child. This requires a faulty child or a test.
- **P2 — `tools/mock_world.py:231–235`, `.claude/skills/seat/seat.py:187` — shape 3.** Signal cleanup is installed only by the command-line entry point. Sending SIGTERM to `seat.py login` alone while it waits for approval terminates the Python parent without executing the shared function’s `finally`, leaving `acq auth` running. Cover cancellation at every supported entry point and test an importing caller. An agent cancelling a seat login can meet this.
- **P3 — `tools/arch-check.sh:1395` — shape 1.** Check 19 still misses valid assignments such as `export ACQ_NO_KEYRING==disabled`, whose value begins with `=`, and `ACQ_NO_KEYRING+=1`. Both leave the knob present. Refuse these assignment forms or narrow the stated guarantee and pin the supported grammar. Only an unusual hand-written tool is likely to expose this.
- **P3 — `tools/preflight-breakers.sh:380`, `tools/mock_world_test.py:97` — shape 10.** Both tests that exercised the actual keyring knob now use substitutes. Adding `ACQ_NO_KEYRING` to `LIVE_KEEPS` would let a rehearsal inherit disabled keyring access while both replacements stayed green. The named replacement runs in CI and retains the empty-value property, but loses the keyring-specific refusal. Keep a direct refusal case and distinguish breaker inputs from production assignments in check 19. This affects future changes to the live-driver exceptions.

### Cases the brief accepts

- The tracer rehearsal deliberately retains its keyring and driver-controlled environment. The revised skill correctly describes its refusal rule.
- The earlier intermediate commits’ retirement timing is deferred to the close.
- The historical corpus-memory drivers retain their original isolation code.
- The Rust harness retains its own scripted login and test-specific settings.
- The smaller remedy omits a full launcher, world-path validation and a PowerShell form.

### What I did not check

Execution, gate statuses, test counts and breaker results — **not verified**, as required by the read-only review. No live run was made.

### Nitpicks

The unusual keyring assignment spellings are nitpicks. The lingering-child deadline case is unlikely outside a faulty executable or test.

### Brief and prompt

The first review and the session’s rulings made the fix-round scope clear. The issue’s `persist-check.sh` reference is stale at this revision.
