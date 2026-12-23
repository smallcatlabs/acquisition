**c5d42e08 — Partially meets #623.** Recorded profile names are redacted for listed and forgotten accounts, but a successful login can leave an earlier name outside that history.

### Findings

- **P2 — `crates/acquisition-store/src/lib.rs:1658`, shape 1.** The historical lookup assumes the recorded profile supplies the name the daemon logged. Upstream input can give the token exchange `Carla#9012` and the profile `{"uuid":"u1"}`. Login succeeds because it requires only the UUID (`daemon/kinds.rs:733–760`), and logs the token exchange's username (`daemon/login.rs:398`). After a rename, the query skips that profile and the old login line exposes `Carla#9012`. Recover names from login lines beside known IDs as well as from profiles, and pin the missing-name case. This requires an unusual upstream response and a rename, but affects a real account if both occur.
- **P2 — `crates/acquisition-cli/src/diagnose_cmd.rs:25`, shapes 1 and 3.** The new help warns that earlier names can survive redaction, while the report itself still tells the user to paste all of it. `README.md:279,422` and `.github/ISSUE_TEMPLATE/bug.yml:37` also retain unconditional replacement claims. A person reporting a bug after losing an older facts file can follow the printed instruction and publish an earlier name. Carry the limitation and the instruction to inspect the report through the posting surfaces. Every ordinary text diagnosis displays the instruction, though exposure requires missing history.
- **P3 — `crates/acquisition-verbs/src/diagnose.rs:748`, shape 1.** The priority rule for current spellings does not cover a retained facts stem that collides with another account's current spelling. With account 1 renamed from `Carla#9012` to `Carol#9012` and account 2 now named `Carla#9012`, account 1's retained `Carla_9012` wins deduplication before account 2's current file spelling. The full name and file spelling consequently resolve to different placeholders. Define and pin precedence for this ambiguous persisted input, or narrow the documented guarantee. This needs a rare name reuse across accounts.

### Cases the brief accepts

- The issue proposes login-line recovery as one possible implementation. Reading recorded profile history also covers a refresh-only log tail.
- A name absent from both recorded profiles and retained login lines cannot be recovered from those sources. The revised help warns about incomplete history.

### Not checked

Gate status, test execution and runtime behaviour **not verified**. The review was read-only as requested.

### Nitpicks

The retained-stem collision is the only finding I would call a nitpick.

### Brief and prompt

The issue has no explicit done-when or accepted residual privacy risk. I judged it against whether the earlier name in the described login line still reaches a report.
