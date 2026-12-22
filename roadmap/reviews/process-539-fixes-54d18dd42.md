`7e7a9f55c^..54d18dd42` — The fix round’s done-when is partly met. The citations and lifecycle wording are corrected, but exact counting and one retired case remain incompletely pinned.

### Findings

- **P3 — `.claude/skills/cold-review/SKILL.md:16–19`, `tools/docs-check.sh:500` (shapes 1, 7).** The check accepts step names that the skill interprets as regular expressions. For example, `search-4.1` also counts `search-4x1-abcdef0.md`. A step named `search-brief-parser` also makes the instruction to classify `-brief-` names ambiguous. Match the step literally and classify only the suffix following it, or restrict the permitted step alphabet and specify where the round marker occurs. Agents encounter this only with unusual but permitted names.
- **P3 — `tools/docs-check-breakers.sh:36–37,285` (shape 10).** The replacement for the two retired numbered-round cases exercises `-fixes-2` alone. Changing the production expression from `-?\d+` to `-\d+` would admit `process-537-fixes2-0000000.md` without failing the replacement case. Keep both spellings in the breaker table. This affects a hand-made filename and future regressions of the check.

### Cases the brief accepts

- Closed steps no longer need a historical round-counting command.
- Seven papers retained for open issues may outlive their originating steps.
- Saved outside reviews remain verbatim, including their historical references.
- Historical citations under `audits/` remain untouched pending #553.
- The check requires full Git history and detects a close only after its commit enters history.

### What I did not check

Execution, gate statuses, breaker results and test counts — **not verified**, as requested. External issue bodies were outside the supplied evidence.

### Nitpicks

Both findings are nitpicks. Neither affects ordinary existing step names or Acquisition’s runtime.

### Brief, plan and prompt

The naming ruling would be clearer if it specified the permitted characters in a step ID alongside the reserved suffixes.
