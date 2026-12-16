`7ce0cf2bf` addresses both in-scope findings from the second review. The driver rejects a journaled send added after the rails check, including a lone stash HEAD, and the status comment now describes the snapshot correctly. The unjournaled-send finding is explicitly deferred to #590.

**Findings**

- **P1, shape 1 — [tools/tracer-rung.sh:429](/home/tom/src/github.com/smallcatlabs/acquisition/tools/tracer-rung.sh:429).** The commit overstates when the driver will detect another client’s daemon between lifetimes. After the queue reads empty, the driver can sleep until token expiry. During that sleep another frontend can start a daemon, submit a job, and stop its daemon with the job still waiting. The driver’s replacement daemon can then acquire the world and resume that job under the cycle’s ceiling. Neither the offline queue read nor the launch detects the intervening lifetime. This takes rare concurrent **client input** on a real account and leaves genuine **persisted input**. The queue check establishes what the departing daemon left at the instant of the read. Correct the claim that the next check or launch always detects another daemon, and include inherited work in the deferred world-ownership problem. A guarantee across the gap requires ownership through launch.
- **P3 — [tools/tracer-rung-breakers.sh:247](/home/tom/src/github.com/smallcatlabs/acquisition/tools/tracer-rung-breakers.sh:247).** The HEAD-only breaker can fail on correct code if the shell is descheduled after the HEAD and the daemon starts the GET before `kill -TERM`. The 200 ms minimum separates request *starts*, and part of that interval has already elapsed when the HEAD response reaches the journal. The assertions correctly reject that staging, but a loaded machine can produce a false red. Make the GET wait on a condition the breaker controls. This affects only the hand-run mock breaker.
- **P3, shapes 1 and 7 — [tools/tracer-rung.sh:237](/home/tom/src/github.com/smallcatlabs/acquisition/tools/tracer-rung.sh:237).** The new helper copies `refuse_queue`’s offline count and describes every counted row as a job that “would resume.” `persisted.total` includes recorded-running rows. For example, restore fails an interrupted running send without replaying it. Stopping conservatively is sound. Report the number of **open rows** and say they *may* contain work for the successor. Keep one reader for that count when the preflight helper is next open for changes. The inaccurate wording affects a real account only in unusual recovery states.

**Cases the brief accepts**

- A skipped fetch reserves its full ceiling against the run bound.
- A stash HEAD can legitimately precede a planned fetch becoming moot.
- A missing planned token POST or an unnamed skipped fetch stops the run for the owner.
- The mock logout has no successor in the run, so final bundle verification can judge its sends.
- A send missing from the journal remains #590. This round checks journaled additions.

**Not verified** — Gate, breakers, and verifier self-test. The review was read-only, and the brief excludes a live run.

**Nitpicks** — The recovery wording and duplicated reader are minor. The breaker race can produce a false failure, and the inter-lifetime race can admit unplanned live work.

**Brief change** — State separately what the departing daemon left on disk and what the successor can inherit from a shared world.
