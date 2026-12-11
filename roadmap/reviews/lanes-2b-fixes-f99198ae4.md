`f99198ae4` — The fix-round done-when does not hold. The 401 wording and the 400/401 ms overlap fixture address their findings. The HEAD deferral understates its cost, and the replacement replay can both reject legal starts and accept early ones.

**Findings**

- **P1 · `crates/acquisition-daemon/src/ratelimit/choke.rs:820` · Shape 1.** A failed HEAD drain can discard a usable upstream report altogether. Suppose route A’s HEAD returns `200` and reports policy P at 2/2, then its body read fails. `observe_probe` receives an error and degrades A. Route B, already known to use P, keeps its older count and can send even **after** A finishes. The commit’s stated cost ends at the drain and assumes the next GET receives a 429. Neither bound follows from this path. Publish the usable report when the headers arrive and retain it through a body failure, or record the full cost of deferral. A real account needs a rare HEAD transfer failure. A scripted transport can pin it.
- **P2 · `crates/acquisition-daemon/src/daemon/tests/harness.rs:979` · Shapes 1, 2.** The replay treats every upstream report stamped in a start’s millisecond as already applied. Let A be out on a different lane, let B start legally on P at 400 ms, then let A report P later in that same millisecond while its body remains out. The replay moves A onto P first and rejects B as busy. This is precisely the discovery overlap the brief accepts. Preserve the limiter’s event order or accept a journal consistent with a legal ordering, and pin the start-before-report case. Concurrent harness clients can produce it even on a manual clock.
- **P2 · `crates/acquisition-daemon/src/daemon/tests/harness.rs:1044` · Shape 1.** The real-clock spacing assertion compares separately sampled wall timestamps. The first monotonic handoff can occur at 0 ms and its wall sample at 2 ms after preemption. A second legal handoff at 200 ms, sampled immediately, then appears only 198 ms later. Both samples being taken after handoff gives no lower bound on their difference. Check spacing from the handoff instants while retaining the independent busy-lane check. This can fail a real-clock harness on a loaded runner with ordinary responses.
- **P2 · `crates/acquisition-daemon/src/tests/testing.rs:130` · Shape 10.** Removing the lid-close record lets a wall-clock jump satisfy a monotonic safety wait in the replay. A send starts at 0 ms, the lid closes at 100 ms for an hour, and a faulty second send starts immediately on resume. Only 100 ms of spacing elapsed, but the replay admits it. Retain enough clock evidence to measure spacing and count windows in monotonic time while evaluating closures on wall time. This affects test evidence for laptop resume and requires no unusual GGG response.
- **P2 · `crates/acquisition-daemon/src/daemon/tests/harness.rs:946` · Shapes 1, 10.** The cited replacements do not hold every retired late-start case. For example, the removed row rejected a start 1 ms late after a 60 s policy shrank to 1 s and the next response had unreadable headers. The surviving row accepts the boundary and rejects an *early* start. `pacing_table` reads `Limiter::wait_for`, so it cannot detect an extra delay introduced by the sender after admission, and the cited door tables do not stage that sequence. Pin the elapsed wait in a scenario with known readiness, or identify the coverage being retired. The exact upstream sequence is uncommon. The gap affects regression testing.

**Cases the brief accepts**

- Discovery may join two already-out sends, including an uncounted HEAD.
- An upstream policy change may likewise join two occupied lanes.
- A send that read its bearer before rejection was published may receive another 401.
- Independent lanes have no promised relative order.
- The 200 ms spacing starts afresh with each daemon lifetime.

**Not verified** — Gate status, breaker results, test count, and runtime behavior. This was a read-only review.

**Nitpicks** — None. The rare HEAD failure changes what the daemon knows about a full window, and the timing findings change which regressions pass or fail.

**Brief change** — Decision 9 assigns late-start checks to individual scenarios, while `roadmap/briefs/lanes-2b.md:129` still calls for a replay fixture for a wait past its bound. Name the scenario that owns that check.
