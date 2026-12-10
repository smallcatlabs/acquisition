`3cfb8a82c` — The brief’s done-when does not hold. First contact can start without an effective ceiling, and the watcher’s final-scan breaker depends on process scheduling.

- **P1 — `tools/preflight.sh:167` — Caller input.** `ceiling_ok` accepts `18446744073709551616`, but the daemon parses the ceiling as `u64` and treats overflow as no ceiling. Reject out-of-range values before preflight or launch. Pin the largest `u64` and the next integer, including that rejection starts no daemon.
- **P1 — `tools/first-contact.sh:98` — Persisted input.** First contact starts the live daemon without checking its offline queue. A stash job left waiting by an interrupted refresh can resume and spend the first-contact ceiling before the requested endpoint is reached. Apply tracer’s offline queue check before starting the first daemon and refuse if pending work exists or the queue cannot be read.
- **P1 — `tools/preflight.sh:301` — Upstream answer during cancellation.** If the owner presses Ctrl-C while a send is in flight, the daemon begins draining on SIGINT. If that send then journals a 429, the watcher sends SIGTERM because it tracks only its own signals. The daemon treats this as a second signal and can exit before another in-flight answer is recorded. Give terminal interruption and journal stops one shutdown path. Pin a 429 written during a Ctrl-C drain.
- **P2 — `tools/preflight-breakers.sh:283` — Shape 2.** The breaker waits for the daemon to disappear but does not hold the watcher before its final scan. If the watcher writes `stop.txt` first, both launch attempts correctly report “this run stopped,” yet the test fails because it also requires “has not ended.” Hold the watcher at a barrier, attempt the first relaunch, then release it and check the refusal after the join.
- **P2 — `tools/preflight.sh:397` — Shapes 1 and 2, client input.** First contact accepts `web`, whose documented lifetime ends on Ctrl-C. If a refresh from that page gets a 429, the watcher stops the daemon but the driver stays blocked on the web server. The breaker’s client exits voluntarily when `stop.txt` appears. Either restrict first contact to commands that end when the daemon goes away or make a stop terminate and join the client. Bound the breaker’s wait so a regression produces a failure.
- **P3 — `.claude/skills/live-run/SKILL.md:249` — Shapes 1 and 3.** The bucket probe now directs the owner here, but it creates no `stop.txt`. The same section says an unreadable journal line “made no closure,” although a damaged record cannot establish what the daemon did with the upstream answer. Name each driver’s actual evidence and describe the closure as unknown when the record cannot be judged.

**Execution — not verified.** The gate, breakers and mock rehearsals require execution, which this read-only review excluded.

**Nitpicks.** Only the recovery wording is a prose nitpick. The overflow input is unlikely, but its consequence is an uncapped live daemon.

**Brief.** Specify the daemon’s numeric ceiling range and give the final-scan breaker a synchronization point.  
**Plan.** Give first contact the same offline queue precondition as tracer.  
**Prompt.** No change needed.
