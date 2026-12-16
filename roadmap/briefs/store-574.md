# store-574 — a change records what it replaced of an item's stack size and note

Issue #574. Builder: Opus.

## Goal

From this build on, a `changed` event an ingest writes says what the
change replaced of the item's stack size and of its note. An ingest
overwrites both, and nothing kept holds an item's earlier body, so
what is not recorded now cannot be rebuilt later. No verb reads the
record yet: this step is the recording alone.

## Inputs

- C230 (a change records what it replaced), `decisions/store.md`: the
  ruling this builds. Its *Pinned:* line is this step's to fill.
- C201 (the history in an account's facts is state the tool keeps): a
  backup holds the events, so it holds these.
- C124 (a reader never migrates) and C48 (the schema is internal): the
  writing door migrates, a read-only open refuses another version, and
  no SQL is a surface.
- `crates/acquisition-store/src/lib.rs`: `ingest_item` (the one writer
  of a `changed` event, with the old row's body and the new item both
  in hand), `FACT_SCHEMA_VERSION` and its doc, `ADDED_COLUMNS`,
  `migrate`. `src/schema.sql`: `item_events`. `src/backup.rs`: a backup
  is a checked copy of the file.
- The last push's CI, at `df5522b6d`: Gate (Linux) 49694082014 and
  Gate (Windows) 49694082020, both success.

## Decisions

1. **One column on the event, `replaced`, holding a JSON object.** Not
   a table beside it: the event row is already the record of the
   change, and a second table is a join for every later reader and a
   second thing a backup must be shown to carry. Not two typed
   columns: a typed pair cannot tell "the note did not change" from
   "the note changed, and there was none before", and a price's age
   (#272) is asked of exactly that second case.
2. **The object's keys are the body's own field names, `stackSize` and
   `note`, each present only where the new body's value differs from
   the old body's, and its value is the old body's value as it stood,
   whatever its type; a field the old body lacked is `null`.** So a
   note set for the first time is `{"note":null}`, a stack that went
   from 20 to 15 is `{"stackSize":20}`, and the store interprets
   nothing: no "unread" flag is needed, since what was replaced is
   kept verbatim.
3. **A `changed` event whose change touched neither holds `{}`, and an
   event this build did not write holds SQL null.** The two differ on
   purpose: the first event that is not null is where the record
   begins, which is what a later reader must be able to say. `added`,
   `moved` and `removed` events hold null: the item's row keeps its
   last body through a removal, and its first stack size is the first
   change's `replaced`.
4. **The comparison is of the two fields alone, each old value against
   the new, by JSON equality.** It does not go through what decides
   whether an event is written at all, which is `same_item` and the
   item's container.
5. **`FACT_SCHEMA_VERSION` becomes 11, and the column is an entry of
   `ADDED_COLUMNS`,** declared last in `schema.sql`'s table as the
   const's doc says. An older file's events take the column as null.
   No event is rewritten by the migration, which is the one path
   every older file takes and settles each location's digest again.
6. **No read API.** The store's tests read the column through the
   connection, as they read the events today. The first verb that
   needs it (#28 or #272) adds the read with its consumer.

## Find first

- `git grep -n "item_events" -- crates`: every reader and writer of
  the table, for one that names its columns by position or copies
  rows (a rebuild, an export, a merge of two files).
- `git grep -n "FACT_SCHEMA_VERSION\|facts_version\|user_version" -- crates`:
  what reads the stamp.
- `git grep -n -E "facts[_ ]version|\"facts\": ?10|facts 10|version 10" -- 'crates/*/tests' crates/acquisition-store/unit CLI-REFERENCE.md MCP-REFERENCE.md README.md`:
  goldens and tests that hold the number 10 for the facts.
- `git grep -n "c124_\|c201_" -- crates`: the tests that hold the
  migration, the read-only refusal and the backup, to join rather
  than copy (C153, a finding joins the surface that holds it).

## Done when

- A test at the store ingests an item, then the same item with a
  smaller stack and a new note, then with another field changed and
  these two the same, and reads `replaced` on the three events'
  rows: the `added` one null, then `{"stackSize":…,"note":null}`
  with the first body's stack size, then `{}`.
- A test (or a case joined to the one that holds C201 at the store)
  exports the facts and restores them, and the restored file's event
  holds the same `replaced`.
- A file at the released format with a `changed` event migrates, its
  earlier event's `replaced` is null, and an ingest after the
  migration writes one that is not.
- C230's *Pinned:* names the tests, and "Unbuilt: issue #574" is gone
  from it; `python3 -I tools/bothy.py check` passes.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- Any verb, flag, MCP tool or page that reads the record: #28
  (currency over time) and #272 (a price's age), each waiting to be
  asked for.
- Backfilling earlier events from kept responses: nothing kept holds
  an item's earlier body.
- Any other field of the body. A second field is a new key when
  something asks for it.
- A change to what makes an event (`same_item`, the volatile fields).

## Rules

`TEMPLATE.md`. One heavy job at a time on this machine: check
`free -g` before the gate, and run no build while another runs. Do
not push: the launching session reviews, closes and pushes. Do not
write the close commit or touch `roadmap/README.md`.

## Report

`TEMPLATE.md`.
