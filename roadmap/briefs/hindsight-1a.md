# hindsight-1a — Facts v10: a location's digest, and the note as a column

Step 1 of `roadmap/briefs/hindsight-1.md`; read it first, and
`roadmap/briefs/hindsight.md` for who decides on this branch. This step
is the store's alone: it changes what the facts file holds and nothing
an answer says.

## Goal

The facts file says, for each tab, substash and character, a digest of
the item rows it holds now, which no write can leave stale; and it
holds an item's raw note and inventory id as columns, so the pricing
read parses no body. The search reads neither yet.

## Inputs

- Decisions 3 and 4 of `hindsight-1.md`, which this step builds.
- C108 (what the corpus read hands over), amended here: it hands each
  location's digest. C201 (the facts' history is kept state): a
  migration loses none of it. C124 (the read-only door never migrates):
  unchanged. C47 (bad input is an error, never a panic).
- `crates/acquisition-store/src/lib.rs`: `Store::init` (the one
  migration under one immediate transaction), `record` (the ingest),
  `rebuild`; `src/schema.sql`; `src/snapshot.rs` (`read_items`,
  `body_strings`); `src/corpus.rs` (`LocationRow`, the header).
- CI's last run: `gh run list --branch hindsight --limit 2`.

## Decisions

1. **Four columns on `items`**: `note`, `note_unread`, `inventory_id`,
   `inventory_id_unread`, holding exactly what `read_items` makes today
   from `json_extract(json, '$.note', '$.inventoryId')` through
   `body_strings`. One function makes them, called by ingest, by
   `rebuild` and by the migration; `read_items` then reads the columns
   and extracts nothing. Today's extraction stays reachable from a test
   as the reference: over every item body the store's tests hold and
   the deep-`inventoryId` case, the `ItemSnapshot`s are equal.
2. **A digest column** on `tabs` and on `characters`, `items_digest`:
   SHA-256 over the location's live item rows (`removed_at IS NULL`,
   selected as the live corpus read selects a location's rows) in id
   order, every column of `items` but `removed_at`, in the table's
   column order, each field as a type tag and a length before its
   bytes, a null its own tag. A location with no live row has the
   digest of none. A test holds the hashed columns to
   `PRAGMA table_info(items)`, so a new column is hashed or the test
   fails.
3. **Triggers null it.** After any insert, update or delete of an
   `items` row: the digest of every `tabs` and `characters` row whose
   id is the row's old or new `location_id`. After an update of any
   column of `tabs` or `characters` that the live read selects or joins
   a location's rows by (its realm, its league, its id, `removed_at`):
   that row's own. Nulling too much is free; the update that settles a
   digest must fire none of them.
4. **Settled in the writer's transaction.** One function recomputes
   every null digest; `record`, `rebuild` and the migration call it
   before they commit. Whatever writes items by another path leaves a
   null, which a reader takes as "derive it".
5. **The header carries it**: `LocationRow` gains the digest as the
   file holds it, null or not, read in the header's own query.
6. **One migration, v9 to v10**, in `Store::init`'s transaction: the
   columns, the extraction over every row, the triggers, the digests.
   The floor stays where it is.
7. **A backup made before the upgrade still restores.** The restore
   door checks a backup's facts file through `Store::open_read_only`,
   which refuses a file not at this build's version. Give the check a
   door that reads any version this build migrates, without writing
   the backup, and let the restored copy migrate at its first open.

## Ruled after the build's review

The note columns keep the digest's rule: a null is unmade, never
stale. No row statement sets them; a trigger nulls them where a body
changes, whoever writes it (a daemon of the build before, still
running, is the case); the writer fills the unmade before it commits;
and a reader extracts the body of a row it finds unmade. So
`read_items` names `json_extract` for such rows alone.

## Find first

Each finds candidates to inspect.

- `git grep -n 'INSERT INTO items\|UPDATE items\|DELETE FROM items\|INSERT INTO tabs\|UPDATE tabs\|INSERT INTO characters\|UPDATE characters' -- crates`:
  every writer of the rows a digest covers or is selected by.
- `git grep -n 'body_strings\|read_items\|json_extract' -- crates/acquisition-store/src`:
  the extraction and what else parses a body in SQL.
- `git grep -n 'facts_version\|FACT_SCHEMA' -- crates`: where the
  version is printed or tested, goldens among them.
- `git grep -n 'open_read_only' -- crates/acquisition-verbs/src/backup.rs`:
  the restore's checks.
- `git grep -n 'LocationRow {' -- crates`: every maker of a location
  row, tests among them.

## Done when

- A store test, over generated sequences of ingests (a fetch the same,
  changed, shorter, longer, empty, one that takes an item another tab
  held; a listing that retires or revives a tab, renames one, moves a
  character's league or realm; `rebuild`), asserts after each commit
  that no live location's digest is null and each equals one
  recomputed from its rows by the test's own reading of them.
- A test writes an item row by plain SQL, outside `record`, and finds
  its location's digest null.
- A test shows two locations whose rows differ only in which field
  holds a text, or in a null against an empty text, have different
  digests.
- `read_items` names no `json_extract`, and the reference test of
  decision 1 passes.
- A file written at v9 opens at v10 with every item, event and
  location it held, its digests settled and its four columns filled;
  and a backup made at v9 restores under this build with its history
  intact and the backup's own files unchanged.
- C108's entry is amended in `decisions/store.md`, and
  `python3 -I tools/bothy.py check` passes.
- Every golden that changed is read as a diff in the commit message:
  the facts version may move; no price, count or row may.
- `tools/gate.sh` exits 0 on the step's tree, and the message says
  what the migration took over the world
  `~/.cache/acq-investigation/worlds/w113000` copied to your scratch.

## Not in scope

The derived file, the codec, any reader of the digest, the search's
join (step 2), and any change to what `acq price` or `acq search`
answers. No index added for speed unless the migration needs it. A
fault you meet in ingest that is not this step's is an issue
(`gh issue create`, labelled `area:store`), never a fix here.

## Rules

`TEMPLATE.md`, and `hindsight.md`, "How the work runs here". The
differences:

- Commit with `git commit`; never rewrite a pushed commit; do not push:
  the lead pushes after reading your report.
- No `acq` but in a mock world (the mock-session skill), and never
  `tools/ask-times.py`: the measurement is another agent's.
- A tricky decision goes back to the lead as a question in your
  report, with the rest of the work carried on.

## Report

`TEMPLATE.md`.
