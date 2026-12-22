188b23ea8 — The brief’s done-when holds. The skill asks the requested question and leaves removal to the session’s judgment.

**Findings**

- **P3 — Commit message:15, shape 1.** The claim that no tool reads the skill is false. `tools/docs-check.sh:258` explicitly reads every `.claude/skills/*/SKILL.md`, and `tools/arch-check.sh:1404` scans the skills directory. Every ordinary gate run encounters these readers. Narrow the claim to what justifies `--docs`, namely that no test or build reads the skill.

**Cases the brief accepts**

- A scaffold may stay when the session identifies what would permit its removal. The question triggers no automatic deletion.

**Not verified** — Gate results and execution behaviour, as this was a read-only review.

**Nitpicks** — The P3 finding concerns wording alone.

**Brief, plan and prompt** — No obstacles or suggested changes.
