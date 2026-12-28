0459c5917 — The three stated faults are addressed by inspection; execution-dependent done-when, including the green gate, is not verified.

- **P3 — `.claude/skills/seat/doors_test.py:183`:** The new case leaves its temporary world behind: every invocation creates another `acq-doors-*` directory through `world()` without cleanup. Test-owned scratch should be removed on success and failure through a managed temporary directory. This affects only test runs, every invocation; the helper’s existing callers share the cause.

- **Cases accepted:** No automatic window-bar self-check was added; `decisions/frontends.md` explicitly defers one until the judge accepts a wrong measurement.

- **What I did not check:** Builds, tests, gate execution, native Windows behavior, or browser measurements, as instructed. No files were changed.

- **Nitpicks:** The temporary-directory finding is a small, test-only cleanup issue. No substantive behavioral defect was found.

- **Prompt improvement:** Include the issues’ text and explicit acceptance criteria; only their fault descriptions in the commit message were available.
