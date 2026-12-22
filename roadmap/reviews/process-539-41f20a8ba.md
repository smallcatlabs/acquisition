58d2b885a^..41f20a8ba — The brief’s done-when is **partly met**. The sweep and rulings landed, but the round count and two citations need correction.

### Findings

- **P2 — `.claude/skills/cold-review/SKILL.md:15–21` (shapes 1, 3, 7).** The counting commands match prefixes rather than whole step names, and the history command includes saved prompts. For `search-484`, it returns the separate `search-484-doors` review. For `151-component-waits`, it returns six files for three answers. The sweep deleted 108 files ending in `-prompt.md`, so the new naming check cannot justify dropping that filter from historical reads. Use one rule that matches the exact step and round, excludes prompts and separates brief from build reviews. Agents encounter this with ordinary repository history and risk misapplying the review limit.
- **P2 — `roadmap/TEST-SHAPE.md:114–115` (shape 3).** Both t2 review citations point to deleted files. The commit message explicitly leaves them unchanged because the document is dated, but the issue identifies it as live input to #142 and #143, and the settled design exempts only `audits/`. Cite both full paths at `13847c8d1`. The agents building those issues encounter this directly.
- **P3 — `tools/docs-check.sh:493–497` (shape 1).** The check treats either possible interpretation of a review filename as sufficient evidence of closure. An open step named `process-537-fixes` saving `process-537-fixes-abcdef0.md` is refused because `process-537` closed. Define an unambiguous step and round naming rule shared with the skill, or explicitly reserve those suffixes. This requires an uncommon but currently permitted step name.
- **P3 — `.claude/skills/cold-review/SKILL.md:15–17,55–60` (shape 6).** Once the last retained review leaves, a fresh checkout has no `roadmap/reviews/` directory. Both `ls` commands then report an error, and saving by shell redirection fails. Treat an absent directory as zero reviews and create it before saving. Every fresh checkout reaches this state once the retained reviews leave.

### Cases the brief accepts

- The seven papers retained for open issues outlive their originating steps under C178.
- Historical citations under `audits/` remain untouched pending #553.
- The check requires full Git history and gives shallow-clone users a recovery command.
- The check sees a close only after its commit enters history. A pre-close gate cannot detect that same commit’s missing deletion.

### What I did not check

Execution, gate statuses, breaker results and test counts — **not verified**, as requested. I did not inspect external issue bodies or independently establish which issues remain open.

### Nitpicks

The ambiguous suffix case is a nitpick. The missing reviews directory will occur naturally.

### Brief, plan and prompt

The settled design should specify whether historical round counting must cover legacy filenames and saved prompts. The distinction matters because the deleted review directory contained both prompts and answers.
