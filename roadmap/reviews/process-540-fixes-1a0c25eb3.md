**6d084bec7..1a0c25eb3 — The second fix round’s done-when does not fully hold.** All six previous findings have corresponding changes and tests, but the cancellation tests and definition readers still have gaps.

### Findings

- **P2 — `tools/mock_world_test.py:233–239,319–327` — shape 2.** The cancellation test mistakes an exited, unreaped login for a running process. Killing the seat caller orphans the login, and on a Linux container whose PID 1 does not reap adopted children, `os.kill(pid, 0)` continues to succeed for the zombie after its deadline. The gate then fails despite successful cleanup. Distinguish termination from reaping, or arrange for the test to adopt and reap the orphan. Agents running the gate in such containers meet this on every run.
- **P2 — `tools/mock_world_test.py:252,313,325` — shape 2.** The deadline tests wait indefinitely for the command whose deadline they test. If the login regresses to blocking on the trickling redirect, `communicate()` never returns and `trickles()` never releases the response. Give the test an independent outer deadline and clean up its processes and responder on failure. This affects gate runs when precisely the regression being tested recurs.
- **P3 — `crates/acquisition-client/tests/harness/mod.rs:200–214`, `tools/mock_world.py:56–61` — shapes 1 and 7.** The two readers disagree about which complete definitions are valid. For example, `ACQ_*` followed by `END 1` passes the Rust reader and creates a harness environment without world assignments, while Python refuses it. Conversely, Python accepts an assignment ending in `*` that Rust rejects. Require both readers to enforce the same grammar and require at least one prefix and assignment, with matching malformed cases. Only a hand-edited definition with a matching end count exposes this.
- **P3 — `tools/mock_world.py:25,249–256` — shape 1.** The module promises that every command runs or prints nothing when the definition cannot be read whole, but `login` and `approve` never read it. With `mock-world.txt` missing, a direct `login` still starts `acq` in the inherited environment. Limit the promise to commands that construct or inspect the environment, or validate the definition before dispatch. An agent invoking the command directly from a damaged checkout can meet this.

### Cases the brief accepts

- Killing the Python caller outright leaves the login command responsible for its own deadline.
- Killing the login itself with SIGKILL leaves `acq` to the daemon’s login bound and the approval child to the mock’s answer.
- Check 19 excludes constructed names and commands that take variable names as separate words.
- The tracer rehearsal retains its keyring and driver-controlled environment.
- The preflight breakers deliberately assign the actual keyring knob and are exempted by path.
- The Rust harness retains its scripted login and test-specific settings.
- Historical corpus-memory drivers remain unchanged.
- The smaller remedy omits a full launcher, world-path validation and a PowerShell form.
- Earlier intermediate commits’ retirement timing remains deferred to the close.

### What I did not check

Execution, gate statuses, test counts and breaker results — **not verified**, as required by the read-only review. No live run was made.

### Nitpicks

The definition grammar disagreement and the module’s overbroad promise are nitpicks for unusual checkout states.

### Brief and prompt

The supplied rulings made the cancellation tradeoffs clear. The issue’s reference to `persist-check.sh` remains stale at this revision.
