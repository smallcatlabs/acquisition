`13f92e68` — The fix-round done-when is unmet. Removing the printer resolves the truncated-list and missing-`gh` failures, but its replacement can still return the wrong issue.

- **P1 · `roadmap/README.md:8` · shape 8.** With `GH_REPO` set to a fork that also has issue 410, an agent following the road runs `gh issue view 410` and reads the fork’s instructions for Acquisition’s first item. The input is a number persisted in the roadmap, and its repository is part of its identity. Use `gh issue view 410 --repo smallcatlabs/acquisition` as the example wherever this lookup is taught, including `AGENTS.md:179` and `tools/road.py:38`.
- **P3 · `tools/road.py:86` · shape 1.** The commit message reports 85 lines, but the committed script has 86. The 125-line baseline and 824-byte roadmap match their Git objects. Measure the final blob or omit the line count.

**Not verified** — Gate and breaker results, runtime output, and live GitHub state. The review was read-only.

**Nitpicks** — Only the one-line measurement discrepancy.

**Brief, plan, and prompt** — No changes suggested.
