`886ab35be` — The brief’s done-when is only partly established. The store tests cover ingest, backup and restore, and migration, but their shared assertion cannot distinguish SQL `NULL` from stored JSON `null`.

**Findings**

- **P2 · Shape 1 · `crates/acquisition-store/src/lib.rs:3215`** — The claimed no-rewrite migration invalidates every tab and character digest, then reads the live items to recompute each one. An ordinary account opening a populated v10 file pays this cost once, inside the writer transaction, even though `item_events.replaced` changes no digest input. A v10 upgrade should add the nullable column and advance the stamp while preserving settled digests. Older formats still need their existing migration work.
- **P3 · Shape 2 · `crates/acquisition-store/unit/tests/lib.rs:1115`** — `replaced_of` maps both SQL `NULL` and the text `'null'` to `Value::Null`. A migration that gave historical events a text default of `'null'` would pass both new tests, yet `WHERE replaced IS NOT NULL` would identify a historical event as the start of recording. This is a test gap affecting the promised interpretation of persisted rows. Keep `Option<Value>` through the assertions so only SQL `NULL` satisfies `None`.
- **P3 · Shape 1 · `crates/acquisition-store/src/lib.rs:3343`** — The comment assigns the decision to write a `changed` event solely to `same_item`, but line 3461 also compares containers. A real character moving an otherwise identical helm to its guardian can produce a `changed` event with `{}`. Remove the sentence or name both conditions.
- **P3 · Shape 7 · `crates/acquisition-verbs/tests/daemon.rs:2043`** — The verbs and store tests each maintain the SQL that reconstructs v9, so this schema bump required the same column drop in two places. This affects maintainers on schema changes. Both fixtures should consume one definition of the v9 downgrade.

**Cases the brief accepts**

- Earlier events have no backfill. Their prior stack sizes and notes remain unknown.
- Changes confined to other fields record `{}`. Existing event-selection rules continue to apply.
- The new record has no frontend or public read API until a consumer needs it.

**Execution** — not verified. The review was read-only, so I did not run the tests, `bothy check`, or the gate.

**Nitpicks** — The `same_item` wording and duplicated downgrade fixture. The SQL `NULL` distinction is material to the history contract.

**Brief** — Decision 4 also attributes event selection solely to `same_item`. Describing the existing container comparison there would keep the brief consistent with the writer.
