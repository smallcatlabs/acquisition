- **0307ae43c^..d76bd214d** — Issue #569’s substantive done-when is supported by the committed measurement matrix, allocator declarations, and amended checks, subject to these findings.

- **Findings, most severe first:**
  - **P3 — [resident.py:604](/Users/tom/Development/GitHub/smallcatlabs/acquisition/audits/corpus-memory-2026-12/resident.py:604), shape 1:** Idle readings are labelled as seconds after the asks, but their clock starts after `p.read("asked")` finishes. If that measurement takes five seconds, the “10 s” reading starts fifteen seconds after the last answer. Every audit agent using `--idle` meets this; measure elapsed time from the final answer and record actual sampling times, or narrow the documented timing claim.
  - **P3 — [resident.py:744](/Users/tom/Development/GitHub/smallcatlabs/acquisition/audits/corpus-memory-2026-12/resident.py:744):** The source-world refusal checks lexical paths, so an alias such as `issue-569/copy` symlinked to `steps/worlds/owner-1000000` passes and lets landing phases mutate the protected source. This meets hand-made filesystem state supplied as the driver’s path argument, rather than frontend, persisted, or upstream input; resolve paths before enforcing containment and exclusion.
  - **P3 — [STEPS.md:981](/Users/tom/Development/GitHub/smallcatlabs/acquisition/audits/corpus-layout-2026-12/STEPS.md:981), shape 7:** The desktop’s stated second-take figures conflict: the table gives after-asks/two-minute-idle pairs of **645/493 MB** and **631/471 MB**, while the idle paragraph gives **670/497 MB** and **648/472 MB** and says they then hold through two minutes. Every reader reconciling the recorded evidence meets this; identify the different takes or reconcile the figures.

- **Cases the brief accepts:**
  - The cold first load exceeds 1 GB; C229 measures residency after repeated corpus replacements.
  - Existing desktop search latency remains outside this allocator change.
  - The daemon retains its system allocator under amended C213.

- **What I did not check:** Builds, tests, breakers, measurement reproducibility, and gate status were **not verified**, as execution was prohibited; local measurement outputs were not substituted for committed evidence.

- **Nitpicks for unlikely cases:** The symlink-alias finding requires a hand-made filesystem arrangement.

- **Brief, plan, or prompt:** No change suggested.
