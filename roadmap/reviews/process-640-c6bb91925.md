**c6bb91925 — Issue #640’s done-when holds by inspection for alpha, beta, rc and plain version tags.**

### Findings

- **P3 — `.github/workflows/release.yml:229` — Shape 1.** The workflow treats every hyphen as a pre-release separator. A stable version with build metadata such as `v1.0.0+build-42` would be drafted as a pre-release. Classify the version before its `+` separator and add that case to the breaker. Only a release maintainer using such metadata would encounter this.

### Cases the brief accepts

- The workflow drafts releases and leaves publication to the owner. The breaker checks the arguments passed to `gh` without publishing anything.

### What I did not check

Gate, breaker execution and actual GitHub draft creation were **not verified**, as requested.

### Nitpicks

The P3 finding is a nitpick given the project's current tag conventions.

### Brief and review prompt

The brief could specify whether release tags may include build metadata.
