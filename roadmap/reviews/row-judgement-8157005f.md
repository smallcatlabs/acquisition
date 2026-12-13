8157005f0 — the brief’s done-when is not fully met: restore and lookup can still disagree on a stored parent loop.

Findings, most severe first:

- **P3 — [queue.rs:547](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-daemon/src/daemon/queue.rs:547), shape 1:** Restore treats an unloaded parent as a root, while lookup follows that parent from disk. Concrete persisted input: `1 waiting → 2 done → 3 done → 1`, with recent timestamps and readable outcomes. `load_open` loads 1 and 3; restore misses the loop and admits them, but `stored_result(3)` follows all three rows and refuses it. The shared judgement needs the same parent closure at both callers, with this case pinned. Only a hand-made or corrupted table meets this case.

- **P3 — [queue.rs:659](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-daemon/src/daemon/queue.rs:659), shape 3:** The new loop refusal correctly avoids promising a build that can read the loop, but its descendant’s failure still promises exactly that. The committed fixture already demonstrates the reading: job 93 fails because of the 91↔92 loop, then says “the build that wrote it can read it.” Carry the unreadable class into the tree’s remedy, or remove that assurance. Only users inspecting a hand-made or corrupted loop’s descendants meet it.

- **P3 — [tests/queue.rs:3556](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-daemon/src/daemon/tests/queue.rs:3556), shape 10:** The new whole-sentence assertion for job 22 duplicates the outcome-refusal wording already pinned for job 100 at line 3863, contradicting the commit’s “words pinned once” claim. Retain both behavioral scenarios, but keep one literal wording assertion and compare the other with its expected class. This affects maintainers whenever that sentence changes.

Cases the brief accepts:

- Unreadable rows remain on disk; repair and pruning are outside scope.
- Finished rows of unknown kinds remain readable records when their outcomes read.
- Status and cancel retain their existing behavior for an unreadable finished outcome; result refuses it.

What I did not check and why:

- Execution, including the gate and claimed failures against the parent commit: **not verified**, as requested.
- Issue #545 could not be retrieved: GitHub access failed, and the escalation request was rejected. The committed brief was available.

Nitpicks: the second and third findings; the first is a functional disagreement confined to corrupted persisted input.

Brief/prompt changes: Decision 3 should specify how restore obtains parents outside `load_open`; its partial parent map conflicts with decision 1’s caller-independent readability requirement.
