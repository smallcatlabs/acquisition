**f53c6e775 — Partially meets the fix round’s done-when.** The report now warns about earlier names, but two findings remain incompletely addressed.

### Findings

- **P2 — `README.md:279,422`, `.github/ISSUE_TEMPLATE/bug.yml:37`, shapes 1 and 3.** All three posting instructions still claim account names are replaced without qualifying that claim. A renamed account whose persisted facts history is missing can expose its earlier name in the log. Carry the report’s explicit warning through all three surfaces and tell readers to remove surviving names before posting. Every bug reporter meets these instructions, though exposure requires incomplete history.
- **P3 — `crates/acquisition-verbs/src/diagnose.rs:712–713`, shape 1.** The revised comment still promises that an earlier spelling takes its current owner’s placeholder. With account 1 formerly `Carla#9012`, retaining `Carla_9012` as its facts stem, and account 2 now `Carla#9012`, the stem still takes account 1’s placeholder. State that historical spellings yield to all previously registered needles, including retained stems. This requires rare name reuse across persisted accounts and affects attribution alone.

### Cases the brief accepts

- The commit explicitly declines recovery from a login line when an upstream profile omits `name`, citing observed GGG responses and the maintenance cost of parsing log wording. The residual disclosure remains possible.
- A historical name absent from readable facts history can survive redaction. The report now acknowledges this limitation.

### What I did not check

Gate status, test execution and runtime behaviour **not verified**, as requested.

### Nitpicks

The retained-stem precedence comment is the only nitpick.

### Brief and prompt

The supplied issue has no explicit acceptance criteria. The commit’s reference to the preceding review made the fix round’s obligations identifiable.
