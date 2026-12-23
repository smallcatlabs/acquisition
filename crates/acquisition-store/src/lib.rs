//! The shared store: one SQLite file per account (under one directory per
//! provider), written by the daemon as API responses land and read directly
//! by every frontend (CLI, GUI, MCP) — a library and a file, never a
//! process (C28).
//!
//! Rulings: `decisions/store.md`, `decisions/daemon.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! The daemon's part in the facts is [`FactsWriter::record`] (endpoint, params,
//! status, body) and one read, the stored listing a stash job is judged
//! against at submit (C164). It never looks inside a body. Inside this
//! crate, a body is kept
//! verbatim except at the item seams — every array of items (a tab's
//! `items`, a character's `inventory`/`equipment`/`jewels`/`rucksack`/
//! `guardian`/`wickerman`/`skills`, and each item's `socketedItems`) is
//! lifted out into
//! the `items` table, one row per GGG item id. `responses` + `items` is the
//! response, exactly, split at those seams; `items` is the only place to
//! look for an item (the one thing left in place is a PoE2 item-granted
//! skill's subtree, which has no id and is not an item).
//!
//! An item's columns (`name`, `type_line`, …) come from its row's own
//! `json`, so a wrong extraction is repaired by re-extracting them
//! ([`FactsWriter::rebuild`]), never by refetching. A tab's or a character's
//! columns are not re-extracted (issue #393).
//!
//! Facts are one of four layers (C34); intent, irreplaceable local state
//! (C35), is another, in [`mod@annotations`]. What
//! an account holds now is fetched again by a refresh; the history the
//! facts hold (when each item was first seen, its events, the items since
//! removed) is not, so it is kept state too (C201), and a backup holds it
//! with the intent.
//!
//! # Modules
//!
//! Each module's doc is the one place its text is kept:
//!
//! - [`mod@index`]: the account index, `accounts.json`, and the facts file
//!   each account has (C201).
//! - [`mod@annotations`]: intent, one file per account (C35, C66).
//! - [`mod@user`]: user-scoped intent, `user.db` (C167).
//! - [`mod@snapshot`]: the planner's and the listing state's reads, and
//!   the note columns' one maker (`BodyFields`), their fill and their
//!   rule.
//! - [`mod@corpus`]: the search read and the revision it is labelled with
//!   (C108).
//! - `digest`: each location's digest of the item rows it holds, the
//!   triggers that null it and the one function that settles it (C108).
//! - [`mod@derived`]: what a reader keeps of what it derived, opaque
//!   bytes in a file beside the facts, under the reader's own key (C212).
//! - [`mod@coverage`]: coverage and age over a set of places (C162).
//! - [`mod@jobs`]: the daemon's persisted job queue, `daemon.db`.
//! - [`mod@world`] (and `world_windows`, its Windows arm): the world's
//!   paths and locks (C83).
//! - [`mod@backup`]: the checked copy under every backup and restore.
//! - [`mod@age`] and [`mod@bound`]: the vocabulary of ages and the read
//!   economy's bound (C53).
//!
//! # Ingest
//!
//! What [`FactsWriter::record`] does with a response (the boundary properties
//! are the registry's decisions; the tests are the spec):
//!
//! Item membership is per
//! response, like listing membership: a fetch retires what it did not
//! carry at its location whatever the clock says, a character or tab a
//! listing no longer names takes its items with it (retired, with
//! `removed` events), a parent tab's fetch is its substashes' listing,
//! and a fetch never revives a location a listing retired — the whole
//! body stays verbatim on its response row (`withheld`: the count of item
//! facts it carried, NULL for an ordinary response; in the daemon log
//! and `store status`) and nothing else lands, until a listing names the
//! location again, which also clears its `fetched_at` — and its retained
//! substashes' — so the next plan fetches them. A withheld body is
//! validated like any other: an id-less item is still refused whole. A
//! **refused body is kept verbatim** in `refused` (N44's
//! id-less bodies, refused whole, would otherwise leave nothing to read):
//! the ingest transaction rolls back whole, no basis
//! query reads that table, the failure names the row and the item's
//! position (`skills[1]`), and `acq store refused [id]` shows the list or
//! one body in full. A location is its full coordinate (realm, league for
//! a stash, kind, id), and events carry it whole.
//! Facts carry **realm** beside league (PoE2 shares league names with
//! PoE1): `tabs` is keyed `(realm, league, id)`, characters and items
//! carry the *request's* realm (never a body's field), and a listing
//! retires only its own realm's rows. **Characters are keyed by the GGG
//! character `id`**: the name is the address the
//! fetch takes and can move, a rename keeps the row and its items, a
//! deleted-and-recreated name is a new row, `league` is what the basis
//! listing said (a fetch never overwrites it), and membership is stamped
//! per listing response and retired per realm exactly as tabs are. Every
//! item row records the **array it came from**
//! (`container`: `items` for a stash; a character's `inventory`,
//! `equipment`, `jewels`, `rucksack`, `guardian`, `wickerman`, or
//! `skills`) — an
//! ingest fact, not in the json, so a helm moving from the character to
//! its animate guardian is a `changed` event even with identical json.
//! An item-shaped array a character body carries under any other name
//! is the **drift tripwire**: counted into the envelope (`_unlifted`) and
//! `acq store status`, never lifted, never a failure. A PoE2 **item-granted
//! skill** (N44) — the id-less gem a weapon or shield carries
//! in its own `socketedItems`, repeated verbatim as `skills[0]`, with any
//! support socketed into it id-less too — is a property of its host, not an
//! item: the subtree stays in the host's json and in the envelope under
//! `skills`, counted (`_granted`, `store status`), never a row and never
//! a refusal; every other id-less item is still refused.
//! A 2xx body missing its array/object or carrying an identity-less
//! entry (a tab or item without `id` — a PoE2 item-granted skill
//! excepted, above — a listed character without `id` or `name`, a
//! fetched character without `id`) is a typed `MalformedBody` refusal
//! that writes no fact (the body is kept verbatim in `refused`, and the
//! error names the position) — and it fails the
//! job: the daemon's `record` classifies the store's verdict, so a
//! malformed response is `Outcome::Failure`, and so is genuine
//! persistence trouble, keeping the fetched body as the failure's payload
//! (C144, the daemon reports no success it did not earn). The facts file
//! carries a schema version: a newer file is refused, a file older than
//! the released format is refused with its remedy (C124), and creation
//! and the one migration, from the released format, run serialized so
//! two openers cannot interleave them.
//! Each ingest compares with what was known and writes
//! `item_events` (added/moved/changed/removed; `veiledMods` ignored, N36).
//!
//! # Rulings held here
//!
//! C29, C54, C56, C57, C60 and C145 are retired: each one's rule and
//! reason is the comment under its id at the test in `unit/tests/lib.rs`
//! that holds it, and its bullet here, where it has one, the mechanism.
//!
//! - **C29** (bodies as received, items lifted): the lifted arrays are tab
//!   `items`, character `inventory`/`equipment`/`jewels`/`rucksack`/
//!   `guardian`/`wickerman`/`skills`, and each `socketedItems`; events
//!   carry the whole
//!   address. The envelope keeps the counts under `_split`, so envelope +
//!   item rows is the response exactly, but for a tab's `children`, which
//!   become tab rows. A withheld fetch's whole body stays
//!   verbatim on the response row (`responses.withheld`, the daemon log,
//!   `store status`) and nothing else lands; a listing that revives the
//!   location clears the row's `fetched_at`, so the next plan fetches
//!   again. An item's columns come from its row's own JSON (`rebuild`
//!   re-extracts them and advances no revision; never a refetch). Ingest compares with the previous
//!   state and records `item_events`.
//! - **C30** (a refused body is evidence): the rollback leaves no row, no
//!   retirement, no response row a snapshot could cite; the body is kept
//!   in `refused`, and the failure names the row and the item's
//!   position (`array[index]`, socketed gem included).
//! - **C55** (the character id is identity): `id` is a unique 64-hex
//!   string (documented; observed equal between list entry and fetched
//!   body). Same shape as a substash fetched by `(parent, id)` from a
//!   cited basis: the store records what the server said, keyed by the
//!   **body's** id, and the intended character stays stale (C44, fact
//!   drift does not refuse). No expected-id check on
//!   the fetch: a 200 under a stale name is a true fact, and refusing it
//!   discards facts and wastes a paid send.
//!   - `characters.league` is **listing-owned**: the coverage coordinate
//!     is what the basis listing said, so a fetch never overwrites it (the
//!     same rule as `listed_json` on tabs); a fetched body's league lives
//!     in its json and is the disagreement arm's other side. A character
//!     fetched directly, never listed, takes the body's league on insert
//!     only.
//!   - **Container is compared explicitly at ingest**: a helm moving from
//!     the character's own `equipment` to its `guardian` has
//!     byte-identical json (`inventoryId` `Helm`, x/y 0), so "moving
//!     between arrays is a `changed` event" needs the column in the
//!     comparison, not only the json. A character item may have no
//!     container on record (NULL, a released file's row from before the
//!     column, whose value is not in the json); the next fetch sets it
//!     without an event.
//!   - **Listing entries need `id` and `name`** (both documented
//!     required): `id` is the identity that makes retirement safe, `name`
//!     the address a plan renders; a fetched body without `id` is
//!     malformed too. Membership is stamped per listing response id and
//!     retired per realm, exactly as tabs are.
//! - **C60** (the store's realm is the request's): stamped from the params
//!   (the listing's or the fetch's). The docs give the entry's `realm`
//!   field as `pc|xbox|sony` while the endpoint accepts `poe2` (a
//!   contradiction the wire settled: PoE2 entries report `poe2`, N42; the
//!   field stays verbatim in the json). The address a plan renders is
//!   (request realm, listed name) — the one combination guaranteed to
//!   fetch. Whether a list spans realms is undocumented; a realm-R listing
//!   retires only realm-R characters it did not stamp.
//! - **C56** (every item row records its array): `guardian` is the
//!   inventory of an animate guardian (untradeable, still worth knowing);
//!   `wickerman` the Viscera attached to the Wickerman of 3.30 (Covens),
//!   lifted from the day it was first seen. An array the tripwire counted
//!   stays verbatim in the character's envelope, and only the character's
//!   next fetch lifts it: `rebuild` re-extracts the columns of item rows
//!   and makes none.
//!   `container` is an ingest fact beside `location_kind`/`location_id`,
//!   not a derived column: it is not in the item's json, so `rebuild`
//!   cannot recompute it, exactly like location. Location stays the
//!   character id (one removal pass per character); moving between arrays
//!   stays a `changed` event. The drift tripwire counts what is left after
//!   the declared arrays are lifted.
//! - **C54** (authority is the coarser observation's): a location is
//!   `Location` (realm, league for a stash, kind, id). Planner-side, a
//!   revived tab is planned as never fetched, and a revived parent replans
//!   its substashes. A substash's liveness includes its parent's;
//!   membership is per response (`items.seen_response`); a character's
//!   `name`/`class`/`level` and `league` are listing-owned once a listing
//!   has named the row.
//! - **C57** (a granted skill belongs to its host): a weapon or shield
//!   that grants a skill (Rattling Sceptre → Skeletal Warrior, a wand →
//!   Mana Drain or Chaos Bolt, a tower shield → Raise Shield) carries it as
//!   an id-less gem-shaped entry in its `socketedItems` (the host's
//!   `sockets` is `[]`), the identical object is repeated as `skills[0]`,
//!   and a real support gem the player socketed into the granted skill is
//!   id-less as well — the whole subtree under a granted skill. A support
//!   swapped inside it is a `changed` event on the host, the only row that
//!   records it; the count is `_granted` per array, `Ingest::granted`, and
//!   `store status`; the id-less rule stays strict for every other shape
//!   (an id-less gem at the top of `equipment`, an id-less rune). The
//!   discriminator is `is_granted_skill`: no `id` and gem-framed
//!   (`frameTypeId` `Gem` or `frameType` 4), at a socketed position or at
//!   the top of `skills`.

// The lint ratchet (C47, "Panics are for broken internal invariants
// only"): the store crate's production code panics on nothing external — a
// malformed body, row, or file is a structured error. Tests may unwrap.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const SCHEMA: &str = include_str!("schema.sql");

/// The fact-file schema this build reads and writes; a file stamped newer
/// is refused, never guessed at (C48, the schema is internal). Version 9
/// carries `items_live` and `items_live_at`, partial indexes on where the
/// live items sit, so a store's removed rows cost its live reads nothing.
/// Version 10 carries an item's `note` and `inventoryId` as columns
/// (`snapshot::BodyFields`) and each location's digest of its live item
/// rows, with the triggers that null it (`digest.rs`). Version 11
/// carries each item event's `replaced` (C230, a change records what it
/// replaced; [`replaced`]).
///
/// The migration in `FactsWriter::init` reruns the schema's `CREATE ... IF NOT
/// EXISTS`, which adds no column to a table that exists: a new column is
/// an entry of [`ADDED_COLUMNS`] and a bump of this version, and one that
/// changes what a basis read returns keeps the revision's rules
/// (`corpus.rs`, C108).
const FACT_SCHEMA_VERSION: i64 = 11;

/// The columns a file from the released format may lack, each added by
/// the migration where its table has none (`schema.sql` declares them for
/// a new file, last, in this order, so every file's tables end alike).
const ADDED_COLUMNS: &[(&str, &str, &str)] = &[
    ("items", "note", "TEXT"),
    ("items", "note_unread", "INTEGER"),
    ("items", "inventory_id", "TEXT"),
    ("items", "inventory_id_unread", "INTEGER"),
    ("tabs", "items_digest", "TEXT"),
    ("characters", "items_digest", "TEXT"),
    ("item_events", "replaced", "TEXT"),
];

/// The oldest fact file this build opens: the released format,
/// v1.0.0-alpha.1's. An older file was written by a development build and
/// is refused, never migrated (C124); what the account holds now is
/// fetched again, and the history the file held is not, so the file moved
/// aside is kept as its only copy (C201).
const FACT_SCHEMA_FLOOR: i64 = 8;

/// The remedy for a fact file below `FACT_SCHEMA_FLOOR`, one for both
/// doors, so the read-only door and the writing door say the same.
pub const FACTS_BELOW_FLOOR_REMEDY: &str = "a development build wrote it: with no Acquisition \
     process running, move it and its -wal and -shm files aside, and keep them: the next refresh \
     fetches what the account holds now, but not the history the file held (when each item was \
     first seen, its events and the items since removed), and the moved file is its only copy";

/// The live items by where they sit (facts v9): every read of the live
/// names `removed_at IS NULL`, and a store's removed items grow with its
/// age, so both indexes hold the live alone. `items_live` is a league's
/// (the pricing snapshot's read); `items_live_at` is the search read's
/// order, so it walks the live in order and never a removed row
/// (on 90,890 removed: that read 124 ms over `items_location`, 40
/// with it; without `items_live` an empty league's read 2 ms became 9).
const LIVE_INDEX: &str = "CREATE INDEX IF NOT EXISTS items_live
    ON items (realm, league, location_kind, location_id) WHERE removed_at IS NULL;
CREATE INDEX IF NOT EXISTS items_live_at
    ON items (location_kind, location_id, realm, id) WHERE removed_at IS NULL;";

/// A facts file written by a newer build than this one. Guessing at an
/// unknown schema is how a file gets silently misread — refuse instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SchemaTooNew {
    pub found: i64,
    pub supported: i64,
}

impl std::fmt::Display for SchemaTooNew {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "facts file uses schema v{}, newer than this build's v{}",
            self.found, self.supported
        )
    }
}

impl std::error::Error for SchemaTooNew {}

/// A facts file older than the released format (below
/// `FACT_SCHEMA_FLOOR`), or one stamped 0 that holds tables: refused
/// as found, never migrated. It names the file, since its remedy is to
/// move it aside, by either door.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaTooOld {
    pub found: i64,
    pub path: PathBuf,
}

impl std::fmt::Display for SchemaTooOld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let path = self.path.display();
        match self.found {
            0 => write!(
                f,
                "the facts file {path} has content but no schema version: \
                 {FACTS_BELOW_FLOOR_REMEDY}"
            ),
            found => write!(
                f,
                "the facts file {path} uses schema v{found}, older than the released format \
                 v{FACT_SCHEMA_FLOOR}: {FACTS_BELOW_FLOOR_REMEDY}"
            ),
        }
    }
}

impl std::error::Error for SchemaTooOld {}

/// C124 (a read never migrates): a read-only open met a file stamped at
/// another schema version than this build's — older, newer, or none.
/// Nothing was written to it. `file` names which file as a user knows it,
/// whole ("the facts file"; the annotation file by what it keeps); the
/// facts store and the annotations file refuse alike.
/// `remedy` is the next step for an older file, chosen by the door that
/// opened it, since only that door knows which of its older versions its
/// writing open migrates and which it refuses; the facts door passes
/// [`MIGRATE_REMEDY`] from its floor and [`FACTS_BELOW_FLOOR_REMEDY`]
/// below it. A newer or unstamped file has one remedy whichever door met
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SchemaNotCurrent {
    pub file: &'static str,
    pub found: i64,
    pub supported: i64,
    pub remedy: &'static str,
}

/// The remedy for an older file the writing open migrates.
pub const MIGRATE_REMEDY: &str = "a read-only open never migrates it; open it with `acq` once \
     to migrate, or use the build that wrote it";

impl std::fmt::Display for SchemaNotCurrent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let SchemaNotCurrent {
            file,
            found,
            supported,
            remedy,
        } = *self;
        if found == 0 {
            write!(
                f,
                "{file} carries no schema version: it is empty or was not \
                 written by Acquisition, and a read-only open reads nothing from it; \
                 check that the store's directory and its `account` name an existing \
                 Acquisition store"
            )
        } else if found < supported {
            write!(
                f,
                "{file} is at schema version {found}, older than this build's \
                 version {supported}: {remedy}"
            )
        } else {
            write!(
                f,
                "{file} is at schema version {found}, newer than this build's \
                 version {supported}: use the build that wrote it"
            )
        }
    }
}

impl std::error::Error for SchemaNotCurrent {}

/// C193 (a frontend reads the facts through a type that cannot write
/// them), what a facts file is to this build: the store's one reading of
/// a file by its stamp, whether it holds a table, and the floor. Both
/// openers are written over it ([`FactsWriter::open`] and
/// [`Store::open_read_only`]), and the verbs' writing door asks it
/// ([`FactsFile::at`]) and judges no file itself, so no two of them read
/// one file two ways.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactsFile {
    /// Stamped at this build's version: either opener reads it as it
    /// stands.
    Current,
    /// One the writer makes current as it opens it, and a read-only open
    /// refuses.
    Behind(Behind),
    /// One the writer refuses, as found, and a read-only open with it.
    Refused(Unwritable),
}

/// Why a facts file the writer would open is not current
/// ([`FactsFile::Behind`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Behind {
    /// No file stands at the path: the writer makes one.
    Absent,
    /// A file with no stamp and no table: the writer builds its schema in
    /// it.
    Empty,
    /// Stamped from the released format up and below this build's
    /// version: the writer migrates it.
    Older { found: i64 },
}

/// Why the writer refuses a facts file ([`FactsFile::Refused`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unwritable {
    /// No stamp beside a table: a file from before versioning, or a
    /// foreign one.
    Unstamped,
    /// Stamped below the released format: a development build's.
    BelowFloor { found: i64 },
    /// Stamped above this build's version: a newer build's.
    Newer { found: i64 },
}

impl Unwritable {
    /// The writer's refusal of the file at `path`, in its words:
    /// [`SchemaTooNew`] or [`SchemaTooOld`], which a caller downcasts to.
    pub fn refusal(self, path: &Path) -> anyhow::Error {
        match self {
            Unwritable::Newer { found } => SchemaTooNew {
                found,
                supported: FACT_SCHEMA_VERSION,
            }
            .into(),
            Unwritable::Unstamped => SchemaTooOld {
                found: 0,
                path: path.to_path_buf(),
            }
            .into(),
            Unwritable::BelowFloor { found } => SchemaTooOld {
                found,
                path: path.to_path_buf(),
            }
            .into(),
        }
    }
}

/// What stands at a path, by the store's one look ([`stands_at`]).
pub(crate) enum Stands {
    /// Nothing: no entry has the name.
    Nothing,
    /// A file.
    File,
    /// Something that is no file, said as what the path is: "is a
    /// directory".
    NoFile(&'static str),
    /// The path could not be looked at, so nothing is known of it.
    Unknown(std::io::Error),
}

/// The store's one look at a path. [`Stands::Nothing`] only where no
/// entry has the name: a link whose target is missing is an entry, and
/// what opens the name to make a file would make the link's target.
pub(crate) fn stands_at(path: &Path) -> Stands {
    use std::io::ErrorKind::NotFound;
    match std::fs::metadata(path) {
        Ok(found) if found.is_file() => Stands::File,
        Ok(found) if found.is_dir() => Stands::NoFile("is a directory"),
        Ok(_) => Stands::NoFile("is not a file"),
        // nothing where the name leads: the name itself, without
        // following it
        Err(e) if e.kind() == NotFound => match std::fs::symlink_metadata(path) {
            Ok(found) if found.file_type().is_symlink() => Stands::NoFile("is a link to nothing"),
            Err(e) if e.kind() == NotFound => Stands::Nothing,
            // an entry made between the two looks, or one that cannot
            // be read: not known
            Ok(_) => Stands::Unknown(e),
            Err(e) => Stands::Unknown(e),
        },
        Err(e) => Stands::Unknown(e),
    }
}

/// Whether a file stands at `path`: `false` only for a name with nothing
/// at it, the one case a door may make a file in or call a file missing.
/// Anything else that is no file is an error that says what was found: a
/// directory, a link whose target is missing or another thing standing
/// there, or a path that could not be looked at, of which nothing is
/// known. So what stands in a file's place is never taken for an absent
/// file, which a writing door would try to make and a refusal would tell
/// a person to make way for. The look every door onto a file of the
/// store takes: the facts' ([`FactsFile`], [`FactsWriter::open`]), the
/// intent's and the user file's read-only openers, a frontend's before
/// it opens a file read-only, and a lock's where its file would not open
/// ([`world::Lock::acquire`]).
pub fn file_stands(path: &Path) -> Result<bool> {
    match stands_at(path) {
        Stands::File => Ok(true),
        Stands::Nothing => Ok(false),
        Stands::NoFile(what) => anyhow::bail!(
            "{} {what}, where a file of this store belongs; it was left as found",
            path.display()
        ),
        Stands::Unknown(e) => anyhow::bail!(
            "{} could not be looked at ({e}), so whether a file of this store stands there is not known; nothing was read or made there",
            path.display()
        ),
    }
}

impl FactsFile {
    /// What the file at `path` is, read and left as found: nothing is
    /// made, migrated or written. A WAL file's `-wal` and `-shm` may be
    /// created beside it, as for any reader. [`Behind::Absent`] only for a
    /// path that is certainly not there ([`file_stands`]).
    pub fn at(path: &Path) -> Result<FactsFile> {
        Ok(match Self::looked_at(path)? {
            Some((file, _)) => file,
            None => FactsFile::Behind(Behind::Absent),
        })
    }

    /// What the file at `path` is, with the read-only connection it was
    /// read through: none where the path is certainly not there
    /// ([`file_stands`]), and none is made. No journal-mode switch and no
    /// pragma write, only the busy timeout (a connection setting: a daemon
    /// may be writing).
    fn looked_at(path: &Path) -> Result<Option<(FactsFile, Connection)>> {
        if !file_stands(path)? {
            return Ok(None);
        }
        let mut conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .with_context(|| format!("opening {} read-only", path.display()))?;
        conn.busy_timeout(store_wait())?;
        let file = Self::on(&mut conn)?;
        Ok(Some((file, conn)))
    }

    /// What the file `conn` is open on is, its stamp and its tables from
    /// one snapshot: a deferred transaction that writes nothing and takes
    /// no write lock, so a create committing between the two reads cannot
    /// show its tables beside a stamp read before it, and a reader never
    /// waits behind an ingest.
    fn on(conn: &mut Connection) -> Result<FactsFile> {
        let gate = conn.transaction_with_behavior(TransactionBehavior::Deferred)?;
        let file = Self::read(&gate)?;
        gate.rollback()?;
        Ok(file)
    }

    /// The reading itself, inside the caller's transaction: the stamp,
    /// and under a stamp of 0 whether the file holds any table.
    fn read(conn: &Connection) -> Result<FactsFile> {
        let found: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        Ok(match found {
            FACT_SCHEMA_VERSION => FactsFile::Current,
            0 if has_tables(conn)? => FactsFile::Refused(Unwritable::Unstamped),
            0 => FactsFile::Behind(Behind::Empty),
            v if v > FACT_SCHEMA_VERSION => FactsFile::Refused(Unwritable::Newer { found: v }),
            v if v < FACT_SCHEMA_FLOOR => FactsFile::Refused(Unwritable::BelowFloor { found: v }),
            v => FactsFile::Behind(Behind::Older { found: v }),
        })
    }
}

/// Malformed external input at the record boundary: a 2xx body that lacks
/// the identity-bearing shape ingest depends on. A stable kind (downcast
/// target) per C47 (malformed input is a structured error); no fact is written when
/// `record` returns it — the ingest transaction rolls back whole, so a
/// malformed body can never retire tabs, characters, or items, and never
/// mints a response row a snapshot could cite as a basis. What it does
/// leave (N44: character bodies refused for an id-less item would
/// otherwise leave nothing to read) is the body itself, verbatim, in
/// `refused` — a table no basis query reads — so the finding can be
/// inspected instead of re-fetched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MalformedBody {
    /// Endpoint whose body was malformed (`"stashes"`, `"characters"`, …).
    pub endpoint: &'static str,
    /// What was missing.
    pub missing: &'static str,
    /// Where, when the missing thing is an item's id: the array and index.
    pub at: Option<ItemAt>,
    /// The `refused` row that kept the body, once `record` has written it
    /// (`None` inside ingest, before the refusal is recorded).
    pub kept: Option<i64>,
    /// C145 (a refusal stays a refusal): `record` tried to keep the body in
    /// `refused` and could not. The body is still refused as malformed —
    /// never reported as a raw storage error the daemon would not
    /// recognise — and the words say the evidence is lost.
    pub not_kept: bool,
}

/// The position of an item in a body: `array[index]`, or a gem socketed
/// in it, `array[index].socketedItems[socketed]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemAt {
    pub array: &'static str,
    pub index: usize,
    pub socketed: Option<usize>,
}

impl std::fmt::Display for ItemAt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}[{}]", self.array, self.index)?;
        if let Some(gem) = self.socketed {
            write!(f, ".socketedItems[{gem}]")?;
        }
        Ok(())
    }
}

impl std::fmt::Display for MalformedBody {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "malformed {} response: missing {}",
            self.endpoint, self.missing
        )?;
        if let Some(at) = self.at {
            write!(f, " at `{at}`")?;
        }
        if let Some(id) = self.kept {
            write!(f, " — body kept verbatim, as refused body {id}")?;
        }
        if self.not_kept {
            write!(f, " — the body could not be kept as evidence")?;
        }
        Ok(())
    }
}

impl std::error::Error for MalformedBody {}

impl MalformedBody {
    const fn new(endpoint: &'static str, missing: &'static str) -> Self {
        Self {
            endpoint,
            missing,
            at: None,
            kept: None,
            not_kept: false,
        }
    }
}

/// C145: what a refusal says is missing when an item array's key is
/// present with a value that is not an array.
fn array_missing(key: &str) -> &'static str {
    match key {
        "items" => "an `items` array",
        "children" => "a `children` array",
        "socketedItems" => "a `socketedItems` array",
        "leagues" => "a `leagues` array",
        "inventory" => "an `inventory` array",
        "equipment" => "an `equipment` array",
        "jewels" => "a `jewels` array",
        "rucksack" => "a `rucksack` array",
        "guardian" => "a `guardian` array",
        "wickerman" => "a `wickerman` array",
        "skills" => "a `skills` array",
        _ => "an item array",
    }
}

/// C145 (a present key of the wrong type is malformed; an absent key is
/// empty): the array at `key`, the empty slice when the key is absent, a
/// refusal when it is present as anything but an array — never an empty
/// list that would retire every fact the key's location holds.
fn present_array<'a>(
    parent: &'a serde_json::Map<String, Value>,
    key: &str,
    endpoint: &'static str,
) -> Result<&'a [Value]> {
    match parent.get(key) {
        None => Ok(&[]),
        Some(Value::Array(values)) => Ok(values),
        Some(_) => Err(MalformedBody::new(endpoint, array_missing(key)).into()),
    }
}

/// A body `record` refused as malformed, kept verbatim as evidence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Refused {
    pub id: i64,
    pub endpoint: String,
    pub params: Value,
    pub fetched_at: i64,
    /// C53: `fetched_at` in words at the answer's time, where the
    /// answer's maker says it ([`Refused::aged`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fetched_at_age: Option<String>,
    pub status: u16,
    /// The refusal, as `MalformedBody` displayed it (array and index
    /// included when an item's id was the missing thing).
    pub reason: String,
    /// The whole body, untouched. `None` from `refused_list` (the listing
    /// leaves bodies on disk); `Some` from `refused`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Value>,
}

/// Item fields the server re-randomizes per fetch (ground-truth N36, seen
/// while `veiledMods` held strings; its objects are taken to be the same,
/// N63), so they never count as a change.
pub const VOLATILE_ITEM_FIELDS: &[&str] = &["veiledMods"];

/// Where the character response keeps its items (documented arrays;
/// `guardian` is the animate guardian's gear on PoE1, `skills` PoE2's,
/// `wickerman` the Viscera attached to 3.30's Wickerman, N53).
/// An array of item-shaped objects that is *not* named here is the drift
/// tripwire's business: counted, surfaced, never lifted.
const CHARACTER_ITEM_ARRAYS: &[&str] = &[
    "inventory",
    "equipment",
    "jewels",
    "rucksack",
    "guardian",
    "wickerman",
    "skills",
];

/// Which API response a body is. The daemon maps a job kind onto this; the
/// store maps it onto tables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Endpoint {
    Leagues,
    Profile,
    /// `realm` on the four data endpoints is the request's realm — what
    /// the URL was rendered with — and is what the facts are stamped
    /// with; a body's own `realm` field stays verbatim in its json.
    Characters {
        realm: String,
    },
    Character {
        realm: String,
        name: String,
    },
    Stashes {
        realm: String,
        league: String,
    },
    /// One tab or one substash; `sub` is the substash id under tab `id`.
    Stash {
        realm: String,
        league: String,
        id: String,
        sub: Option<String>,
    },
}

impl Endpoint {
    /// The daemon's job vocabulary → endpoint. `None` for kinds that carry
    /// no storable response (sleep, fetch, whoami, an unknown kind). This is the
    /// decode boundary where an omitted realm means pc and an omitted
    /// league means Standard, so persisted pre-realm jobs still decode;
    /// the daemon sends both explicitly.
    pub fn from_job(kind: &str, params: &Value) -> Option<Endpoint> {
        let s = |k: &str| params.get(k).and_then(Value::as_str).map(str::to_string);
        let realm = || s("realm").unwrap_or_else(|| "pc".into());
        let league = || s("league").unwrap_or_else(|| "Standard".into());
        Some(match kind {
            "leagues" => Endpoint::Leagues,
            "profile" => Endpoint::Profile,
            "characters" => Endpoint::Characters { realm: realm() },
            "character" => Endpoint::Character {
                realm: realm(),
                name: s("name")?,
            },
            "stashes" => Endpoint::Stashes {
                realm: realm(),
                league: league(),
            },
            "stash" => Endpoint::Stash {
                realm: realm(),
                league: league(),
                id: s("id")?,
                sub: s("sub"),
            },
            _ => return None,
        })
    }

    /// The key a fetch target is known by across responses (C111, spent by
    /// response): a tab's or page's coordinate, a character's realm and
    /// name; none for a listing, which its basis's response id tells.
    pub fn fetch_key(&self) -> Option<String> {
        match self {
            Endpoint::Stash {
                realm,
                league,
                id,
                sub,
            } => Some(format!(
                "stash/{realm}/{league}/{id}/{}",
                sub.as_deref().unwrap_or("")
            )),
            Endpoint::Character { realm, name } => Some(format!("character/{realm}/{name}")),
            _ => None,
        }
    }

    /// The params a response row keeps: the request's as given, with the
    /// endpoint's own coordinate filled in where they leave it out, so a
    /// row always says which target it fetched (C111, spent by response).
    fn identified(&self, params: &Value) -> Value {
        let mut out = params.clone();
        let Some(o) = out.as_object_mut() else {
            return out;
        };
        let mut fill = |k: &str, v: &str| {
            o.entry(k.to_string())
                .or_insert_with(|| Value::String(v.to_string()));
        };
        match self {
            Endpoint::Stash {
                realm,
                league,
                id,
                sub,
            } => {
                fill("realm", realm);
                fill("league", league);
                fill("id", id);
                if let Some(sub) = sub {
                    fill("sub", sub);
                }
            }
            Endpoint::Character { realm, name } => {
                fill("realm", realm);
                fill("name", name);
            }
            _ => {}
        }
        out
    }

    fn name(&self) -> &'static str {
        match self {
            Endpoint::Leagues => "leagues",
            Endpoint::Profile => "profile",
            Endpoint::Characters { .. } => "characters",
            Endpoint::Character { .. } => "character",
            Endpoint::Stashes { .. } => "stashes",
            Endpoint::Stash { .. } => "stash",
        }
    }
}

/// What one `record` did, for logs and tests.
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Ingest {
    pub response_id: i64,
    pub items: usize,
    pub added: usize,
    pub moved: usize,
    pub changed: usize,
    pub removed: usize,
    /// Item-shaped objects left in a character envelope in an array this
    /// build does not lift (the drift tripwire): surfaced, never a failure.
    pub unlifted: usize,
    /// Item-granted skills left in place (PoE2, N44): id-less
    /// gem entries a weapon or shield grants, each kept verbatim inside
    /// its host's `socketedItems` and, under `skills`, in the envelope —
    /// a property of the host, never an item fact.
    pub granted: usize,
    /// `Some(n)` when the fetch was of a location a listing has retired:
    /// the whole body stays verbatim in the response row and nothing
    /// else lands — membership belongs to the listing, and only a listing
    /// revives a location (clearing its `fetched_at`, so the next plan
    /// fetches it again). `n` counts every item fact the body carried,
    /// socketed gems included; `Some(0)` is a withheld fetch of an empty
    /// location. `None`: an ordinary response.
    pub withheld: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabRow {
    pub realm: String,
    pub league: String,
    pub id: String,
    pub parent: Option<String>,
    pub name: String,
    pub r#type: String,
    pub idx: Option<i64>,
    pub listed_at: Option<i64>,
    /// C163 (every time a document carries has its words beside it):
    /// `listed_at` in words at the answer's time, `never` where the tab
    /// was never listed, where the answer's maker says it
    /// ([`TabRow::aged`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listed_at_age: Option<String>,
    pub fetched_at: Option<i64>,
    /// C53: `fetched_at` in words at the answer's time (`6d ago`,
    /// `never`), where the answer's maker says it ([`TabRow::aged`]);
    /// absent from a row no maker aged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fetched_at_age: Option<String>,
    pub removed_at: Option<i64>,
    /// C163: `removed_at` in words at the answer's time where the tab
    /// left, absent where it stands, as an item's removal is said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed_at_age: Option<String>,
    /// Live (not removed) items whose location is this tab.
    pub item_count: i64,
    /// Item facts the last landed body carried (its `_split` count);
    /// `None` when never fetched — so a reader can tell "fetched, and the
    /// body was empty" from "never fetched".
    pub fetched_items: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterRow {
    /// The GGG character id — identity, stable across renames; the full
    /// 64-hex string, since policy ids match exactly.
    pub id: String,
    pub name: String,
    pub realm: String,
    pub league: Option<String>,
    pub class: Option<String>,
    pub level: Option<i64>,
    pub listed_at: Option<i64>,
    /// C53: `listed_at` in words at the answer's time, where the answer's
    /// maker says it ([`CharacterRow::aged`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listed_at_age: Option<String>,
    /// Set once the full character (equipment + inventory) has been fetched;
    /// a listed-only character has items only if a fetch ever ran.
    pub fetched_at: Option<i64>,
    /// C53: `fetched_at` in words at the answer's time, where the
    /// answer's maker says it ([`CharacterRow::aged`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fetched_at_age: Option<String>,
    /// Live (not removed) items whose location is this character.
    pub item_count: i64,
    /// Item facts the last landed body carried (the sum of its `_split`
    /// counts, socketed gems excluded); `None` when never fetched or
    /// revived without a standing fetch. A stripped character is
    /// `Some(0)` beside `fetched_at`; a never-fetched one is `None`.
    pub fetched_items: Option<i64>,
}

impl Refused {
    /// C53: the row with its fetch's age said at `now`, the answer's
    /// time.
    pub fn aged(mut self, now: i64) -> Refused {
        self.fetched_at_age = Some(age::ago(now, Some(self.fetched_at)));
        self
    }
}

impl EventRow {
    /// C53: the event with its time's age said at `now`, the answer's
    /// time.
    pub fn aged(mut self, now: i64) -> EventRow {
        self.at_age = Some(age::ago(now, Some(self.at)));
        self
    }
}

impl TabRow {
    /// C53 (an age the text prints stands in words beside its epoch) and
    /// C163 (every time a document carries has its words beside it): the
    /// row with its listing's, its fetch's and its removal's ages said at
    /// `now`, the answer's time.
    pub fn aged(mut self, now: i64) -> TabRow {
        self.listed_at_age = Some(age::ago(now, self.listed_at));
        self.fetched_at_age = Some(age::ago(now, self.fetched_at));
        self.removed_at_age = self.removed_at.map(|at| age::ago(now, Some(at)));
        self
    }
}

impl CharacterRow {
    /// C53: the row with its listing's and its fetch's ages said at
    /// `now`, the answer's time.
    pub fn aged(mut self, now: i64) -> CharacterRow {
        self.listed_at_age = Some(age::ago(now, self.listed_at));
        self.fetched_at_age = Some(age::ago(now, self.fetched_at));
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemRow {
    pub id: String,
    pub realm: String,
    pub league: Option<String>,
    pub location_kind: String,
    pub location_id: String,
    /// The array the item came from (`items` for a stash; a character's
    /// `inventory`, `equipment`, `jewels`, `rucksack`, `guardian`,
    /// `wickerman`, or `skills`). `None`: a row older than the column, whose
    /// value is not in its json.
    pub container: Option<String>,
    pub socketed_in: Option<String>,
    pub name: String,
    pub type_line: String,
    pub base_type: String,
    pub rarity: Option<String>,
    pub stack_size: Option<i64>,
    pub first_seen: i64,
    pub last_seen: i64,
    pub removed_at: Option<i64>,
    pub json: Value,
}

/// C126 (a league the list lacks is a note): the account's league list
/// as the latest successful `leagues` response gave it, read from that
/// response's envelope (the body has no item arrays, so the envelope is
/// the body), never from the `leagues` table, which upserts and never
/// retires a row. A league that left the list is not in it, and a list
/// fetched empty is a fetched list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeagueList {
    /// When that response landed, unix seconds.
    pub fetched_at: i64,
    /// The league ids it listed, in its order.
    pub ids: Vec<String>,
    /// The same entries, each with its realm: a league's id is unique
    /// only within its realm (C58), so a reader that asks whether the list
    /// holds a (realm, league) matches both ([`LeagueEntry::holds`]).
    pub entries: Vec<LeagueEntry>,
}

/// One entry of the stored league list: its id, the realm it names, and
/// when it started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeagueEntry {
    pub id: String,
    /// The realm the entry carries (the real endpoint's and the mock's
    /// carry one), pc where it carries none: the list is asked with no
    /// realm, which is pc (C58).
    pub realm: String,
    /// The entry's `startAt` as GGG gives it, ISO 8601 UTC read as
    /// seconds since 1970 ([`age::parse_utc`]); `None` where the entry
    /// gives none, or none that reads (without it nothing would mark the
    /// new league).
    pub started_at: Option<i64>,
}

impl LeagueEntry {
    /// C126: whether this entry is `league` in `realm`.
    pub fn holds(&self, realm: &str, league: &str) -> bool {
        self.id == league && self.realm == realm
    }
}

impl LeagueList {
    /// C126: whether the list holds `league` in `realm` ([`LeagueEntry::holds`]).
    pub fn holds(&self, realm: &str, league: &str) -> bool {
        self.entries.iter().any(|e| e.holds(realm, league))
    }
}

/// What the store holds of one league of a realm: its live tabs and its
/// live characters, `league` `None` for the realm's characters the
/// listing gave no league ([`Store::leagues_held`]). Neutral (C39): no
/// policy in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeagueHeld {
    pub league: Option<String>,
    pub tabs: i64,
    pub characters: i64,
}

/// What names an account's leagues, for the realms asked: the league list
/// as last fetched, and what the store holds of each realm's leagues with
/// when the realm's characters were last listed. The one read behind
/// every answer to "is this league known" and "which leagues are there"
/// ([`Store::league_listings`], and a refresh snapshot's for its own
/// realm), so no two of them disagree. Neutral (C39): which realms the
/// league list is of is the reader's to know.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeagueListings {
    /// `None` when no league list was ever fetched.
    pub list: Option<LeagueList>,
    /// One per realm asked, in the order asked.
    pub realms: Vec<RealmListings>,
}

/// One realm's part of [`LeagueListings`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RealmListings {
    pub realm: String,
    /// When the realm's character list was last fetched; `None` when it
    /// never was.
    pub characters_fetched_at: Option<i64>,
    /// The realm's leagues with live tabs or characters
    /// ([`Store::leagues_held`]).
    pub held: Vec<LeagueHeld>,
}

impl LeagueListings {
    /// Whether any listing names `league` in `realm`: the league list
    /// ([`LeagueList::holds`]), or a live tab or character in it. A
    /// character with no league names none.
    pub fn names(&self, realm: &str, league: &str) -> bool {
        self.list.as_ref().is_some_and(|l| l.holds(realm, league))
            || self
                .realm(realm)
                .is_some_and(|r| r.held.iter().any(|h| h.league.as_deref() == Some(league)))
    }

    /// One realm's part, where it was asked.
    pub fn realm(&self, realm: &str) -> Option<&RealmListings> {
        self.realms.iter().find(|r| r.realm == realm)
    }
}

/// [`Store::league_listings`] in a transaction a document's reads share.
pub(crate) fn league_listings_in(
    tx: &rusqlite::Transaction,
    realms: &[&str],
) -> Result<LeagueListings> {
    Ok(LeagueListings {
        list: league_list_in(tx)?,
        realms: realms
            .iter()
            .map(|realm| {
                Ok(RealmListings {
                    realm: realm.to_string(),
                    characters_fetched_at: snapshot::character_basis(tx, realm)?
                        .map(|listing| listing.fetched_at),
                    held: leagues_held_in(tx, realm)?,
                })
            })
            .collect::<Result<_>>()?,
    })
}

/// The latest successful `leagues` response's list, or none when no list
/// was ever fetched. Latest is the response recorded last, by its id, as
/// the stash and character listing readers take it: a clock set back
/// between two fetches never makes the older list the current one. A stored envelope that does not parse is an error
/// naming its row, never a panic (C47).
pub(crate) fn league_list_in(conn: &Connection) -> Result<Option<LeagueList>> {
    let latest: Option<(i64, i64, String)> = conn
        .query_row(
            "SELECT id, fetched_at, envelope FROM responses
              WHERE endpoint = 'leagues' AND status BETWEEN 200 AND 299
              ORDER BY id DESC LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let Some((id, fetched_at, envelope)) = latest else {
        return Ok(None);
    };
    let body: Value = serde_json::from_str(&envelope)
        .with_context(|| format!("response {id}: the stored league list does not parse"))?;
    let entries: Vec<LeagueEntry> = body
        .get("leagues")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|l| {
            Some(LeagueEntry {
                id: l.get("id").and_then(Value::as_str)?.to_string(),
                realm: l
                    .get("realm")
                    .and_then(Value::as_str)
                    .unwrap_or("pc")
                    .to_string(),
                started_at: l
                    .get("startAt")
                    .and_then(Value::as_str)
                    .and_then(age::parse_utc),
            })
        })
        .collect();
    let ids = entries.iter().map(|e| e.id.clone()).collect();
    Ok(Some(LeagueList {
        fetched_at,
        ids,
        entries,
    }))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventRow {
    pub at: i64,
    /// C53: `at` in words at the answer's time, where the answer's maker
    /// says it ([`EventRow::aged`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at_age: Option<String>,
    pub item_id: String,
    pub kind: String,
    pub from_location: Option<String>,
    pub to_location: Option<String>,
    pub name: Option<String>,
    pub type_line: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Status {
    pub path: String,
    pub bytes: u64,
    pub responses: i64,
    pub leagues: i64,
    /// Whether the league list was ever fetched: `fetched` where a
    /// `leagues` response landed, its list empty or not, else `never
    /// fetched`; the bare count read as a contradiction beside tabs in
    /// seven leagues, and a count of zero is not a fetch of none.
    #[serde(default)]
    pub league_list: String,
    /// The latest league list alone, beside the two above (C146, a count
    /// says what it counts): `leagues` counts every league id seen across
    /// every league fetch, a union that never retires a row, where this
    /// is what the latest fetch listed and when.
    #[serde(default)]
    pub league_list_latest: LeagueListLatest,
    pub characters: i64,
    pub tabs: i64,
    pub items: i64,
    pub items_removed: i64,
    pub events: i64,
    /// The drift tripwire's count: item-shaped objects in characters'
    /// data under a key this build does not read as items, as of each
    /// live character's latest fetch (so it clears once a build that
    /// reads them has fetched); no search counts them. Non-zero means GGG
    /// added an item list the store does not know — a code change, not a
    /// fault. Its words on every surface: C146, a count says what it
    /// counts. A stored count under a key this build does read is
    /// [`Status::next_fetch_items`], never this.
    pub unlifted_items: i64,
    /// Item-shaped objects a character's stored data counts as unread
    /// (`_unlifted`) under a key this build reads as items
    /// (the store's `CHARACTER_ITEM_ARRAYS`): stored by an earlier build, before
    /// it read that kind of item list, so no search counts them yet;
    /// each becomes an item at its character's next fetch. Not drift,
    /// and nothing migrates them.
    #[serde(default)]
    pub next_fetch_items: i64,
    /// Fetches withheld — of tabs or characters the latest list no longer
    /// named (C29), their bodies kept on the response row as evidence and
    /// in no search or count — and the items they carried in total
    /// (`responses.withheld`).
    pub withheld_responses: i64,
    pub withheld_items: i64,
    /// Bodies `record` refused as malformed and kept verbatim in
    /// `refused` — evidence, never facts (`acq store refused`).
    pub refused_bodies: i64,
    /// When the newest refused body was fetched, and its age in words at
    /// the answer's time (C163), beside their count; absent where
    /// none was refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused_latest_at: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused_latest_at_age: Option<String>,
    /// Entries of the skills PoE2 characters' items grant (`_granted`),
    /// as of each live character's latest fetch: GGG shows a granted
    /// skill once in each place it appears, the item's sockets and the
    /// character's skills, so one skill can be two entries. Entries with
    /// no id of their own, kept with their character and never counted
    /// as items; the field's name is the contract (C53), its words these
    /// (C146).
    pub granted_skills: i64,
    /// The greatest `item_events.id`, 0 for none: a watermark, so a
    /// later read asks for the events committed after this status was
    /// taken ([`Store::events_after`]). The id is a rowid that only
    /// grows (nothing deletes from `item_events`), where `at` is whole
    /// seconds and two ingests in one second share it. Not a count, so
    /// not printed with the counts.
    #[serde(skip)]
    pub last_event: i64,
    /// How old the facts are over every realm and league the store holds
    /// (C162, the one derivation every answer's facts take,
    /// `coverage::of`): the locations fetched and never fetched, by type
    /// and league, the oldest and newest fetch with their locations, when
    /// the oldest of the location lists was seen, each age in words at the
    /// answer's time; the keys a search's scope names them by.
    #[serde(default)]
    pub facts: coverage::Coverage,
}

impl Status {
    /// C163: the newest refused body's age in words at `now`.
    fn aged(mut self, now: i64) -> Status {
        self.refused_latest_at_age = self.refused_latest_at.map(|at| age::ago(now, Some(at)));
        self
    }
}

/// When a tab `t` left: its own retirement, or its parent's, which takes
/// a substash with it though the substash keeps its row (C54). The one
/// test of a live tab, `{TAB_GONE} IS NULL`: the corpus's locations and
/// coverage, `tabs`' rows and `store status`'s tab count. The planner's
/// and the pricing snapshots read a row's own `removed_at`, to report a
/// retired parent's substashes as the orphans they are.
pub(crate) const TAB_GONE: &str =
    "COALESCE(t.removed_at, (SELECT p.removed_at FROM tabs p WHERE p.realm = t.realm
                                  AND p.league = t.league AND p.id = t.parent))";

/// [`Store::leagues_held`] over `conn`: the store's own connection, or
/// a read transaction a document's reads share. A tab is counted by the
/// one test of a live tab ([`TAB_GONE`]), a retired parent's substash
/// left out as `tabs`' rows leave it.
pub(crate) fn leagues_held_in(conn: &Connection, realm: &str) -> Result<Vec<LeagueHeld>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT league, SUM(n_tabs), SUM(n_characters) FROM (
             SELECT t.league AS league, 1 AS n_tabs, 0 AS n_characters FROM tabs t
              WHERE t.realm = ?1 AND {TAB_GONE} IS NULL
             UNION ALL
             SELECT league, 0, 1 FROM characters WHERE realm = ?1 AND removed_at IS NULL)
          GROUP BY league ORDER BY league IS NULL, league"
    ))?;
    let rows = stmt.query_map([realm], |r| {
        Ok(LeagueHeld {
            league: r.get(0)?,
            tabs: r.get(1)?,
            characters: r.get(2)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// A league's live tabs in listing order (folder children after their
/// folder, substashes after their tab), over `conn`: the store's own
/// connection, or a read transaction a document's reads share.
fn tabs_in(conn: &Connection, realm: &str, league: &str) -> Result<Vec<TabRow>> {
    let mut stmt = conn.prepare(&format!(

        "SELECT t.realm, t.league, t.id, t.parent, COALESCE(t.name, ''), COALESCE(t.type, ''), t.idx, t.listed_at, t.fetched_at, t.removed_at,
                (SELECT count(*) FROM items i WHERE i.realm = t.realm AND i.league = t.league AND i.location_kind = 'stash' AND i.location_id = t.id AND i.removed_at IS NULL),
                CASE WHEN t.fetched_at IS NULL THEN NULL
                     ELSE COALESCE(json_extract(t.json, '$.stash._split.items'), json_extract(t.json, '$._split.items')) END
           FROM tabs t WHERE t.realm = ?1 AND t.league = ?2 AND {TAB_GONE} IS NULL ORDER BY {TAB_ORDER_KEYS}"
    ))?;
    let rows = stmt.query_map([realm, league], |r| {
        Ok(TabRow {
            realm: r.get(0)?,
            league: r.get(1)?,
            id: r.get(2)?,
            parent: r.get(3)?,
            name: r.get(4)?,
            r#type: r.get(5)?,
            idx: r.get(6)?,
            listed_at: r.get(7)?,
            listed_at_age: None,
            fetched_at: r.get(8)?,
            fetched_at_age: None,
            removed_at: r.get(9)?,
            removed_at_age: None,
            item_count: r.get(10)?,
            fetched_items: r.get(11)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// The latest league list's count and age ([`Status::league_list_latest`]):
/// `count` and `fetched_at` null and the age `never` where no list was
/// ever fetched; a list fetched empty counts 0 (C53: the age in words
/// beside its epoch, at the answer's time).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeagueListLatest {
    pub count: Option<usize>,
    pub fetched_at: Option<i64>,
    pub fetched_at_age: String,
}

/// GGG's tab type for a folder: a tab that groups other tabs and holds no
/// items of its own, so it is listed and never fetched. The store's one
/// spelling of the word: every consumer, SQL included, asks this
/// or [`is_folder_type`].
pub const FOLDER_TAB_TYPE: &str = "Folder";

/// Whether a GGG tab type is a folder.
pub fn is_folder_type(tab_type: &str) -> bool {
    tab_type == FOLDER_TAB_TYPE
}

pub mod age;
pub mod annotations;
pub mod backup;
pub mod bound;
pub mod corpus;
pub mod coverage;
pub mod derived;
mod digest;
pub mod index;
pub mod jobs;
pub mod snapshot;
pub mod user;
pub mod world;
#[cfg(windows)]
pub mod world_windows;
pub use annotations::{
    AnnotationError, AnnotationList, AnnotationRow, Annotations, IntentValue, Provenance,
    UnreadableRow, ValueError, annotations_path, check_value,
};
pub use corpus::{
    CorpusHeader, CorpusItem, CorpusItems, GameSeen, Gone, ListingSeen, LocationRow, Membership,
    RealmScope, Revision, StashListing, release,
};
pub use index::{
    AccountEntry, FactsBinding, HoldsAccountFacts, Index, Resolve, Selector, account_matches,
    index_path, same_name,
};
pub use snapshot::{
    BUYOUT_KIND, CharacterSnapshot, Fetched, ItemSnapshot, ListingBasis, PricingFrame,
    PricingSnapshot, PricingTab, RefreshSnapshot, SYNC_POLICY_KEY, SYNC_POLICY_KIND,
    SYNC_POLICY_SCOPE, TabSnapshot,
};
pub use user::{
    SAVED_SEARCH_SCOPE, SavedQuery, SavedScope, SavedSearch, USER_FILE, User, UserList, user_path,
};
pub use world::store_dir;

/// Listing order shared by [`Store::tabs`], [`Store::refresh_snapshot`]
/// and [`Store::read_corpus`] — the keys of an `ORDER BY` over `tabs t`:
/// folder children after their folder, substashes after their tab.
pub(crate) const TAB_ORDER_KEYS: &str = "COALESCE((SELECT p.idx FROM tabs p WHERE p.realm = t.realm AND p.league = t.league AND p.id = t.parent), t.idx, 1000000),
                       t.parent IS NOT NULL, COALESCE(t.idx, 0), t.name";

/// A read's `limit` as SQLite binds it: past `i64::MAX` it is
/// `i64::MAX`, never the negative an `as` cast wraps to, which
/// SQLite reads as no limit by accident rather than by rule.
fn sql_limit(limit: usize) -> i64 {
    i64::try_from(limit).unwrap_or(i64::MAX)
}

/// The knob that fixes [`now`]: whole seconds since 1970.
pub const NOW_KNOB: &str = "ACQ_NOW";

/// This process's now, in whole seconds since 1970: every time the store
/// stamps and every age a frontend says is measured against it.
/// `ACQ_NOW=<secs>` fixes it, so every process of one test reads one
/// instant and two runs compared whole cannot straddle a second (the
/// test harness's isolation list sets it). Unset, the system clock.
///
/// It reaches only this function. The daemon's limiter and its job
/// times read the limiter's own wall, deadlines and waits run on
/// `Instant`, and neither moves with it.
///
/// A value that is not whole seconds is refused at each binary's start,
/// by [`check_now`], which is this knob's first read; the value is read
/// once and kept. A caller that skips the start's check and holds a bad
/// value reads the system clock.
pub fn now() -> i64 {
    match fixed_now() {
        Ok(Some(at)) => *at,
        _ => SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0),
    }
}

/// The refusal every binary makes at start, beside the provider's
/// (C88): `ACQ_NOW` set to anything but whole seconds since 1970 stops
/// the process in words, never a silent fall back to the system clock.
pub fn check_now() -> std::result::Result<(), String> {
    fixed_now().as_ref().map(|_| ()).map_err(String::clone)
}

/// Fix this process's [`now`] at `at`, for a process that spawns the
/// others and stamps times itself: the test harness, whose own store
/// writes would otherwise read the system clock while its children read
/// `ACQ_NOW`.
/// Answers the instant now reads from here on: `at`, or one this process
/// already fixed. A process whose now was already read unfixed is
/// refused, so a pin that came too late is said, never silently half
/// applied.
pub fn pin_now(at: i64) -> std::result::Result<i64, String> {
    let _ = fixed_now_cell().set(Ok(Some(at)));
    match fixed_now() {
        Ok(Some(fixed)) => Ok(*fixed),
        Ok(None) => Err(format!(
            "this process read the system clock before its now was pinned at {at}"
        )),
        Err(words) => Err(words.clone()),
    }
}

/// [`NOW_KNOB`] as read once by this process: absent, the instant it
/// fixes, or the refusal's words.
fn fixed_now() -> &'static std::result::Result<Option<i64>, String> {
    fixed_now_cell().get_or_init(|| parse_now(std::env::var_os(NOW_KNOB).as_deref()))
}

fn fixed_now_cell() -> &'static std::sync::OnceLock<std::result::Result<Option<i64>, String>> {
    static FIXED: std::sync::OnceLock<std::result::Result<Option<i64>, String>> =
        std::sync::OnceLock::new();
    &FIXED
}

/// [`NOW_KNOB`]'s value as the instant it fixes: unset is none; whole
/// seconds since 1970 is that instant; anything else is refused in words
/// that say the form.
pub(crate) fn parse_now(
    value: Option<&std::ffi::OsStr>,
) -> std::result::Result<Option<i64>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    match value.to_str().and_then(|v| v.parse::<i64>().ok()) {
        Some(at) if at >= 0 => Ok(Some(at)),
        _ => Err(format!(
            "{NOW_KNOB}={} is refused: it takes whole seconds since 1970, the one instant \
             every process of a test reads as now (unset, the system clock)",
            value.to_string_lossy()
        )),
    }
}

/// An account's facts, read: every method reads the facts file and none
/// can alter it (C193, a frontend reads the facts through a type that
/// cannot write them). What it writes is other files: the backup's
/// [`Store::export`], and what readers keep beside the facts (C212,
/// `derived.rs`). [`Store::open_read_only`] gives it a read-only
/// connection as well; [`FactsWriter`] holds one over its own writing
/// connection and reads through it.
pub struct Store {
    conn: Connection,
    path: PathBuf,
    /// What readers keep of what they derived, beside the facts
    /// (`derived.rs`): opened by the first call that has it, and asked
    /// for again by the next where one could not.
    derived: std::cell::RefCell<Option<derived::Derived>>,
}

/// C193 (a frontend reads the facts through a type that cannot write
/// them): the facts' writer, the one type whose methods alter a facts
/// file. It makes the file and migrates it ([`FactsWriter::open`]),
/// records a response into it ([`FactsWriter::record`]), re-extracts its
/// columns ([`FactsWriter::rebuild`]) and checkpoints its log
/// ([`FactsWriter::checkpoint`]). The daemon holds one for its ingest,
/// and the verbs' writing door opens one to make, migrate or rebuild a
/// file; no frontend's source names it (`tools/arch-check.sh`, the door
/// grep). It reads as a [`Store`] does, through the one connection it
/// writes on, so a memory store's reader is the database its writer
/// filled.
pub struct FactsWriter {
    store: Store,
}

impl std::ops::Deref for FactsWriter {
    type Target = Store;

    fn deref(&self) -> &Store {
        &self.store
    }
}

/// What a WAL checkpoint did: whether a reader kept it from finishing,
/// how many pages the log held, how many reached the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checkpoint {
    pub busy: bool,
    pub wal_pages: i64,
    pub checkpointed: i64,
}

/// How long a connection on a fact or queue file waits for another
/// connection's lock before a statement is refused as busy, and how long
/// a first open retries the switch to WAL, by default.
const STORE_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

/// The largest wait a knob may name, in seconds: the largest whose
/// milliseconds fit SQLite's signed 32-bit busy timeout, and far below
/// any `Instant` addition.
pub(crate) const MAX_WAIT_SECS: u64 = 2_147_483;

/// C137, the deadline's contract is its expiry behaviour:
/// `ACQ_STORE_WAIT=<secs>` overrides [`STORE_WAIT`], read at each open
/// of a fact or queue file ([`parse_wait`]). The test isolation list
/// widens it, so a starved runner cannot fail a healthy writer; zero
/// refuses a held file at once. The annotation file has its own knob
/// (`ACQ_ANNOTATION_WAIT`, `annotations.rs`), the same shape.
pub(crate) fn store_wait() -> std::time::Duration {
    std::env::var("ACQ_STORE_WAIT")
        .ok()
        .map_or(STORE_WAIT, |v| parse_wait(&v, STORE_WAIT))
}

/// C137: a wait knob's value as the wait it names. A value the consumer
/// cannot represent — over [`MAX_WAIT_SECS`], or not a whole number of
/// seconds — is unsupported and `default` stands; zero is valid and
/// forces the expiry. The one parse both knobs share.
pub(crate) fn parse_wait(value: &str, default: std::time::Duration) -> std::time::Duration {
    value
        .trim()
        .parse::<u64>()
        .ok()
        .filter(|secs| *secs <= MAX_WAIT_SECS)
        .map_or(default, std::time::Duration::from_secs)
}

/// Put a file into WAL mode when it is created, and leave a file already
/// in WAL mode alone (reading the mode takes no lock, and a fresh
/// connection learns it from the header). The switch itself is the one
/// statement SQLite's busy handler does not cover: converting a
/// rollback-mode file takes the write lock from inside the read
/// transaction the pragma opened, and a second process creating the
/// same file at that instant is answered `database is locked` at once —
/// two first-ever `acq price set`s started together meet exactly that on
/// the intent file (`tests/price_story.rs` in acquisition-cli races the
/// creation in its first round). So the switch
/// retries, briefly, for `wait`: the caller passes the wait its busy
/// timeout gives every other statement on the connection ([`store_wait`]
/// for a fact or queue file, the annotation wait for the intent file),
/// so one knob at zero forces this expiry too (C137); the loser's retry
/// finds the winner's WAL file and is a no-op.
pub(crate) fn ensure_wal(conn: &Connection, wait: std::time::Duration) -> rusqlite::Result<()> {
    let mode: String = conn.query_row("PRAGMA journal_mode", [], |r| r.get(0))?;
    if mode.eq_ignore_ascii_case("wal") {
        return Ok(());
    }
    let deadline = std::time::Instant::now() + wait;
    loop {
        match conn.pragma_update(None, "journal_mode", "WAL") {
            Ok(()) => return Ok(()),
            Err(rusqlite::Error::SqliteFailure(f, _))
                if f.code == rusqlite::ErrorCode::DatabaseBusy
                    && std::time::Instant::now() < deadline =>
            {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            Err(e) => return Err(e),
        }
    }
}

/// Sync a directory, so a rename or a hard link in it is durable: the one
/// function every publish in this crate ends with (the account index's
/// rename, the annotation export's link). Windows cannot open
/// a directory as a file through `std`, so there the publish goes
/// unsynced: a crash may undo it, leaving the previous file whole, never
/// a torn one.
pub(crate) fn sync_dir(dir: Option<&Path>) -> std::io::Result<()> {
    #[cfg(unix)]
    if let Some(dir) = dir {
        // A bare filename's parent is `Some("")`, which no open accepts:
        // it names the current directory.
        let dir = if dir.as_os_str().is_empty() {
            Path::new(".")
        } else {
            dir
        };
        std::fs::File::open(dir)?.sync_all()?;
    }
    #[cfg(not(unix))]
    let _ = dir;
    Ok(())
}

/// `PRAGMA wal_checkpoint(TRUNCATE)` on one connection: its row is
/// `(busy, log, checkpointed)`.
pub(crate) fn checkpoint(conn: &Connection) -> Result<Checkpoint> {
    let (busy, wal_pages, checkpointed): (i64, i64, i64) =
        conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })?;
    Ok(Checkpoint {
        busy: busy != 0,
        wal_pages,
        checkpointed,
    })
}

impl Store {
    /// C124 (a read never migrates): the store's read-only door, for a
    /// tool that presents itself as a read and is neither `acq` nor the
    /// daemon (the owner-run examples). The file is opened with SQLite's
    /// read-only flag and never created; no journal-mode switch and no
    /// pragma write is made, only the busy timeout (a connection setting:
    /// a daemon may be writing). A file at any version but this build's
    /// is refused with [`SchemaNotCurrent`] and left as it was found;
    /// migration is [`FactsWriter::open`]'s, which the daemon and the
    /// verbs' writing door use. A WAL file's `-wal` and `-shm` may be
    /// created beside it, as for any reader; the file itself is not
    /// written: the handle has no method that writes a fact, and its
    /// connection is SQLite's read-only one. What a reader derived it
    /// keeps through this door as through the other (C212): the kept file
    /// is another file, beside this one.
    pub fn open_read_only(path: &Path) -> Result<Store> {
        Ok(Store {
            conn: read_only_connection(path, FACT_SCHEMA_VERSION)?,
            path: path.to_path_buf(),
            derived: Default::default(),
        })
    }

    /// The facts' backup (C201, the history in an account's facts is state
    /// the tool keeps): a consistent snapshot of this file at `dest`,
    /// written where nothing stands, through the store's one checked copy
    /// (`backup::copy_checked`), as the intent files' export is. A
    /// read-only handle takes it: `VACUUM INTO` reads, and the daemon may
    /// be writing meanwhile. Fails if `dest`, or a `-wal` or `-shm` beside
    /// it, already exists, before anything is written.
    pub fn export(&self, dest: &Path) -> Result<()> {
        Ok(backup::copy_checked(&self.conn, dest)?)
    }

    /// The uuids of the accounts whose profile this file records, in
    /// order: a restore holds a backup's facts file to the account it is
    /// restored for.
    pub fn account_uuids(&self) -> Result<Vec<String>> {
        Ok(account_uuids_in(&self.conn)?)
    }

    /// Every name the account's recorded profiles gave it, each once, the
    /// earliest first. Each login records a profile and no response is
    /// deleted, so a name the account logged in under before a rename at
    /// GGG is still here, where the index holds only the one it has now.
    /// A name met only by a token refresh has no profile, and is not.
    pub fn profile_names(&self) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT json_extract(envelope, '$.name') AS given FROM responses
              WHERE endpoint = 'profile' AND json_type(envelope, '$.name') = 'text'
              GROUP BY given ORDER BY min(id)",
        )?;
        let names = stmt.query_map([], |r| r.get(0))?;
        Ok(names.collect::<rusqlite::Result<_>>()?)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl FactsWriter {
    /// The writing open: the file made where none stands, migrated from
    /// the released format where it is older, and refused, as found,
    /// where it is newer than this build or older than that format, and
    /// where what stands there is no file ([`file_stands`]).
    pub fn open(path: &Path) -> Result<FactsWriter> {
        // The look first, so a path whose folder cannot be made is said
        // as what it is: only where no file stands is there one to make.
        if !file_stands(path)?
            && let Some(dir) = path.parent()
        {
            std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        let conn = Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
        // A connection setting, not a file write.
        conn.busy_timeout(store_wait())?;
        Self::init(conn, path.to_path_buf())
    }

    /// A facts store in memory, made as [`FactsWriter::open`] makes a
    /// file: a test's.
    pub fn open_memory() -> Result<FactsWriter> {
        Self::init(Connection::open_in_memory()?, PathBuf::from(":memory:"))
    }

    /// The open on a connection whose busy policy the caller has set:
    /// [`FactsWriter::open`]'s timeout, or a test's busy handler, which
    /// observes the wait the migration's lock makes.
    fn init(mut conn: Connection, path: PathBuf) -> Result<FactsWriter> {
        // The version gate before any pragma that writes (as
        // `Annotations::prepare` orders it): a file stamped newer than
        // this build is refused exactly as found, where `ensure_wal`
        // below would first have rewritten a rollback-journal file's
        // header. A file at this build's version is opened with this read
        // alone: the stamp from a deferred transaction, which takes no
        // write lock, so a reader never waits behind an ingest or blocks
        // the daemon. Anything else goes on to the lock below, which
        // reads it again.
        // A stamp below the floor, or 0 beside tables (a file from before
        // versioning, or a foreign one), is refused here too, as found;
        // both facts from one snapshot, as the annotation file reads them.
        // What the file is, is the one reading's to say ([`FactsFile`]).
        let file = FactsFile::on(&mut conn)?;
        if let FactsFile::Refused(why) = file {
            return Err(why.refusal(&path));
        }
        // WAL: the daemon writes while any number of frontends read.
        ensure_wal(&conn, store_wait())?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        if file == FactsFile::Current {
            return Ok(FactsWriter::over(conn, path));
        }
        // Creation and the one migration, from the released format,
        // serialize under one immediate transaction: two processes opening
        // one file wait here, and the loser reads the winner's stamp.
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        match FactsFile::read(&tx)? {
            // A newer build's stamp, or tables with none (a foreign
            // writer), landed between the gate and the lock: refused here.
            FactsFile::Refused(why) => return Err(why.refusal(&path)),
            FactsFile::Current => {}
            // A fresh file, or one from v8 or v9.
            FactsFile::Behind(_) => migrate(&tx)?,
        }
        tx.commit()?;
        Ok(FactsWriter::over(conn, path))
    }

    /// The writer over an opened connection on the file at `path`.
    fn over(conn: Connection, path: PathBuf) -> FactsWriter {
        FactsWriter {
            store: Store {
                conn,
                path,
                derived: Default::default(),
            },
        }
    }

    /// Checkpoint the write-ahead log into the file and truncate it
    /// (`PRAGMA wal_checkpoint(TRUNCATE)`). A process that leaves by
    /// `process::exit` never closes its connection, so SQLite never runs
    /// the close-time checkpoint and the `-wal` stays beside the file with
    /// every fact since the last automatic one — which an `immutable=1`
    /// reader (`tools/census.py` at `aacd6a51`) refuses and
    /// `tools/notes-check.py` at `aacd6a51` had to read through. The daemon
    /// calls this on its way out. Best effort: a reader mid-transaction
    /// leaves pages behind, reported in the result, never an error.
    pub fn checkpoint(&self) -> Result<Checkpoint> {
        checkpoint(&self.store.conn)
    }

    /// Record one API response at time `at` (unix seconds). One transaction
    /// per response: the envelope, every lifted item, and the events the
    /// comparison with what was already known produced. A body ingest
    /// refuses as malformed rolls that transaction back whole and is then
    /// kept verbatim in `refused`, in its own transaction, so the error
    /// returned names the row holding the evidence (`MalformedBody::kept`).
    pub fn record(
        &mut self,
        endpoint: &Endpoint,
        params: &Value,
        status: u16,
        body: &Value,
        at: i64,
    ) -> Result<Ingest> {
        // IMMEDIATE, as the annotations writer does: the write lock is
        // taken before the ingest's first read, so a second writer on the
        // file waits under the busy timeout instead of failing this one's
        // upgrade from read to write.
        let tx = self
            .store
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        match Self::record_in(&tx, endpoint, params, status, body, at) {
            Ok(ingest) => {
                tx.commit()?;
                Ok(ingest)
            }
            Err(err) => {
                tx.rollback()?;
                match err.downcast::<MalformedBody>() {
                    Ok(malformed) => {
                        let reason = malformed.to_string();
                        // C145: a refusal whose evidence cannot be kept is
                        // still the refusal, never the storage error.
                        let kept = self
                            .store
                            .conn
                            .execute(
                                "INSERT INTO refused (endpoint, params, fetched_at, status, reason, body) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                                params![endpoint.name(), params.to_string(), at, status, reason, body.to_string()],
                            )
                            .map(|_| self.store.conn.last_insert_rowid());
                        Err(MalformedBody {
                            kept: kept.as_ref().ok().copied(),
                            not_kept: kept.is_err(),
                            ..malformed
                        }
                        .into())
                    }
                    Err(err) => Err(err),
                }
            }
        }
    }

    fn record_in(
        tx: &rusqlite::Transaction<'_>,
        endpoint: &Endpoint,
        params: &Value,
        status: u16,
        body: &Value,
        at: i64,
    ) -> Result<Ingest> {
        let mut ingest = Ingest::default();
        let mut envelope = body.clone();
        let mut seams: Vec<Seam> = Vec::new();
        // (realm, league, id) per tab this response listed; stamped with
        // the response id once the responses row exists, so listing
        // membership is linked to the response a snapshot cites, never to
        // the clock.
        let mut listed_tabs: Vec<(String, String, String)> = Vec::new();
        // Character ids this response listed, stamped the same way.
        let mut listed_characters: Vec<String> = Vec::new();
        // A fetched tab whose substash stubs this response is the listing
        // of: (realm, league, parent id).
        let mut relist_children_of: Option<(String, String, String)> = None;
        // `Some(n)` once this fetch turns out to be of a location a listing
        // has retired: nothing lands but the response row.
        let mut withheld: Option<usize> = None;

        match endpoint {
            Endpoint::Leagues => {
                // C145: an absent `leagues` is the documented empty list; a
                // present one that is not an array is malformed.
                let leagues = match body.as_object() {
                    Some(o) => present_array(o, "leagues", "leagues")?,
                    None => &[],
                };
                for l in leagues {
                    if let Some(id) = l.get("id").and_then(Value::as_str) {
                        tx.execute(
                            "INSERT INTO leagues (id, json, seen_at) VALUES (?1, ?2, ?3)
                             ON CONFLICT(id) DO UPDATE SET json = excluded.json, seen_at = excluded.seen_at",
                            params![id, l.to_string(), at],
                        )?;
                    }
                }
            }
            Endpoint::Profile => {
                if let Some(uuid) = body.get("uuid").and_then(Value::as_str) {
                    tx.execute(
                        "INSERT INTO account (uuid, name, json, seen_at) VALUES (?1, ?2, ?3, ?4)
                         ON CONFLICT(uuid) DO UPDATE SET name = excluded.name, json = excluded.json, seen_at = excluded.seen_at",
                        params![uuid, body.get("name").and_then(Value::as_str), body.to_string(), at],
                    )?;
                }
            }
            Endpoint::Characters { realm } => {
                // A 2xx body without a `characters` array is malformed
                // input, not an empty account: treating it as empty would
                // remove every character (C47: malformed external
                // input is a structured error). An empty array is fine.
                let Some(list) = body.get("characters").and_then(Value::as_array) else {
                    return Err(MalformedBody::new("characters", "a `characters` array").into());
                };
                for c in list {
                    // Identity-bearing entries error rather than skip: a
                    // list of id-less entries must not read as an
                    // authoritative empty and retire everyone (the error
                    // rolls the whole transaction back). `id` is the
                    // identity, `name` the address a plan renders — both
                    // documented required.
                    let Some(id) = c.get("id").and_then(Value::as_str) else {
                        return Err(MalformedBody::new(
                            "characters",
                            "an `id` on a character entry",
                        )
                        .into());
                    };
                    let Some(name) = c.get("name").and_then(Value::as_str) else {
                        return Err(MalformedBody::new(
                            "characters",
                            "a `name` on a character entry",
                        )
                        .into());
                    };
                    // The listing owns `league` (the coverage coordinate)
                    // and `listed_json`; `json` is the entry until a fetch
                    // replaces it, exactly as a tab's is.
                    tx.execute(
                        "INSERT INTO characters (id, realm, name, league, class, level, json, listed_json, listed_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7, ?8)
                         ON CONFLICT(id) DO UPDATE SET realm = excluded.realm, name = excluded.name, league = excluded.league,
                           class = excluded.class, level = excluded.level, listed_json = excluded.listed_json,
                           listed_at = excluded.listed_at,
                           fetched_at = CASE WHEN characters.removed_at IS NOT NULL THEN NULL ELSE characters.fetched_at END,
                           removed_at = NULL",
                        params![id, realm, name, c.get("league").and_then(Value::as_str), c.get("class").and_then(Value::as_str),
                                c.get("level").and_then(Value::as_i64), c.to_string(), at],
                    )?;
                    listed_characters.push(id.to_string());
                }
                // Removal happens below, keyed to this response's id and
                // scoped to this realm.
            }
            Endpoint::Character { realm, name } => {
                let Some(character) = envelope.get("character").and_then(Value::as_object) else {
                    return Err(MalformedBody::new("character", "a `character` object").into());
                };
                // The body's id keys the row — a 200 under a stale name is
                // a true fact about whoever holds that name now (C55: no
                // expected-id check); without an id there is no row to
                // file it under.
                let Some(id) = character
                    .get("id")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                else {
                    return Err(MalformedBody::new("character", "an `id` on the character").into());
                };
                // The malformed-body contract holds whatever happens next:
                // an id-less item is refused before the store decides
                // whether the body lands or is withheld.
                for key in CHARACTER_ITEM_ARRAYS {
                    check_item_ids(character.get(*key), "character", key)?;
                }
                // Membership is the listing's: at a location a listing has
                // retired, the whole body stays verbatim in the response
                // row (arrays included — nothing is split off and lost)
                // and nothing else lands: not the row, not its item facts.
                // Only a listing revives the location, and it clears the
                // row's `fetched_at` doing so, so the next plan fetches.
                let retired: Option<Option<i64>> = tx
                    .query_row(
                        "SELECT removed_at FROM characters WHERE id = ?1",
                        [&id],
                        |r| r.get(0),
                    )
                    .optional()?;
                if matches!(retired, Some(Some(_))) {
                    withheld = Some(
                        CHARACTER_ITEM_ARRAYS
                            .iter()
                            .map(|k| count_item_facts(character.get(*k)))
                            .sum(),
                    );
                } else if let Some(character) =
                    envelope.get_mut("character").and_then(Value::as_object_mut)
                {
                    let body_name = character
                        .get("name")
                        .and_then(Value::as_str)
                        .map_or_else(|| name.clone(), str::to_string);
                    let body_league = character
                        .get("league")
                        .and_then(Value::as_str)
                        .map(str::to_string);
                    let mut split = serde_json::Map::new();
                    let mut granted = serde_json::Map::new();
                    let mut arrays: Vec<(&'static str, Vec<Value>)> = Vec::new();
                    for key in CHARACTER_ITEM_ARRAYS {
                        // C145: an absent array is the documented empty.
                        // Its seam is pushed with no items, so the fetch
                        // reconciles the location as an explicit `[]`
                        // does, even when every array is absent; the
                        // envelope stays as GGG sent it (no `_split` for a
                        // key that was not there). A present non-array was
                        // refused above.
                        if !character.contains_key(*key) {
                            arrays.push((key, Vec::new()));
                        }
                        if let Some(Value::Array(items)) = character.shift_remove(*key) {
                            let n = count_granted(Some(&Value::Array(items.clone())));
                            if n > 0 {
                                granted.insert((*key).into(), json!(n));
                            }
                            // A granted skill at the top of `skills` stays
                            // in the envelope, where GGG put it; the rest
                            // of the array is lifted and counted.
                            let (kept, lifted): (Vec<Value>, Vec<Value>) =
                                items.into_iter().partition(is_granted_skill);
                            if !kept.is_empty() {
                                character.insert((*key).into(), Value::Array(kept));
                            }
                            split.insert((*key).into(), json!(lifted.len()));
                            arrays.push((key, lifted));
                        }
                    }
                    character.insert("_split".into(), Value::Object(split));
                    if !granted.is_empty() {
                        ingest.granted =
                            granted.values().filter_map(Value::as_u64).sum::<u64>() as usize;
                        character.insert("_granted".into(), Value::Object(granted));
                    }
                    // The drift tripwire: GGG adds fields most leagues, and
                    // a new item array would otherwise go un-lifted
                    // silently. Whatever item-shaped array is left is
                    // counted into the envelope and the ingest — surfaced,
                    // never a failure.
                    let unlifted: serde_json::Map<String, Value> = character
                        .iter()
                        .filter(|(key, _)| !CHARACTER_ITEM_ARRAYS.contains(&key.as_str()))
                        .filter_map(|(key, value)| {
                            let n = value
                                .as_array()
                                .filter(|a| !a.is_empty() && a.iter().all(is_item_shaped))
                                .map(Vec::len)?;
                            Some((key.clone(), json!(n)))
                        })
                        .collect();
                    if !unlifted.is_empty() {
                        ingest.unlifted =
                            unlifted.values().filter_map(Value::as_u64).sum::<u64>() as usize;
                        character.insert("_unlifted".into(), Value::Object(unlifted));
                    }
                    let c = Value::Object(character.clone());
                    // Once a listing has named this row, the listing owns
                    // the address and display fields (`name`, `league`,
                    // `class`, `level`): a fetch authorized under an old
                    // address can land after a newer listing (separate
                    // routes, concurrent sends) and must not roll the
                    // address back. The body's own say stays verbatim in
                    // `json`. A never-listed row takes the body's values
                    // on insert.
                    tx.execute(
                        "INSERT INTO characters (id, realm, name, league, class, level, json, fetched_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                         ON CONFLICT(id) DO UPDATE SET realm = excluded.realm,
                           name = CASE WHEN characters.listed_response IS NULL THEN excluded.name ELSE characters.name END,
                           class = CASE WHEN characters.listed_response IS NULL THEN excluded.class ELSE characters.class END,
                           level = CASE WHEN characters.listed_response IS NULL THEN excluded.level ELSE characters.level END,
                           json = excluded.json, fetched_at = excluded.fetched_at",
                        params![id, realm, body_name, body_league, c.get("class").and_then(Value::as_str), c.get("level").and_then(Value::as_i64), c.to_string(), at],
                    )?;
                    // The items take the row's coordinate: the
                    // listing-owned league, not the body's.
                    let row_league: Option<String> =
                        tx.query_row("SELECT league FROM characters WHERE id = ?1", [&id], |r| {
                            r.get(0)
                        })?;
                    for (key, items) in arrays {
                        seams.push(Seam {
                            realm: realm.clone(),
                            league: row_league.clone(),
                            kind: "character",
                            location_id: id.clone(),
                            container: key,
                            items,
                        });
                    }
                }
            }
            Endpoint::Stashes { realm, league } => {
                // A 2xx body without a `stashes` array is malformed input,
                // not an empty account: treating it as empty would remove
                // every listed tab and mint a false listing basis for later
                // snapshots (C47: malformed external input is a
                // structured error). An empty array is fine.
                let Some(list) = body.get("stashes").and_then(Value::as_array) else {
                    return Err(MalformedBody::new("stashes", "a `stashes` array").into());
                };
                let mut idx = 0;
                for tab in list {
                    upsert_listed_tab(
                        tx,
                        "stashes",
                        realm,
                        league,
                        tab,
                        None,
                        &mut idx,
                        at,
                        &mut listed_tabs,
                    )?;
                    let children = match tab.as_object() {
                        Some(o) => present_array(o, "children", "stashes")?,
                        None => &[],
                    };
                    for child in children {
                        let folder = tab.get("id").and_then(Value::as_str).map(str::to_string);
                        upsert_listed_tab(
                            tx,
                            "stashes",
                            realm,
                            league,
                            child,
                            folder,
                            &mut idx,
                            at,
                            &mut listed_tabs,
                        )?;
                    }
                }
                // Removal happens below, keyed to this response's id.
            }
            Endpoint::Stash {
                realm,
                league,
                id,
                sub,
            } => {
                let Some(stash) = envelope.get("stash").and_then(Value::as_object) else {
                    return Err(MalformedBody::new("stash", "a `stash` object").into());
                };
                let location = sub.clone().unwrap_or_else(|| id.clone());
                // The malformed-body contract holds whatever happens next:
                // an id-less item or substash stub is refused before the
                // store decides whether the body lands or is withheld.
                check_item_ids(stash.get("items"), "stash", "items")?;
                // C145: the body's own id is the tab the params name — a
                // body filed under another tab's location would retire
                // that tab's items. An absent id is not checked.
                match stash.get("id") {
                    None => {}
                    Some(Value::String(own)) if *own == location => {}
                    Some(_) => {
                        return Err(MalformedBody::new(
                            "stash",
                            "a `stash.id` naming the tab the request named",
                        )
                        .into());
                    }
                }
                for child in present_array(stash, "children", "stash")? {
                    if child.get("id").and_then(Value::as_str).is_none() {
                        return Err(
                            MalformedBody::new("stash", "an `id` on a listed tab entry").into()
                        );
                    }
                }
                // A tab a listing retired — or a substash whose parent is —
                // is not a live location: membership is the listing's (the
                // parent's fetch, for a substash). The body stays verbatim
                // in the response row and nothing else lands: not the row,
                // not its item facts, and for a retired parent not its
                // substash stubs either, which would rewrite the orphan
                // report the retirement left for the planner.
                let retired_row = |tab: &str| -> Result<bool> {
                    Ok(tx
                        .query_row(
                            "SELECT removed_at IS NOT NULL FROM tabs WHERE realm = ?1 AND league = ?2 AND id = ?3",
                            params![realm, league, tab],
                            |r| r.get::<_, bool>(0),
                        )
                        .optional()?
                        .unwrap_or(false))
                };
                let retired = retired_row(&location)? || (sub.is_some() && retired_row(id)?);
                if retired {
                    withheld = Some(count_item_facts(stash.get("items")));
                } else if let Some(stash) = envelope.get_mut("stash").and_then(Value::as_object_mut)
                {
                    let items = match stash.shift_remove("items") {
                        Some(Value::Array(items)) => items,
                        _ => Vec::new(),
                    };
                    stash.insert("_split".into(), json!({ "items": items.len() }));
                    // Substash stubs of a map/unique tab: each becomes a tab
                    // row whose parent is this tab. The fetched tab's own
                    // row too.
                    let children = match stash.shift_remove("children") {
                        Some(Value::Array(c)) => c,
                        _ => Vec::new(),
                    };
                    let mut idx = 0;
                    for child in &children {
                        upsert_listed_tab(
                            tx,
                            "stash",
                            realm,
                            league,
                            child,
                            Some(id.clone()),
                            &mut idx,
                            at,
                            &mut listed_tabs,
                        )?;
                    }
                    let fetched = Value::Object(stash.clone());
                    // A fetch never revives a tab (only a listing — or, for
                    // a substash, its parent's fetch — owns membership).
                    // C54: once a listing has named the row (`listed_at`;
                    // a substash's listing is its parent's fetch), the
                    // listing owns its `name` and `type` too, so a fetch
                    // that lands after a newer listing cannot roll them
                    // back; the body's own say stays verbatim in `json`.
                    // A row no listing has named takes the body's values.
                    tx.execute(
                        "INSERT INTO tabs (realm, league, id, parent, name, type, json, fetched_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                         ON CONFLICT(realm, league, id) DO UPDATE SET
                           name = CASE WHEN tabs.listed_at IS NULL THEN excluded.name ELSE tabs.name END,
                           type = CASE WHEN tabs.listed_at IS NULL THEN excluded.type ELSE tabs.type END,
                           json = excluded.json, fetched_at = excluded.fetched_at,
                           parent = COALESCE(excluded.parent, tabs.parent)",
                        params![realm, league, location, sub.as_ref().map(|_| id.clone()),
                                fetched.get("name").and_then(Value::as_str), fetched.get("type").and_then(Value::as_str),
                                fetched.to_string(), at],
                    )?;
                    seams.push(Seam {
                        realm: realm.clone(),
                        league: Some(league.clone()),
                        kind: "stash",
                        location_id: location,
                        container: "items",
                        items,
                    });
                    // A tab's own fetch is the listing of its substashes:
                    // the stubs it carries are stamped above, and the ones
                    // it no longer carries are retired below, once this
                    // response has its id.
                    if sub.is_none() {
                        relist_children_of = Some((realm.clone(), league.clone(), id.clone()));
                    }
                }
            }
        }

        let item_count: usize = seams.iter().map(|s| s.items.len()).sum();
        tx.execute(
            "INSERT INTO responses (endpoint, params, fetched_at, status, envelope, item_count, withheld) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![endpoint.name(), endpoint.identified(params).to_string(), at, status, envelope.to_string(), item_count as i64, withheld.map(|n| n as i64)],
        )?;
        let response_id = tx.last_insert_rowid();
        ingest.withheld = withheld;
        ingest.response_id = response_id;

        // Listing membership is per response, never per second: stamp the
        // tabs this response listed, then retire the rest. Two listings
        // recorded within one clock second still retire dropped tabs,
        // and a snapshot's tab set can be checked against the basis it
        // cites (`TabSnapshot::listed_response`).
        for (tab_realm, tab_league, tab_id) in &listed_tabs {
            tx.execute(
                "UPDATE tabs SET listed_response = ?4 WHERE realm = ?1 AND league = ?2 AND id = ?3",
                params![tab_realm, tab_league, tab_id, response_id],
            )?;
        }
        for id in &listed_characters {
            tx.execute(
                "UPDATE characters SET listed_response = ?2 WHERE id = ?1",
                params![id, response_id],
            )?;
        }
        // Locations this response retired (a character or tab the listing
        // no longer names): their items go with them — the location
        // vanishing is the strongest "no longer had it" — through the
        // same per-location removal below.
        let mut retired_locations: Vec<Location> = Vec::new();
        if let Endpoint::Characters { realm } = endpoint {
            // A character this listing did not stamp is gone (deleted).
            // Realm-scoped: whether a list spans realms is undocumented,
            // so a realm-R listing retires only realm-R rows — under-
            // retires if lists span realms, never over-retires (C60).
            let mut stmt = tx.prepare(
                "UPDATE characters SET removed_at = ?2 WHERE realm = ?1 AND removed_at IS NULL
                   AND (listed_response IS NULL OR listed_response <> ?3)
                 RETURNING id",
            )?;
            let ids = stmt.query_map(params![realm, at, response_id], |r| r.get::<_, String>(0))?;
            for id in ids {
                retired_locations.push(Location::character(realm, id?));
            }
        }
        if let Endpoint::Stashes { realm, league } = endpoint {
            // Not stamped by this listing → removed (top-level and folder
            // children; substashes are only known from fetches and keep
            // their own row). A listing is one (realm, league)'s.
            let mut stmt = tx.prepare(
                "UPDATE tabs SET removed_at = ?3 WHERE realm = ?1 AND league = ?2 AND removed_at IS NULL
                   AND (listed_response IS NULL OR listed_response <> ?4)
                   AND (parent IS NULL OR parent IN (SELECT id FROM tabs t2 WHERE t2.realm = ?1 AND t2.league = ?2 AND t2.type = ?5))
                 RETURNING id",
            )?;
            let ids = stmt.query_map(
                params![realm, league, at, response_id, FOLDER_TAB_TYPE],
                |r| r.get::<_, String>(0),
            )?;
            let retired: Vec<String> = ids.collect::<Result<_, _>>()?;
            // A retired parent's substashes keep their rows (the planner
            // reports them as orphaned rather than guessing a path) but
            // their items are not live inventory any more.
            let mut stmt = tx.prepare(
                "SELECT id FROM tabs WHERE realm = ?1 AND league = ?2 AND removed_at IS NULL AND parent = ?3",
            )?;
            let mut orphaned = Vec::new();
            for parent in &retired {
                let ids =
                    stmt.query_map(params![realm, league, parent], |r| r.get::<_, String>(0))?;
                for id in ids {
                    orphaned.push(id?);
                }
                // Their facts go with the parent's, so their freshness
                // does too: when the parent returns, its refetch re-lists
                // them and the plan fetches each again (a "fresh" empty
                // substash would otherwise wait out the window).
                tx.execute(
                    "UPDATE tabs SET fetched_at = NULL WHERE realm = ?1 AND league = ?2 AND removed_at IS NULL AND parent = ?3",
                    params![realm, league, parent],
                )?;
            }
            for id in retired.into_iter().chain(orphaned) {
                retired_locations.push(Location::stash(realm, league, id));
            }
        }
        if let Some((realm, league, parent)) = &relist_children_of {
            // The parent's fetch is its substashes' listing: a stub it no
            // longer carries is retired, with its items.
            let mut stmt = tx.prepare(
                "UPDATE tabs SET removed_at = ?3 WHERE realm = ?1 AND league = ?2 AND parent = ?4 AND removed_at IS NULL
                   AND (listed_response IS NULL OR listed_response <> ?5)
                 RETURNING id",
            )?;
            let ids = stmt.query_map(params![realm, league, at, parent, response_id], |r| {
                r.get::<_, String>(0)
            })?;
            for id in ids {
                retired_locations.push(Location::stash(realm, league, id?));
            }
        }

        // Every seam of one response is one location; a character's
        // arrays share `character/<id>`, so removal runs once per location.
        // Membership is per response: an item this response did not stamp
        // at a location it fetched — or at a location it retired — is
        // removed, whatever the clock says (two fetches in one second are
        // two responses). A location is its full coordinate: realm and,
        // for a stash, league — the same tab id under two realms is two
        // locations.
        let mut locations: Vec<Location> = retired_locations;
        for Seam {
            realm,
            league,
            kind,
            location_id,
            container,
            items,
        } in seams
        {
            for item in items {
                ingest_item(
                    tx,
                    &mut ingest,
                    response_id,
                    at,
                    &realm,
                    league.as_deref(),
                    container,
                    kind,
                    &location_id,
                    None,
                    item,
                )?;
            }
            let location = Location {
                realm,
                league: (kind == "stash").then(|| league.clone()).flatten(),
                kind,
                id: location_id,
            };
            if !locations.contains(&location) {
                locations.push(location);
            }
        }
        for location in locations {
            // The ids come from the update itself, never from a timestamp
            // match: another response in the same second retiring other
            // items at this location must not be attributed here.
            let mut stmt = tx.prepare(
                "UPDATE items SET removed_at = ?5 WHERE realm = ?1 AND location_kind = ?2 AND location_id = ?3
                   AND (?4 IS NULL OR league = ?4)
                   AND removed_at IS NULL AND (seen_response IS NULL OR seen_response <> ?6)
                 RETURNING id",
            )?;
            let ids = stmt.query_map(
                params![
                    location.realm,
                    location.kind,
                    location.id,
                    location.league,
                    at,
                    response_id
                ],
                |r| r.get::<_, String>(0),
            )?;
            let removed: Vec<String> = ids.collect::<Result<_, _>>()?;
            let from = location.address();
            for id in &removed {
                tx.execute(
                    "INSERT INTO item_events (response_id, at, item_id, kind, from_location) VALUES (?1, ?2, ?3, 'removed', ?4)",
                    params![response_id, at, id, from],
                )?;
            }
            ingest.removed += removed.len();
        }
        // Every row this response wrote or whose body it changed is unmade
        // (`snapshot::BodyFields`), and every location whose rows or place
        // it moved has had its digest nulled by the triggers: the notes
        // are made first, since making one nulls its location's digest,
        // then the digests are settled, before the commit.
        snapshot::BodyFields::fill(tx)?;
        digest::settle(tx)?;
        Ok(ingest)
    }

    /// Re-extract the item columns from each item row's own `json`: the
    /// nine (`name`, `type_line`, `base_type`, `rarity`, `stack_size`,
    /// `x`, `y`, `w`, `h`), and the note's four, unmade on every row and
    /// made again by the one fill (`snapshot::BodyFields`): the repair for
    /// a wrong extraction, never a refetch. A tab's or a
    /// character's columns are not re-extracted (issue #393). Every
    /// location's digest is recomputed before the commit. It writes no
    /// response, so the revision does not advance; none of these columns
    /// is one the search read hands over (`corpus.rs`), though a digest
    /// over a column it re-extracted differently moves.
    pub fn rebuild(&mut self) -> Result<usize> {
        // IMMEDIATE, as `record`: it reads every row before it writes.
        let tx = self
            .store
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let rows: Vec<(String, String)> = {
            let mut stmt = tx.prepare("SELECT id, json FROM items")?;
            let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
            rows.collect::<Result<_, _>>()?
        };
        let n = rows.len();
        for (id, json) in rows {
            let v: Value = serde_json::from_str(&json)?;
            let c = Columns::of(&v);
            tx.execute(
                "UPDATE items SET name = ?2, type_line = ?3, base_type = ?4, rarity = ?5, stack_size = ?6, x = ?7, y = ?8, w = ?9, h = ?10 WHERE id = ?1",
                params![id, c.name, c.type_line, c.base_type, c.rarity, c.stack_size, c.x, c.y, c.w, c.h],
            )?;
        }
        tx.execute_batch(
            "UPDATE items SET note = NULL, note_unread = NULL, inventory_id = NULL, inventory_id_unread = NULL;",
        )?;
        snapshot::BodyFields::fill(&tx)?;
        tx.execute_batch(
            "UPDATE tabs SET items_digest = NULL; UPDATE characters SET items_digest = NULL;",
        )?;
        digest::settle(&tx)?;
        tx.commit()?;
        // what readers kept was derived from what this re-extracted
        // (`derived.rs`): dropped, and derived again by whoever next
        // reads; or the rebuild says that it could not, since dropping
        // them is what a person runs it for
        self.dropped().map_err(|e| {
            e.context(format!(
                "the columns of {n} items were re-extracted, but what searches kept of the items \
                 could not be dropped"
            ))
        })?;
        Ok(n)
    }
}

impl Store {
    // ---- the read side (frontends) ---------------------------------------

    /// How many bodies `record` refused as malformed: every one on
    /// record, the whole a bounded `refused_list` reads part of.
    pub fn refused_total(&self) -> Result<usize> {
        let n: i64 = self
            .conn
            .query_row("SELECT count(*) FROM refused", [], |r| r.get(0))?;
        Ok(usize::try_from(n).unwrap_or(0))
    }

    /// Bodies `record` refused as malformed, newest first, without their
    /// bodies (`Refused::body` is `None`); `refused` reads one with it.
    pub fn refused_list(&self, limit: usize) -> Result<Vec<Refused>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, endpoint, params, fetched_at, status, reason FROM refused ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map([sql_limit(limit)], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, u16>(4)?,
                r.get::<_, String>(5)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, endpoint, params, fetched_at, status, reason) = row?;
            out.push(Refused {
                id,
                endpoint,
                params: serde_json::from_str(&params)
                    .with_context(|| format!("refused row {id}: malformed stored params"))?,
                fetched_at,
                fetched_at_age: None,
                status,
                reason,
                body: None,
            });
        }
        Ok(out)
    }

    /// One refused body, verbatim, by its `refused` row id.
    pub fn refused(&self, id: i64) -> Result<Option<Refused>> {
        let row = self
            .conn
            .query_row(
                "SELECT endpoint, params, fetched_at, status, reason, body FROM refused WHERE id = ?1",
                [id],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, u16>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, String>(5)?,
                    ))
                },
            )
            .optional()?;
        let Some((endpoint, params, fetched_at, status, reason, body)) = row else {
            return Ok(None);
        };
        Ok(Some(Refused {
            id,
            endpoint,
            params: serde_json::from_str(&params)
                .with_context(|| format!("refused row {id}: malformed stored params"))?,
            fetched_at,
            fetched_at_age: None,
            status,
            reason,
            body: Some(
                serde_json::from_str(&body)
                    .with_context(|| format!("refused row {id}: malformed stored body"))?,
            ),
        }))
    }

    /// The account's league list as last fetched (C126): see
    /// [`LeagueList`].
    pub fn league_list(&self) -> Result<Option<LeagueList>> {
        league_list_in(&self.conn)
    }

    /// What names the leagues of `realms` ([`LeagueListings`]), read in
    /// one transaction.
    pub fn league_listings(&self, realms: &[&str]) -> Result<LeagueListings> {
        let tx = self.conn.unchecked_transaction()?;
        let listings = league_listings_in(&tx, realms)?;
        tx.finish()?;
        Ok(listings)
    }

    /// What the store holds of each league of `realm`: its live tabs and
    /// live characters, one row per league with either, the realm's
    /// characters with no league under `None`, last; the leagues in name
    /// order. One query; neutral (C39), the caller adds the policy and
    /// bounds the list (C53).
    pub fn leagues_held(&self, realm: &str) -> Result<Vec<LeagueHeld>> {
        leagues_held_in(&self.conn, realm)
    }

    /// The leagues a thing of `realm` is read in: its own, or for a
    /// character the listing gave none, and what it wears, each league
    /// the realm holds, since the pricing snapshot of every league
    /// carries it ([`Store::pricing_snapshot`]); none in a realm that
    /// holds no league.
    pub fn leagues_read(&self, realm: &str, league: Option<&str>) -> Result<Vec<String>> {
        Ok(match league {
            Some(league) => vec![league.to_string()],
            None => self
                .leagues_held(realm)?
                .into_iter()
                .filter_map(|held| held.league)
                .collect(),
        })
    }

    /// The store's status: every count, the facts block and the refused
    /// bodies' newest, read in one read transaction at one answer time,
    /// so a write committed between two of its reads never makes it
    /// disagree with itself.
    pub fn status(&self) -> Result<Status> {
        let now = now();
        let tx = self.conn.unchecked_transaction()?;
        let count = |sql: &str| -> Result<i64> { Ok(tx.query_row(sql, [], |r| r.get(0))?) };
        // The stored unread counts, split by whether this build lifts
        // their key: the item arrays' list is the one source.
        let (mut unlifted_items, mut next_fetch_items) = (0, 0);
        {
            let mut stmt = tx.prepare(
                "SELECT j.key, j.value FROM characters c, json_each(json_extract(c.json, '$._unlifted')) j
                  WHERE c.removed_at IS NULL",
            )?;
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                let (key, n): (String, i64) = (row.get(0)?, row.get(1)?);
                if CHARACTER_ITEM_ARRAYS.contains(&key.as_str()) {
                    next_fetch_items += n;
                } else {
                    unlifted_items += n;
                }
            }
        }
        let history = history_in(&tx)?;
        let status = Status {
            path: self.path.display().to_string(),
            bytes: std::fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0),
            responses: count("SELECT count(*) FROM responses")?,
            leagues: count("SELECT count(*) FROM leagues")?,
            league_list: if count(
                "SELECT count(*) FROM responses WHERE endpoint = 'leagues' AND status BETWEEN 200 AND 299",
            )? == 0
            {
                "never fetched".to_string()
            } else {
                "fetched".to_string()
            },
            league_list_latest: {
                let latest = league_list_in(&tx)?;
                LeagueListLatest {
                    count: latest.as_ref().map(|l| l.ids.len()),
                    fetched_at: latest.as_ref().map(|l| l.fetched_at),
                    fetched_at_age: age::ago(now, latest.map(|l| l.fetched_at)),
                }
            },
            characters: count("SELECT count(*) FROM characters WHERE removed_at IS NULL")?,
            tabs: count(&format!("SELECT count(*) FROM tabs t WHERE {TAB_GONE} IS NULL"))?,
            items: history.items,
            items_removed: history.items_removed,
            events: history.events,
            withheld_responses: count("SELECT count(*) FROM responses WHERE withheld IS NOT NULL")?,
            withheld_items: count("SELECT COALESCE(SUM(withheld), 0) FROM responses")?,
            refused_bodies: count("SELECT count(*) FROM refused")?,
            refused_latest_at: tx.query_row("SELECT MAX(fetched_at) FROM refused", [], |r| {
                r.get(0)
            })?,
            refused_latest_at_age: None,
            granted_skills: count(
                "SELECT COALESCE(SUM(value), 0) FROM characters c, json_each(json_extract(c.json, '$._granted'))
                  WHERE c.removed_at IS NULL",
            )?,
            unlifted_items,
            next_fetch_items,
            last_event: count("SELECT COALESCE(MAX(id), 0) FROM item_events")?,
            facts: corpus::coverage_in(&tx, None, None, false, now)?,
        };
        tx.finish()?;
        Ok(status.aged(now))
    }

    /// Tabs of a league in listing order (folder children after their
    /// folder, substashes after their tab), removed ones excluded.
    /// Characters known to the store (deleted ones excluded), with live item
    /// counts. `league` restricts to one league; the list endpoint spans all.
    pub fn characters(
        &self,
        realm: Option<&str>,
        league: Option<&str>,
    ) -> Result<Vec<CharacterRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT c.id, c.name, c.realm, c.league, c.class, c.level, c.listed_at, c.fetched_at,
                    (SELECT count(*) FROM items i WHERE i.realm = c.realm AND i.location_kind = 'character' AND i.location_id = c.id AND i.removed_at IS NULL),
                    CASE WHEN c.fetched_at IS NULL OR json_type(c.json, '$._split') IS NULL THEN NULL
                         ELSE (SELECT COALESCE(SUM(value), 0) FROM json_each(json_extract(c.json, '$._split'))) END
               FROM characters c
              WHERE c.removed_at IS NULL AND (?1 IS NULL OR c.realm = ?1) AND (?2 IS NULL OR c.league = ?2)
              ORDER BY c.realm, c.league, c.level DESC, c.name",
        )?;
        let rows = stmt.query_map([realm, league], |r| {
            Ok(CharacterRow {
                id: r.get(0)?,
                name: r.get(1)?,
                realm: r.get(2)?,
                league: r.get(3)?,
                class: r.get(4)?,
                level: r.get(5)?,
                listed_at: r.get(6)?,
                listed_at_age: None,
                fetched_at: r.get(7)?,
                fetched_at_age: None,
                item_count: r.get(8)?,
                fetched_items: r.get(9)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn tabs(&self, realm: &str, league: &str) -> Result<Vec<TabRow>> {
        tabs_in(&self.conn, realm, league)
    }

    /// One item by id, removed or not.
    pub fn item(&self, id: &str) -> Result<Option<ItemRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, league, location_kind, location_id, socketed_in, COALESCE(name, ''), COALESCE(type_line, ''),
                    COALESCE(base_type, ''), rarity, stack_size, first_seen, last_seen, removed_at, json, realm, container FROM items WHERE id = ?1",
        )?;
        Ok(stmt
            .query_row([id], |r| {
                let json: String = r.get(13)?;
                Ok(ItemRow {
                    id: r.get(0)?,
                    realm: r.get(14)?,
                    league: r.get(1)?,
                    location_kind: r.get(2)?,
                    location_id: r.get(3)?,
                    container: r.get(15)?,
                    socketed_in: r.get(4)?,
                    name: r.get(5)?,
                    type_line: r.get(6)?,
                    base_type: r.get(7)?,
                    rarity: r.get(8)?,
                    stack_size: r.get(9)?,
                    first_seen: r.get(10)?,
                    last_seen: r.get(11)?,
                    removed_at: r.get(12)?,
                    json: serde_json::from_str(&json).unwrap_or(Value::Null),
                })
            })
            .optional()?)
    }

    /// Whether the facts hold this address in any league, removed or not.
    /// The question `acq price set` asks at write time: intent is never
    /// gated by facts (C64) — a price on a tab the policy has not fetched
    /// yet is legitimate — so a target the facts do not know is noted,
    /// never refused.
    pub fn holds(&self, address: &FactAddress<'_>) -> Result<bool> {
        let (sql, params): (String, Vec<&str>) = match address {
            FactAddress::Item { id } => ("SELECT 1 FROM items WHERE id = ?1".into(), vec![id]),
            FactAddress::Character { id } => {
                ("SELECT 1 FROM characters WHERE id = ?1".into(), vec![id])
            }
            FactAddress::Tab { .. } | FactAddress::Substash { .. } => {
                let Some((filter, params)) = container_rows(address) else {
                    return Ok(Default::default());
                };
                (format!("SELECT 1 FROM tabs t WHERE {filter}"), params)
            }
        };
        let mut stmt = self.conn.prepare(&sql)?;
        Ok(stmt.exists(rusqlite::params_from_iter(params))?)
    }

    /// The realms and leagues in which the facts hold this address live,
    /// sorted, as `(realm, league)`: [`Store::leagues_of`] with the realm
    /// each is in, since an item's or a character's address names none,
    /// and a character the listing gave no league (or an item it wears)
    /// kept in its realm with no league, never dropped. What a refusal for
    /// a target one scope does not hold names as the scopes that do (its
    /// offers run there).
    pub fn places_of(&self, address: &FactAddress<'_>) -> Result<Vec<(String, Option<String>)>> {
        let (sql, params): (String, Vec<&str>) = match address {
            FactAddress::Item { id } => (
                "SELECT DISTINCT i.realm, COALESCE(i.league, c.league)
                   FROM items i LEFT JOIN characters c
                     ON i.location_kind = 'character' AND c.realm = i.realm AND c.id = i.location_id
                  WHERE i.id = ?1 AND i.removed_at IS NULL"
                    .into(),
                vec![id],
            ),
            FactAddress::Character { id } => (
                "SELECT realm, league FROM characters WHERE id = ?1 AND removed_at IS NULL".into(),
                vec![id],
            ),
            // The same reading of a tab and a substash as `holds`.
            FactAddress::Tab { .. } | FactAddress::Substash { .. } => {
                let Some((filter, params)) = container_rows(address) else {
                    return Ok(Default::default());
                };
                (
                    format!(
                        "SELECT DISTINCT t.realm, t.league FROM tabs t WHERE {filter} AND t.removed_at IS NULL"
                    ),
                    params,
                )
            }
        };
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(params), |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))
        })?;
        let mut places: Vec<(String, Option<String>)> =
            rows.collect::<rusqlite::Result<Vec<_>>>()?;
        places.sort();
        places.dedup();
        Ok(places)
    }

    /// The leagues in which the facts hold this address live, sorted:
    /// one for nearly every address, none for one the facts do not know
    /// or know only as removed, and none for a character the listing
    /// gave no league. What lets a reader of one league's listing state
    /// say a price row belongs to another league rather than to nothing,
    /// and lets `acq price show` find its target's league unasked.
    pub fn leagues_of(&self, address: &FactAddress<'_>) -> Result<Vec<String>> {
        let (sql, params): (String, Vec<&str>) = match address {
            FactAddress::Item { id } => (
                "SELECT DISTINCT COALESCE(i.league, c.league)
                   FROM items i LEFT JOIN characters c
                     ON i.location_kind = 'character' AND c.realm = i.realm AND c.id = i.location_id
                  WHERE i.id = ?1 AND i.removed_at IS NULL"
                    .into(),
                vec![id],
            ),
            FactAddress::Character { id } => (
                "SELECT league FROM characters WHERE id = ?1 AND removed_at IS NULL".into(),
                vec![id],
            ),
            // The same reading of a tab and a substash as `holds`.
            FactAddress::Tab { .. } | FactAddress::Substash { .. } => {
                let Some((filter, params)) = container_rows(address) else {
                    return Ok(Default::default());
                };
                (
                    format!(
                        "SELECT DISTINCT t.league FROM tabs t WHERE {filter} AND t.removed_at IS NULL"
                    ),
                    params,
                )
            }
        };
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(params), |r| {
            r.get::<_, Option<String>>(0)
        })?;
        let mut leagues: Vec<String> = rows
            .collect::<rusqlite::Result<Vec<_>>>()?
            .into_iter()
            .flatten()
            .collect();
        leagues.sort();
        leagues.dedup();
        Ok(leagues)
    }

    /// Item events since `since` (unix seconds), newest first, so a
    /// bounded read is the recent ones (oldest first, a request for the
    /// recent events would get the oldest).
    pub fn events_since(&self, since: i64, limit: usize) -> Result<Vec<EventRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT e.at, e.item_id, e.kind, e.from_location, e.to_location, i.name, i.type_line
               FROM item_events e LEFT JOIN items i ON i.id = e.item_id
              WHERE e.at >= ?1 ORDER BY e.at DESC, e.id DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![since, sql_limit(limit)], |r| {
            Ok(EventRow {
                at: r.get(0)?,
                at_age: None,
                item_id: r.get(1)?,
                kind: r.get(2)?,
                from_location: r.get(3)?,
                to_location: r.get(4)?,
                name: r.get(5)?,
                type_line: r.get(6)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Item events committed after the event `id` (a [`Status::last_event`]
    /// watermark), oldest first, at most `limit`: what landed since a
    /// status was taken, the same second's earlier events excluded, which
    /// a read by `at` cannot tell apart.
    pub fn events_after(&self, id: i64, limit: usize) -> Result<Vec<EventRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT e.at, e.item_id, e.kind, e.from_location, e.to_location, i.name, i.type_line
               FROM item_events e LEFT JOIN items i ON i.id = e.item_id
              WHERE e.id > ?1 ORDER BY e.id LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![id, sql_limit(limit)], |r| {
            Ok(EventRow {
                at: r.get(0)?,
                at_age: None,
                item_id: r.get(1)?,
                kind: r.get(2)?,
                from_location: r.get(3)?,
                to_location: r.get(4)?,
                name: r.get(5)?,
                type_line: r.get(6)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Item annotations whose item this fact store no longer has live
    /// (removed, or never seen). No fact-side event ever deletes intent
    /// (C35): this is how kept-but-detached intent stays visible so
    /// a frontend can surface it instead of it silently rotting. The
    /// answer is the list's shape (C151): the readable orphans, and
    /// beside them each orphan this build cannot read, named — never
    /// dropped for being unreadable.
    pub fn orphaned_item_annotations(&self, annotations: &Annotations) -> Result<AnnotationList> {
        let listed = annotations.list(Some("item"), None)?;
        let mut orphaned = AnnotationList::default();
        let attached = |key: &str| -> Result<bool> {
            let live: Option<Option<i64>> = self
                .conn
                .query_row("SELECT removed_at FROM items WHERE id = ?1", [key], |r| {
                    r.get(0)
                })
                .optional()?;
            // the item is live, so the annotation is attached
            Ok(matches!(live, Some(None)))
        };
        for row in listed.rows {
            if !attached(&row.key)? {
                orphaned.rows.push(row);
            }
        }
        for row in listed.unreadable {
            if !attached(&row.key)? {
                orphaned.unreadable.push(row);
            }
        }
        Ok(orphaned)
    }
}

/// The uuids of the accounts whose profile the file on `conn` records,
/// in order: [`Store::account_uuids`], and a backup's copy's
/// ([`backup::FactsCopy`]).
fn account_uuids_in(conn: &Connection) -> rusqlite::Result<Vec<String>> {
    let mut stmt = conn.prepare("SELECT uuid FROM account ORDER BY uuid")?;
    stmt.query_map([], |r| r.get(0))?.collect()
}

/// What the file on `conn` holds of its history, in one read: the
/// counts [`Store::status`] reports and a backup's copy's
/// ([`backup::FactsCopy::history`]).
fn history_in(conn: &Connection) -> rusqlite::Result<backup::FactsHistory> {
    conn.query_row(
        "SELECT (SELECT count(*) FROM items WHERE removed_at IS NULL),
                (SELECT count(*) FROM items WHERE removed_at IS NOT NULL),
                (SELECT count(*) FROM item_events)",
        [],
        |r| {
            Ok(backup::FactsHistory {
                items: r.get(0)?,
                items_removed: r.get(1)?,
                events: r.get(2)?,
            })
        },
    )
}

/// [`Store::open_read_only`]'s connection, for a file stamped from
/// `oldest` to this build's version: the read-only door, and the
/// restore's door onto a backup's facts file
/// ([`backup::FactsCopy`]), which takes every version the writing
/// door migrates. Any other stamp is refused as the door refuses it,
/// and the file is left as found.
fn read_only_connection(path: &Path, oldest: i64) -> Result<Connection> {
    let Some((file, conn)) = FactsFile::looked_at(path)? else {
        anyhow::bail!(
            "no store file at {}: a read-only open never creates one",
            path.display()
        );
    };
    let found = match file {
        FactsFile::Current => return Ok(conn),
        FactsFile::Behind(Behind::Older { found }) if oldest <= found => return Ok(conn),
        // A file with content and no stamp is the writing door's refusal
        // too, with the same remedy; an empty one is no store at all.
        FactsFile::Refused(why @ Unwritable::Unstamped) => return Err(why.refusal(path)),
        FactsFile::Behind(Behind::Absent | Behind::Empty) => 0,
        FactsFile::Behind(Behind::Older { found })
        | FactsFile::Refused(Unwritable::BelowFloor { found } | Unwritable::Newer { found }) => {
            found
        }
    };
    Err(anyhow::Error::new(SchemaNotCurrent {
        file: "the facts file",
        found,
        supported: FACT_SCHEMA_VERSION,
        remedy: match found < FACT_SCHEMA_FLOOR {
            true => FACTS_BELOW_FLOOR_REMEDY,
            false => MIGRATE_REMEDY,
        },
    })
    .context(format!("{} was not opened", path.display())))
}

/// One item array of a response and where its items live: the realm and
/// league the request was made under, the location (`kind`, `id`) the
/// items are filed at, and the array they came from. A character's arrays
/// are several seams at one location.
struct Seam {
    realm: String,
    league: Option<String>,
    kind: &'static str,
    location_id: String,
    container: &'static str,
    items: Vec<Value>,
}

/// Where items are filed, as a full coordinate: realm, the league for a
/// stash (a tab is `(realm, league, id)`; a character's league is a
/// property the listing owns, never part of where it is), the kind, and
/// the id.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Location {
    realm: String,
    league: Option<String>,
    kind: &'static str,
    id: String,
}

/// An address the facts may hold, league-less — the store's identity as
/// intent names it (C54, C58; the plan crate's `PriceTarget` mirrors it):
/// an item or a character by id, a tab by `(realm, id)`, a substash by
/// `(realm, parent, id)`. Asked of [`Store::holds`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactAddress<'a> {
    Item {
        id: &'a str,
    },
    Character {
        id: &'a str,
    },
    Tab {
        realm: &'a str,
        id: &'a str,
    },
    Substash {
        realm: &'a str,
        parent: &'a str,
        id: &'a str,
    },
}

impl Location {
    /// The address events carry: `stash/<realm>/<league>/<id>` or
    /// `character/<realm>/<id>` — the full coordinate, so a move across
    /// realms is recoverable from the event alone.
    fn address(&self) -> String {
        address(self.kind, &self.realm, self.league.as_deref(), &self.id)
    }

    fn character(realm: &str, id: String) -> Location {
        Location {
            realm: realm.into(),
            league: None,
            kind: "character",
            id,
        }
    }

    fn stash(realm: &str, league: &str, id: String) -> Location {
        Location {
            realm: realm.into(),
            league: Some(league.into()),
            kind: "stash",
            id,
        }
    }
}

fn address(kind: &str, realm: &str, league: Option<&str>, id: &str) -> String {
    match (kind, league) {
        ("stash", Some(league)) => format!("{kind}/{realm}/{league}/{id}"),
        _ => format!("{kind}/{realm}/{id}"),
    }
}

/// What the store already knew about an item, for the comparison.
struct Previous {
    realm: String,
    league: Option<String>,
    kind: String,
    location_id: String,
    json: String,
    removed_at: Option<i64>,
    container: Option<String>,
}

/// The identity check ingest applies to every item, run up front so it
/// holds for a withheld body too: an id-less item anywhere in `array`
/// (socketed gems included) is malformed, and nothing is written. The
/// error names the position, so a refused body can be read at the spot.
/// The one id-less shape that is not malformed is an **item-granted
/// skill** (`is_granted_skill`): it may sit socketed in any item, or at
/// the top of `skills` (where GGG repeats it), and whatever is socketed
/// into it is part of it — the subtree is skipped whole.
fn check_item_ids(
    items: Option<&Value>,
    endpoint: &'static str,
    array: &'static str,
) -> Result<()> {
    let items = match items {
        None => return Ok(()),
        Some(Value::Array(items)) => items,
        // C145: present and not an array is malformed, never empty.
        Some(_) => return Err(MalformedBody::new(endpoint, array_missing(array)).into()),
    };
    for (index, item) in items.iter().enumerate() {
        let at = ItemAt {
            array,
            index,
            socketed: None,
        };
        if id_less(item) {
            if array == "skills" && is_granted_skill(item) {
                continue;
            }
            return Err(MalformedBody {
                at: Some(at),
                ..MalformedBody::new(endpoint, "an `id` on an item")
            }
            .into());
        }
        check_socketed_ids(item, endpoint, at)?;
    }
    Ok(())
}

/// C145: the id check recurses as the ingest does — every gem `ingest_item`
/// lifts out of a `socketedItems`, at any depth, needs its id, and a
/// `socketedItems` present as anything but an array is malformed. A
/// granted skill is not lifted (`is_granted_skill`), so neither it nor its
/// subtree is checked. The position names the top-level item and the
/// first-level gem the fault is under.
fn check_socketed_ids(item: &Value, endpoint: &'static str, at: ItemAt) -> Result<()> {
    let gems = match item.get("socketedItems") {
        None => return Ok(()),
        Some(Value::Array(gems)) => gems,
        Some(_) => {
            return Err(MalformedBody {
                at: Some(at),
                ..MalformedBody::new(endpoint, array_missing("socketedItems"))
            }
            .into());
        }
    };
    for (gem, socketed) in gems.iter().enumerate() {
        if is_granted_skill(socketed) {
            continue;
        }
        let at = ItemAt {
            socketed: at.socketed.or(Some(gem)),
            ..at
        };
        if id_less(socketed) {
            return Err(MalformedBody {
                at: Some(at),
                ..MalformedBody::new(endpoint, "an `id` on an item")
            }
            .into());
        }
        check_socketed_ids(socketed, endpoint, at)?;
    }
    Ok(())
}

fn id_less(item: &Value) -> bool {
    item.get("id").and_then(Value::as_str).is_none()
}

/// An item-granted skill (PoE2; N44): a gem-shaped
/// entry with no `id`. A weapon or shield that grants a skill carries it
/// this way inside its own `socketedItems` (the host's `sockets` stays
/// empty), GGG repeats the identical object as `skills[0]`, and a real
/// support the player socketed into the granted skill is id-less too.
/// It is untradeable, unmovable, and exists only while the host is
/// equipped, so it is a property of the host and never an item fact:
/// ingest leaves the whole subtree in place — inside the host's json, or
/// in the envelope under `skills` — and counts it (`_granted`,
/// `Ingest::granted`). Nothing is invented for it, and the id-less rule
/// stays strict for every other shape. The documented-optional `Item.id`
/// is this case. Until GGG changes how granted skills are reported.
fn is_granted_skill(v: &Value) -> bool {
    v.get("id").and_then(Value::as_str).is_none()
        && (v.get("frameTypeId").and_then(Value::as_str) == Some("Gem")
            || v.get("frameType").and_then(Value::as_i64) == Some(4))
}

/// How many item facts an array carries, the way ingest would count
/// them: every item plus every socketed gem, recursively — a granted
/// skill and its subtree are not item facts and count for nothing.
fn count_item_facts(items: Option<&Value>) -> usize {
    items
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| !is_granted_skill(item))
        .map(|item| 1 + count_item_facts(item.get("socketedItems")))
        .sum()
}

/// How many granted skills an array carries at the positions ingest
/// leaves them: at its top level (`skills`) or socketed in its items.
fn count_granted(items: Option<&Value>) -> usize {
    items
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|item| {
            if is_granted_skill(item) {
                1
            } else {
                item.get("socketedItems")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter(|gem| is_granted_skill(gem))
                    .count()
            }
        })
        .sum()
}

/// Whether a value looks like a GGG item: an object with a `typeLine`
/// (documented required on `Item`). The drift tripwire's test for an
/// un-lifted array in a character envelope.
fn is_item_shaped(v: &Value) -> bool {
    v.as_object().is_some_and(|o| o.contains_key("typeLine"))
}

/// Creation, and the one migration from the released format, inside the
/// caller's immediate transaction: every step is idempotent, so a fresh
/// file and a v8, v9 or v10 one take the same path. The schema's DDL; each of
/// [`ADDED_COLUMNS`] a table lacks; v9's live indexes; the note columns'
/// index and trigger; every item row's note columns from its own body
/// (`BodyFields::fill`, in bounded batches, before the digest triggers,
/// so filling them nulls nothing); the digest triggers; every digest
/// recomputed; the stamp. No row moves and no response is written: the facts version in
/// the revision says the file changed (`corpus.rs`, C108).
fn migrate(tx: &rusqlite::Transaction<'_>) -> Result<()> {
    tx.execute_batch(SCHEMA)?;
    for (table, column, ty) in ADDED_COLUMNS {
        if !has_column(tx, table, column)? {
            tx.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {column} {ty}"))?;
        }
    }
    tx.execute_batch(LIVE_INDEX)?;
    tx.execute_batch(snapshot::BODY_FIELDS_DDL)?;
    snapshot::BodyFields::fill(tx)?;
    tx.execute_batch(digest::TRIGGERS)?;
    tx.execute_batch(
        "UPDATE tabs SET items_digest = NULL; UPDATE characters SET items_digest = NULL;",
    )?;
    digest::settle(tx)?;
    tx.pragma_update(None, "user_version", FACT_SCHEMA_VERSION)?;
    Ok(())
}

/// Whether `table` has a column named `column`.
fn has_column(conn: &Connection, table: &str, column: &str) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM pragma_table_info(?1) WHERE name = ?2)",
        [table, column],
        |r| r.get(0),
    )?)
}

/// Whether a file holds any table: a stamp of 0 beside one is a file from
/// before versioning, or a foreign one, and is refused.
fn has_tables(conn: &Connection) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table')",
        [],
        |r| r.get(0),
    )?)
}

#[allow(clippy::too_many_arguments)]
fn upsert_listed_tab(
    tx: &Connection,
    via: &'static str,
    realm: &str,
    league: &str,
    tab: &Value,
    parent: Option<String>,
    idx: &mut i64,
    at: i64,
    listed: &mut Vec<(String, String, String)>,
) -> Result<()> {
    // Identity-bearing entries error rather than skip: an id-less entry
    // silently dropped would let a malformed list read as an authoritative
    // (near-)empty one and retire real tabs — the error rolls the whole
    // transaction back instead. A listing that revives a retired row
    // clears its `fetched_at`: the facts at that location were retired
    // with it, so the next plan must fetch again.
    let Some(id) = tab.get("id").and_then(Value::as_str) else {
        return Err(MalformedBody::new(via, "an `id` on a listed tab entry").into());
    };
    let mut entry = tab.clone();
    if let Some(o) = entry.as_object_mut() {
        o.shift_remove("children");
    }
    let position = tab.get("index").and_then(Value::as_i64).unwrap_or(*idx);
    *idx += 1;
    // The list entry lives in `listed_json`, which a fetch never touches —
    // the listing's metadata (the heuristic `items` count on stubs) must
    // survive the fetched body landing in `json`. On insert the entry
    // doubles as `json` until a fetch replaces it.
    tx.execute(
        "INSERT INTO tabs (realm, league, id, parent, name, type, idx, json, listed_json, listed_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8, ?9)
         ON CONFLICT(realm, league, id) DO UPDATE SET parent = excluded.parent, name = excluded.name, type = excluded.type,
           idx = excluded.idx, listed_json = excluded.listed_json, listed_at = excluded.listed_at,
           fetched_at = CASE WHEN tabs.removed_at IS NOT NULL THEN NULL ELSE tabs.fetched_at END,
           removed_at = NULL",
        params![realm, league, id, parent, tab.get("name").and_then(Value::as_str), tab.get("type").and_then(Value::as_str),
                position, entry.to_string(), at],
    )?;
    listed.push((realm.to_string(), league.to_string(), id.to_string()));
    Ok(())
}

struct Columns<'a> {
    name: &'a str,
    type_line: &'a str,
    base_type: &'a str,
    rarity: Option<&'a str>,
    stack_size: Option<i64>,
    x: Option<i64>,
    y: Option<i64>,
    w: Option<i64>,
    h: Option<i64>,
}

impl<'a> Columns<'a> {
    fn of(v: &'a Value) -> Columns<'a> {
        let s = |k: &str| v.get(k).and_then(Value::as_str);
        let i = |k: &str| v.get(k).and_then(Value::as_i64);
        Columns {
            name: s("name").unwrap_or(""),
            type_line: s("typeLine").unwrap_or(""),
            base_type: s("baseType").unwrap_or(""),
            rarity: s("rarity"),
            stack_size: i("stackSize"),
            x: i("x"),
            y: i("y"),
            w: i("w"),
            h: i("h"),
        }
    }
}

/// Two item bodies are the same item state once volatile fields are ignored.
pub fn same_item(a: &Value, b: &Value) -> bool {
    if a == b {
        return true;
    }
    let strip = |v: &Value| {
        let mut v = v.clone();
        if let Some(o) = v.as_object_mut() {
            for f in VOLATILE_ITEM_FIELDS {
                o.shift_remove(*f);
            }
        }
        v
    };
    strip(a) == strip(b)
}

/// The body fields a `changed` event records the prior value of, by the
/// body's own names, in the order the record lists them.
const REPLACED_FIELDS: &[&str] = &["stackSize", "note"];

/// C230 (a change records what it replaced): what a change took away of
/// [`REPLACED_FIELDS`], an object holding each field whose value in the
/// `new` body differs from the `old` body's, by JSON equality, at the
/// `old` body's value as it stood, `null` where the old body lacked it.
/// `{}` is a change that touched neither, and the column is null on an
/// event that is not a change or that a build before facts v11 wrote:
/// the first event not null is where the record begins. Whether an
/// event is written at all is not decided here: `ingest_item` writes
/// one where `same_item` finds the bodies differ or the item's
/// container changed, so a helm moved to a guardian records `{}`.
fn replaced(old: &Value, new: &Value) -> Value {
    let mut was = serde_json::Map::new();
    for field in REPLACED_FIELDS {
        let before = old.get(*field);
        if before != new.get(*field) {
            was.insert((*field).into(), before.cloned().unwrap_or(Value::Null));
        }
    }
    Value::Object(was)
}

#[allow(clippy::too_many_arguments)]
fn ingest_item(
    tx: &Connection,
    ingest: &mut Ingest,
    response_id: i64,
    at: i64,
    realm: &str,
    league: Option<&str>,
    container: &'static str,
    kind: &'static str,
    location_id: &str,
    socketed_in: Option<&str>,
    mut item: Value,
) -> Result<()> {
    // Identity-bearing entries error rather than skip (same rule as tabs
    // and characters): an id is what makes an item trackable, and a fetch
    // full of id-less entries silently dropped would remove every real
    // item at the location. The error rolls the whole ingest back.
    let Some(id) = item.get("id").and_then(Value::as_str).map(str::to_string) else {
        return Err(MalformedBody::new(kind, "an `id` on an item").into());
    };
    // Socketed gems are items: lift them out, same location, parented. A
    // granted skill is not (`is_granted_skill`): it stays in the host's
    // json, subtree and all, so a support swapped inside it is a `changed`
    // event on the host — the only row that records it.
    let gems = match item
        .as_object_mut()
        .and_then(|o| o.shift_remove("socketedItems"))
    {
        Some(Value::Array(g)) => {
            let (kept, lifted): (Vec<Value>, Vec<Value>) =
                g.into_iter().partition(is_granted_skill);
            if let Some(o) = item.as_object_mut().filter(|_| !kept.is_empty()) {
                o.insert("socketedItems".into(), Value::Array(kept));
            }
            lifted
        }
        _ => Vec::new(),
    };
    let to = address(
        kind,
        realm,
        (kind == "stash").then_some(league).flatten(),
        location_id,
    );
    let previous: Option<Previous> = tx
        .query_row(
            "SELECT location_kind, location_id, json, removed_at, container, realm, league FROM items WHERE id = ?1",
            [&id],
            |r| {
                Ok(Previous {
                    kind: r.get(0)?,
                    location_id: r.get(1)?,
                    json: r.get(2)?,
                    removed_at: r.get(3)?,
                    container: r.get(4)?,
                    realm: r.get(5)?,
                    league: r.get(6)?,
                })
            },
        )
        .optional()?;
    let c = Columns::of(&item);
    let json = item.to_string();
    match &previous {
        None => {
            tx.execute(
                "INSERT INTO items (id, league, location_kind, location_id, socketed_in, name, type_line, base_type, rarity, stack_size, x, y, w, h, json, first_seen, last_seen, realm, container, seen_response)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?16, ?17, ?18, ?19)",
                params![id, league, kind, location_id, socketed_in, c.name, c.type_line, c.base_type, c.rarity, c.stack_size, c.x, c.y, c.w, c.h, json, at, realm, container, response_id],
            )?;
            tx.execute(
                "INSERT INTO item_events (response_id, at, item_id, kind, to_location) VALUES (?1, ?2, ?3, 'added', ?4)",
                params![response_id, at, id, to],
            )?;
            ingest.added += 1;
        }
        Some(Previous {
            realm: old_realm,
            league: old_league,
            kind: old_kind,
            location_id: old_loc,
            json: old_json,
            removed_at,
            container: old_container,
        }) => {
            let from = address(
                old_kind,
                old_realm,
                (old_kind == "stash")
                    .then_some(old_league.as_deref())
                    .flatten(),
                old_loc,
            );
            // A move is a change of the full coordinate (realm; league too
            // for a stash location), or a reappearance after removal.
            let moved = old_realm != realm
                || old_kind != kind
                || old_loc != location_id
                || (kind == "stash" && old_league.as_deref() != league)
                || removed_at.is_some();
            let old: Value = serde_json::from_str(old_json).unwrap_or(Value::Null);
            // The container is compared explicitly: a helm moving from the
            // character's own equipment to its guardian has identical json
            // (`inventoryId` Helm, x/y 0). A row recorded before the
            // column existed (NULL) is unknown, not different.
            let changed = !same_item(&old, &item)
                || old_container
                    .as_deref()
                    .is_some_and(|previous| previous != container);
            tx.execute(
                "UPDATE items SET league = ?2, location_kind = ?3, location_id = ?4, socketed_in = ?5, name = ?6, type_line = ?7, base_type = ?8,
                        rarity = ?9, stack_size = ?10, x = ?11, y = ?12, w = ?13, h = ?14, json = ?15, last_seen = ?16, removed_at = NULL, realm = ?17,
                        container = ?18, seen_response = ?19
                  WHERE id = ?1",
                params![id, league, kind, location_id, socketed_in, c.name, c.type_line, c.base_type, c.rarity, c.stack_size, c.x, c.y, c.w, c.h, json, at, realm, container, response_id],
            )?;
            if moved {
                tx.execute(
                    "INSERT INTO item_events (response_id, at, item_id, kind, from_location, to_location) VALUES (?1, ?2, ?3, 'moved', ?4, ?5)",
                    params![response_id, at, id, from, to],
                )?;
                ingest.moved += 1;
            }
            if changed {
                tx.execute(
                    "INSERT INTO item_events (response_id, at, item_id, kind, to_location, replaced) VALUES (?1, ?2, ?3, 'changed', ?4, ?5)",
                    params![response_id, at, id, to, replaced(&old, &item).to_string()],
                )?;
                ingest.changed += 1;
            }
        }
    }
    ingest.items += 1;
    for gem in gems {
        ingest_item(
            tx,
            ingest,
            response_id,
            at,
            realm,
            league,
            container,
            kind,
            location_id,
            Some(&id),
            gem,
        )?;
    }
    Ok(())
}

/// The one classification of a stash tab's address over `tabs t` (the
/// SQL filter and its parameters), shared by `holds`, `leagues_of` and
/// `places_of`: a tab is a top-level row or a folder's child, and a
/// substash a row under any other parent, addressed under that parent.
/// A folder's child is a tab, never a substash of the folder (an offer
/// named `substash/<realm>/<folder>/<tab>` the pricing resolver reads
/// only as the tab, and refuses again). None for an address that is no
/// stash tab's.
fn container_rows<'a>(address: &FactAddress<'a>) -> Option<(&'static str, Vec<&'a str>)> {
    match *address {
        FactAddress::Tab { realm, id } => Some((
            "t.realm = ?1 AND t.id = ?2 AND (t.parent IS NULL OR EXISTS (SELECT 1 FROM tabs p
               WHERE p.realm = t.realm AND p.league = t.league AND p.id = t.parent
                 AND p.type = ?3))",
            vec![realm, id, FOLDER_TAB_TYPE],
        )),
        FactAddress::Substash { realm, parent, id } => Some((
            "t.realm = ?1 AND t.parent = ?2 AND t.id = ?3 AND NOT EXISTS (SELECT 1 FROM tabs p
               WHERE p.realm = t.realm AND p.league = t.league AND p.id = t.parent
                 AND p.type = ?4)",
            vec![realm, parent, id, FOLDER_TAB_TYPE],
        )),
        FactAddress::Item { .. } | FactAddress::Character { .. } => None,
    }
}

#[cfg(test)]
#[path = "../unit/tests/lib.rs"]
mod tests;

#[cfg(test)]
#[path = "../unit/tests/fact_address.rs"]
mod fact_address_tests;

#[cfg(test)]
#[path = "../unit/tests/events_order.rs"]
mod events_order;
