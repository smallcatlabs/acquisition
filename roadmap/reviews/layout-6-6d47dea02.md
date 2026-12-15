813e13c0b^..6d47dea02 — the brief’s done-when does not hold.

Findings, most severe first:

- **P2 — [resident.py:443](/Users/tom/Development/GitHub/smallcatlabs/acquisition/audits/corpus-memory-2026-12/resident.py:443), shape 2:** `worst` does not establish that `named` answers over the old corpus while the resident performs its whole load. The foreground request waits until the example has rebuilt its own corpus; meanwhile the single background caller can finish `named` and trigger the resident’s reload itself. With the reported roughly 70–140 ms searches and two-second whole loads, this is a practical schedule for these measurement worlds. Require evidence of the specified overlap, or mark that worst case unmeasured.

- **P2 — [STEPS.md:855](/Users/tom/Development/GitHub/smallcatlabs/acquisition/audits/corpus-layout-2026-12/STEPS.md:855), shape 1:** The desktop time verdict uses client waits without establishing the search’s time for evaluated asks. The samples cover kept `line` and `named`, whose attributed search times are approximately 18 and 86 ms; they do not measure the additional search work when counted places and values are rebuilt. A reader deciding whether the desktop misses the search bar encounters this distinction immediately. Attribute the evaluated searches or explicitly say their search time was not told apart, as the brief permits.

- **P2 — [resident.py:260](/Users/tom/Development/GitHub/smallcatlabs/acquisition/audits/corpus-memory-2026-12/resident.py:260), shapes 6 and 8:** The driver requires `target/release/examples/corpus-bytes`, but the recorded `cargo build --release --workspace` does not build examples. On a clean target directory, `landing`, `alone` and `worst` fail; an existing helper instead supplies whatever executable happens to remain on disk. Every investigator reproducing the documented preparation meets one of those cases. Record the explicit release example build and bind the helper to that preparation.

- **P2 — [resident.py:235](/Users/tom/Development/GitHub/smallcatlabs/acquisition/audits/corpus-memory-2026-12/resident.py:235):** The driver cannot perform decision 7’s later platform runs: settling unconditionally requires macOS’s `sysctl vm.loadavg`, and `Program.read` passes the other platforms’ `None` reading directly into `measure.dirty`. An investigator running it on Linux or Windows fails before obtaining measurements. Deferring those measurements is accepted; the promised reusable driver still needs platform-specific counts and settling.

- **P3 — [resident.py:364](/Users/tom/Development/GitHub/smallcatlabs/acquisition/audits/corpus-memory-2026-12/resident.py:364):** Cleanup is registered only after `Program` finishes initialization. A spawned MCP child that remains alive without answering `initialize` causes `box.get(timeout=600)` to raise outside the cleanup block, leaving the child running. This requires a stalled child or a constructed test, rather than ordinary account data. Own cleanup from the moment spawning succeeds.

- **P3 — [STEPS.md:622](/Users/tom/Development/GitHub/smallcatlabs/acquisition/audits/corpus-layout-2026-12/STEPS.md:622), shape 6:** The command-string variable does not expand into executable arguments in the supplied default zsh environment. After substituting the placeholders, `$R web asks …` attempts to execute one filename containing `python3 -I …`. Any investigator copying it into that shell meets the failure. Supply a shell function, an argument array, or an explicit shell invocation.

- **P3 — [STEPS.md:838](/Users/tom/Development/GitHub/smallcatlabs/acquisition/audits/corpus-layout-2026-12/STEPS.md:838), shape 1:** The web summary calls 803 MB its maximum at `w1000000`, while the table reports 844 MB with `named` asked. Every reader of the summary receives the smaller maximum. Use 844 MB or explicitly qualify 803 MB as the maximum when run alone; the recorded pass verdict remains unchanged.

Cases the brief accepts:

- Default allocator misses may be recorded for later work; this step need not fix them.
- Desktop asks may cover one league and omit unsupported yardstick asks, with those differences disclosed.
- Actual Linux and Windows measurements are deferred.

Not checked: execution, gate exit statuses, test counts and private raw measurement files — not verified, as required for this read-only review.

Nitpicks for unlikely cases: the initialization cleanup finding. The command spelling and incorrect maximum are smaller reporting defects.

Brief/prompt: an explicit checkpoint immediately after the store mutation would make the required overlap case easier to stage and review.
