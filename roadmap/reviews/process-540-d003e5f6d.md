**aa389bc8e..d003e5f6d — The brief’s done-when does not fully hold.** The shared definition and login landed, but shell isolation can fail open, and the structural check and retirement evidence have gaps.

### Findings

- **P2 — `tools/mock_world.py:82` — shape 1.** The shell generator interpolates inherited environment names directly into executable shell text. A parent process can supply a name such as `ACQ_X; echo unexpected`, which the generated `eval` executes as a second command. This is inherited process input, independent of client requests, persisted data and GGG responses. Refuse names that cannot be represented safely as shell identifiers before emitting any commands. Only a hand-made environment is likely to meet this.
- **P2 — `.claude/skills/mock-session/SKILL.md:22`, `.claude/skills/seat/SKILL.md:140`, `tools/mock_world.py:4` — shapes 3 and 6.** The documented `eval "$(python3 …)"` succeeds with empty input when the generator fails, leaving the previous environment intact. For example, an unreadable `mock-world.txt` with `ACQ_PROVIDER=ggg` already exported lets a subsequent command run under the inherited provider. Require successful generation before evaluation and stop the command sequence on failure, as `release-smoke.sh:70` already does. An agent meets this whenever setup fails in a shell carrying old settings.
- **P2 — `tools/mock_world.py:149` — shape 1.** The shared login’s deadline does not bound the approval response because `urllib` applies its timeout to individual blocking operations. A loopback responder sending another byte before each timeout can keep `.read()` running past the deadline, leaving `acq auth` alive. Bound the complete approval exchange and guarantee child cleanup on every exit, including cancellation. A stalled or faulty local mock can expose this across all scripted-login callers.
- **P3 — `tools/arch-check.sh:1390–1392` — shape 1.** Check 19 misses a hand-kept copy that uses the tree build’s default mock provider and sets `env["ACQ_NO_KEYRING"] = ""` alongside its own store and log directories. The daemon treats any present value as disabling the keyring (`auth.rs:656`). Match assignment of the knob regardless of its value and narrow the tracer exception to the intended files. A future tool author can introduce this without a failing check.
- **P3 — `tools/arch-check.sh:1398` — shape 10.** The replacement `mock_world_test.py` first enters the gate in `d003e5f6d`, after the retirements in `d81b4f27e`, `9f144fecf` and `46b9599e5`. At those commits neither the gate nor CI runs the named replacement, contrary to C154. Introduce the gate invocation with the first retirement. This affects intermediate commits and their review evidence.
- **P3 — `.claude/skills/mock-session/SKILL.md:75` — shape 1.** The skill says the tracer refuses any leftover `ACQ_*`, but `preflight.sh:181` deliberately drops four names and `mock_world.py:38` permits three more. For example, `ACQ_MAX_SENDS=9` proceeds, as its breaker requires. Describe the actual refusal rule. Any agent reading the rehearsal instructions can meet this discrepancy.

### Cases the brief accepts

- The tracer rehearsal retains the keyring and its own driver-controlled environment.
- The two historical corpus-memory drivers retain their original isolation code.
- The Rust harness retains its scripted login and test-specific clock, waits, journal and temporary-directory settings.
- The smaller remedy omits a full launcher, world-path validation and a PowerShell form.

### What I did not check

Execution, gate statuses, test counts and breaker results — **not verified**, as required by the read-only review. No live run was made.

### Nitpicks

The check’s empty-value spelling and the tracer skill’s overstatement are nitpicks. The retirement timing is a process defect confined to intermediate commits.

### Brief and prompt

The settled scope made the distinction between mock isolation and live-driver refusal clear. The issue’s `persist-check.sh` reference is stale at the reviewed revision, so I could not inspect that caller.
