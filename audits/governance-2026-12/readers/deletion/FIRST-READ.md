# First read: deletion, before any earlier look was opened

Written 2026-12-22 from the raw record only: `AGENTS.md`,
`decisions/process.md`, the gate, the checks' headers, the hooks, the
skills I had read so far, `git log`, the saved reviews, `gh run list`.

1. The project already states the case for much of what I will argue.
   `.github/workflows/breakers.yml` says of the breakers that what has
   turned them red "is their own rot ... never a check that had stopped
   refusing".
2. In CI, no failed run of the last 1,000 Linux gate runs (from
   2026-11-08) failed at a docs, arch, trade or bothy step. The
   failures are tests, the dependency check, the build, clippy, the
   doc stage, the feature graphs and the breakers themselves
   (`ci_failures.py`). A local gate runs those stages first, so this
   shows what reached CI, not what was caught at the desk.
3. The outside review is the layer with the most visible product. Of
   the P-marked findings in saved build and fix-round reviews, most
   name product code, and most P1 findings do (`review_targets.py`).
   Its weight does not depend on the count rule, the brief's own
   review, the checklist or the trailer hook.
4. Over half the commits since the root swap touch governance files
   alone (`layer_commits.py`). Saved reviews, briefs and the road
   are the bulk; the rulings are not.
5. Seventeen of the twenty live process rulings name nothing that holds
   them (`rulings.py`). They act only if a session reads and follows.
6. The chain I expect to matter: a rule text, a lint of the text
   (`bothy.py`, `docs-check.sh`), a breaker of the lint, a workflow for
   the breaker, a review of the breaker. The top falls when the
   text shrinks.

Where I expect the argument to fail: the invariants, the hard rule on
the mock world, the architecture check's dependency edges, the outside
review, the live-run procedure, the weekly mutation run.
