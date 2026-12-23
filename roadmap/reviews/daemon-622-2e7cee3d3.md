**2e7cee3d3 — The issue’s requested failure ordering holds by inspection. One recovery instruction can recreate the original fault.**

### Findings

- **P2 · `crates/acquisition-daemon/src/daemon/kinds.rs:62` · Shape 1.** The recovery instruction recommends putting back a copy of the index without saying that it must account for the facts files still on disk. A persisted copy predating `u-old`’s first login lacks its reservation of `Alice#1234`’s file. Restore that copy after the rename, then log in as a different account named `Alice#1234`, and `Index::facts_for` selects the other account’s file again. Require a copy consistent with the retained facts files or remove the copy recommendation. Rare in practice, requiring index damage, a stale backup and a reused name.
- **P3 · `crates/acquisition-daemon/src/daemon/kinds.rs:164` · Shape 1.** The helper promises to name the file, but `bounded_message` retains only the first 512 bytes of the diagnostic. A valid deeply nested store path can lose the index filename entirely, leaving “repair that file” without an identifiable target. Preserve the filename separately from the bounded diagnostic if naming it is required. Unlikely outside unusually deep store paths.

### Cases the issue accepts

- A missing index remains an empty index, preserving first login.
- A failed profile job retains its fetched upstream body under C144, while the login publishes no session and saves no credentials.
- An index that becomes unwritable after a successful read remains a later failure, covered by the existing Unix component test.

### Not checked

Execution, gate status, test counts and the claimed regression-test failure with the fix reverted — **not verified**, as requested.

### Nitpicks

The truncated filename finding is a nitpick. The stale-copy remedy can cause cross-account writes and merits correction despite its rarity.

### Brief and prompt

The issue specifies the failure ordering clearly. I would add a requirement that recovery advice preserve ownership of existing facts files.
