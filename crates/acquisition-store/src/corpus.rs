//! The search read (C108, C98): every live item's stored body with its
//! ingest facts, streamed under one snapshot with the locations it sits
//! at, and the revision that snapshot is labelled with. What a body says
//! is derived in `acquisition-search`, never here; this crate names no
//! search type, and the search crate copies a [`CorpusItem`]'s columns
//! into a struct of its own. Rulings: `decisions/store.md`, C108;
//! `decisions/search.md`, C103 (the deriver) and C98 (the basis).
//!
//! # As built
//!
//! - **One snapshot.** [`Store::read_corpus`] runs inside one read
//!   transaction, as [`Store::refresh_snapshot`] does. Its first statement
//!   reads the revision, which is what fixes the WAL snapshot: the header
//!   and every body the caller is then handed describe that state, however
//!   long the caller takes and whatever lands meanwhile.
//! - **Streamed.** The caller's closure is handed the rows one at a time
//!   ([`CorpusItems`]); a returned stream would have to own the statement
//!   and the transaction it borrows. Ordered by location kind and id, then
//!   realm and item id, where realm first sorted the whole corpus, bodies
//!   included (43 MB against 10 MB resident over 22,721 items). The live
//!   read walks `items_live_at` (facts v9), which
//!   holds the live alone in that order, so it sorts nothing and passes
//!   no removed row; the read of all items (**All**, below) walks
//!   `items_location` with a sort per location. Every key is an ingest
//!   fact or the id, so [`crate::FactsWriter::rebuild`] cannot reorder a
//!   read.
//! - **League is joined as `read_items` joins it** (S131): a stash item's
//!   league is its tab's; a character item's is the character's current
//!   listing-owned league — never the stamp the item took at ingest — and
//!   a league-less character's items carry none. That is the live read
//!   and every live item; a removed character item is the one exception,
//!   and deliberate (the bullet on **All**, below).
//! - **The header is what coverage is stated from**: every live location,
//!   and the latest listing of each realm's characters and of each (realm,
//!   league)'s tabs — the bases the snapshots cite (`stash_basis`,
//!   `character_basis`), an empty listing included, since a location's own
//!   `listed_at` cannot say when a list that names nothing was seen, and a
//!   substash's is its parent's fetch. A location is live with its parent
//!   (C54): a substash whose tab a listing retired keeps its row for the
//!   planner's orphan report, has no live item, cannot be fetched, and is
//!   not in the header. A folder is a row no fetch ever fills, so a tab
//!   carries its `type` as GGG gave it, as the snapshots do, and the
//!   consumer counts never-fetched locations without the folders.
//! - **Live** is the item and its location both, the membership
//!   `read_items` reports: a location a listing retired takes its items
//!   with it (C54). It is the read's default, and what it leaves out it
//!   names: [`CorpusHeader::gone`], every removed item's id and every
//!   retired location's with when it left, so that an id held from an
//!   earlier read never looks like one the file never held.
//! - **All** ([`Store::read_corpus_of`], [`Membership::All`]) is every
//!   item the file holds, at the place it was last seen: the same joins
//!   without the tests of liveness, in the same order — but a removed
//!   character item's league, which is the one its last sighting stamped
//!   on it and never the league its character has moved to since — each
//!   removed item with when it left — its own time, or its location's where only that
//!   says so, which no ingest path leaves and no item of the owner's copy
//!   shows — and the retired locations in the header,
//!   marked, a substash that went with its tab among them. A read that
//!   hands the removed over changes under a prune (below).
//! - **One item by its id** ([`Store::read_corpus_item`]) is **All**'s own
//!   statement narrowed to the id, so its row is the row that read hands
//!   over, with its location's row as that header names it, each found by
//!   its key: what the file's other items are costs it nothing, and one
//!   that cannot be read does not refuse it. An id that is no item's is
//!   told from a location's and from an item at no location under the
//!   same snapshot.
//! - **The body is text, unparsed**, exactly as `items.json` holds it (the
//!   item minus its lifted `socketedItems`). One that does not parse is
//!   the search crate's to report on that item.
//! - **The game the characters state** (C188; retired, its rule and
//!   reason at `unit/tests/corpus.rs`): per realm in scope, the
//!   newest release a live character's stored body names in
//!   `metadata.version`, GGG's one statement of its game, given as the
//!   version and fetch time of the most recently fetched character of
//!   that release ([`CorpusHeader::games`]). Read from `characters.json`
//!   when the header is read and stored nowhere. A character left out is
//!   one stating no version as text, one retired, one with no fetch time
//!   on record (a listing that revives a retired character clears it and
//!   keeps the body), and one whose version's first two numbers do not
//!   parse ([`release`]); none fails the read. No item body is read.
//! - **The realms** are those the file has a tab or a character under,
//!   live or retired, whatever the scope: what C96's "a search names its
//!   realm" is asked of. An item lands only beside its location's row, so
//!   `items` adds no realm, and reading it for one cost more than the rest
//!   of the header (8 ms of 13 over 22,721 items, a release build).
//!
//! # Rulings held here
//!
//! - **C108**, **C98** (the revision is the highest `responses.id`): no
//!   schema change, with a stamped counter as the fallback. How each
//!   writer of this file keeps it:
//!   - [`crate::FactsWriter::record`] is the one door that writes `items`,
//!     `tabs` or
//!     `characters` outside a migration, and every path through it that
//!     commits has inserted exactly one `responses` row in that transaction;
//!     every earlier exit is an error, which rolls back whole. A refused
//!     body's row goes to `refused` alone, in a transaction of its own, and
//!     the id it did not keep is the next record's — no reader ever saw it.
//!   - [`crate::FactsWriter::rebuild`] rewrites
//!     the derived columns alone, none of which this read hands over or
//!     orders by; a location's digest, which hashes them, moves where one
//!     was re-extracted differently, under the same revision. No code
//!     deletes a response. No other crate opens a facts file to write it.
//!   - **Each location's digest** ([`LocationRow::items_digest`], facts
//!     v10, `digest.rs`) is read in the header's own query, as the file
//!     holds it: settled by every writer above in its own transaction,
//!     and null after any other write, never stale.
//!   - A listing, a profile or a withheld fetch advances the revision though
//!     no item changed: a held corpus is reloaded once more than it needed.
//!   - A schema migration moves rows with no response, so the facts version
//!     is part of the [`Revision`] and is printed beside it.
//!   - `responses.id` is a plain `INTEGER PRIMARY KEY`, so SQLite hands out
//!     the highest id plus one, and an id comes back only if the highest row
//!     is deleted. **Whatever prunes this file keeps two rules: it never
//!     deletes the highest `responses` row, and a prune that changes what a
//!     basis read returns advances the revision.** A prune of events or of
//!     old responses changes nothing this read returns while it keeps the
//!     latest listing of each realm and league, which the header and the
//!     snapshots read. A prune of removed items or of retired locations
//!     changes what the read returns under `All` and what the live read
//!     names as gone, so it advances the revision — and the highest
//!     response id does not move when rows are deleted, so that prune
//!     brings the stamped counter with it or writes a response of its own
//!     (issue #43).
//!   - A facts file deleted and refetched, or restored from a copy, counts
//!     from an earlier number again, so the revision carries the time the
//!     highest response was recorded beside its id (`search/LEDGER.md`,
//!     row 11, B2):
//!     no schema change, `fetched_at` being every
//!     response's since the first version. An id the file itself carried
//!     would travel with a copy and miss the restore. Not covered: two
//!     histories whose last response has one id and one second. The same
//!     snapshot imported again lands at the same ids and times, and is the
//!     same state.

use anyhow::{Context as _, Result};
use rusqlite::OptionalExtension as _;
use serde::{Deserialize, Serialize};

use crate::{Store, TAB_ORDER_KEYS};

/// How many rows [`sized`] holds in one chunk.
const CHUNK: usize = 1024;

/// A statement's rows collected at their count, never grown by pushing:
/// in chunks of [`CHUNK`], then moved into one allocation of their sum.
/// A vector grown by pushing frees a step of every size on the way to its
/// own, and macOS's allocator keeps such blocks dirty where the next read
/// does not ask the same sizes (`audits/corpus-layout-2026-12/reports/`
/// `alloc.md`; `transients.md`, L2 and L6); a chunk is a small block, and
/// the sum is one size a read of the same rows asks again.
pub(crate) fn sized<T, E>(rows: impl Iterator<Item = Result<T, E>>) -> Result<Vec<T>, E> {
    let mut chunks: Vec<Vec<T>> = Vec::new();
    let mut chunk: Vec<T> = Vec::with_capacity(CHUNK);
    for row in rows {
        if chunk.len() == CHUNK {
            chunks.push(std::mem::replace(&mut chunk, Vec::with_capacity(CHUNK)));
        }
        chunk.push(row?);
    }
    if chunks.is_empty() {
        chunk.shrink_to_fit();
        return Ok(chunk);
    }
    let mut all = Vec::with_capacity(chunks.len() * CHUNK + chunk.len());
    for each in chunks {
        all.extend(each);
    }
    all.extend(chunk);
    Ok(all)
}

/// What a read of the facts is labelled with (C98's basis, the facts
/// half): equal revisions of one file are one state of its items, their
/// locations and their membership.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revision {
    /// The highest `responses.id`; 0 before any response has landed.
    pub response: i64,
    /// When that response was recorded; 0 before any. It tells one file's
    /// history from another's that reached the same id.
    pub at: i64,
    /// The facts schema the file is stamped with: a migration moves rows
    /// and writes no response.
    pub facts_version: i64,
}

/// Which realms a read covers (C58, C96): one, or every realm the file
/// holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RealmScope<'a> {
    One(&'a str),
    All,
}

/// Which items a read hands over (C108; the search crate's
/// `corpus.rs`): the live ones, or every item the file holds, each
/// removed one with when it left.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Membership {
    #[default]
    Live,
    All,
}

/// An id a live read does not hand over and the file holds: an item
/// removed, or a tab or a character a listing retired, with when it left.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Gone {
    pub realm: String,
    /// `item`, `stash` or `character`.
    pub kind: String,
    pub id: String,
    pub removed_at: i64,
}

/// What [`Store::read_corpus`] says before the first item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CorpusHeader {
    pub revision: Revision,
    /// The account the facts file records, as the snapshots name it.
    pub account_uuid: String,
    pub account_name: Option<String>,
    /// Every realm the file has a tab or a character under, sorted,
    /// whatever the scope.
    pub realms: Vec<String>,
    /// The latest listing in scope of each realm's characters and of each
    /// (realm, league)'s tabs, by realm; one that named nothing included.
    pub listings: Vec<ListingSeen>,
    /// Every live location in scope, items or none: tabs in listing order
    /// by realm and league, then characters as `acq store characters`
    /// orders them. Under [`Membership::All`] the retired ones too, each
    /// marked ([`LocationRow::removed_at`]).
    pub locations: Vec<LocationRow>,
    /// C188: per realm in scope, sorted, the newest release its live
    /// characters state, where one states one (the module doc).
    pub games: Vec<GameSeen>,
    /// Under [`Membership::Live`], every id in scope the read leaves out:
    /// what an id that matches nothing live is looked up in. Empty under
    /// `All`, where they are items and locations.
    pub gone: Vec<Gone>,
}

/// When a list of locations was last seen: the `responses` row the
/// snapshots cite as a plan's basis.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListingSeen {
    pub realm: String,
    /// A tab listing's league; `None` on a character listing, which is
    /// its realm's.
    pub league: Option<String>,
    /// `stash` or `character`: what the list names, as
    /// [`LocationRow::kind`] spells it.
    pub kind: String,
    pub response_id: i64,
    pub fetched_at: i64,
}

/// C188: the game a realm's characters state — the newest release among
/// them, as the version the most recently fetched character of that
/// release states, and when it was fetched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GameSeen {
    pub realm: String,
    /// GGG's `metadata.version`, verbatim (`3.30.0b`).
    pub version: String,
    pub fetched_at: i64,
}

/// C188: a game version's release, its first two numbers (`3.30.0b` and
/// `3.30.0.2.2` are both `(3, 30)`); none where either does not parse.
pub fn release(version: &str) -> Option<(u32, u32)> {
    let mut numbers = version.split('.');
    let major = numbers.next()?.parse().ok()?;
    let minor = numbers.next()?.parse().ok()?;
    Some((major, minor))
}

/// One live location: a folder, a tab, a substash or a character, by its
/// full coordinate (C54), with what coverage needs to say about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LocationRow {
    pub realm: String,
    /// A tab's league; a character's current listing-owned league, `None`
    /// when the listing gave none (C61).
    pub league: Option<String>,
    /// `stash` or `character`, as [`CorpusItem::location_kind`] spells it.
    pub kind: String,
    pub id: String,
    /// A tab's folder, or a substash's tab.
    pub parent: Option<String>,
    pub name: String,
    /// A tab's `type`, verbatim; `None` on a character. `Folder` is the
    /// one that holds no items and is never fetched.
    pub tab_type: Option<String>,
    pub listed_at: Option<i64>,
    /// `None`: never fetched — or retired and revived since (C54).
    pub fetched_at: Option<i64>,
    /// When a listing retired it — its own, or its tab's where a substash
    /// went with it; always `None` under [`Membership::Live`].
    pub removed_at: Option<i64>,
    /// The digest of the item rows it holds now (facts v10, `digest.rs`):
    /// its live rows as the live read selects them, lower-case hex, as the
    /// file holds it. `None`: not settled, which a reader takes as "derive
    /// it", never as a location holding nothing.
    pub items_digest: Option<String>,
}

/// One item — live, or under [`Membership::All`] removed too: its ingest
/// facts (S128) and its body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CorpusItem {
    pub id: String,
    pub realm: String,
    /// A live item's is joined, never its own stamp: a stash item's is
    /// its tab's, a character item's its character's today (S131). A
    /// removed character item's, under [`Membership::All`], IS its own
    /// stamp — the league its last sighting gave it, which its character
    /// may have left since (C108; K12 in `search/LEDGER.md`): joining it
    /// to the character's league today would move it out of the league it
    /// was last seen in. `None` on a league-less character's item.
    pub league: Option<String>,
    pub location_kind: String,
    pub location_id: String,
    /// The array the item came from; `None` on a row older than the column.
    pub container: Option<String>,
    /// The item this one is socketed in.
    pub socketed_in: Option<String>,
    pub first_seen: i64,
    pub last_seen: i64,
    /// When it left: a fetch of its location no longer had it, or the
    /// location was retired; always `None` under [`Membership::Live`].
    pub removed_at: Option<i64>,
    /// `items.json` as stored, unparsed.
    pub body: String,
    /// The body's `note`, verbatim, as the row's columns hold it (facts
    /// v10), or as its body does where they are unmade: what the pricing
    /// read hands over as [`crate::ItemSnapshot::note`], read by the same
    /// maker (`snapshot::BodyFields`), so a caller that holds the item
    /// prices it without reading the row again. `None` where the body
    /// carries none or one that is no string.
    pub note: Option<String>,
    /// The body carries a `note` that is no string
    /// ([`crate::ItemSnapshot::note_unread`]).
    pub note_unread: bool,
}

/// What the file holds under one id ([`Store::read_corpus_item`]), with
/// the revision and the account a [`CorpusHeader`] would carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemRead {
    pub revision: Revision,
    pub account_uuid: String,
    pub found: std::result::Result<Box<ItemAt>, Missed>,
}

/// What an id that names no item the read hands over is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Missed {
    /// A location: a live one before a retired one, the
    /// first in the header's order.
    Location(Box<LocationRow>),
    /// An item at no location the file holds, which no read of the
    /// corpus hands over.
    Unplaced,
    /// Neither. `live` is the count of live items `acq store status`
    /// gives, by its one statement (`history_in`): every item not marked
    /// removed, one whose location is retired or is held under another
    /// realm among them, though no read of the live hands it over.
    Nothing { live: i64 },
}

/// One item as [`Membership::All`] hands it over, and where it sits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemAt {
    pub item: CorpusItem,
    /// Its location's row, live or retired, as the header names it.
    pub location: LocationRow,
    /// The row of its location's parent, a folder or a substash's tab,
    /// where the file holds one.
    pub parent: Option<LocationRow>,
}

/// The items of one [`Store::read_corpus`], one row at a time.
pub struct CorpusItems<'a> {
    rows: rusqlite::Rows<'a>,
    /// What counts the rows, where the read is a whole one.
    counted: Option<Counted<'a>>,
}

/// The whole read's rows, countable under its snapshot: the connection
/// its transaction is on, the items' SQL and the realm it is bound to.
struct Counted<'a> {
    conn: &'a rusqlite::Connection,
    sql: String,
    realm: Option<&'a str>,
}

impl CorpusItems<'_> {
    /// How many rows the read hands over in all, counted now under the
    /// read's own snapshot, so a reader that will hold every row makes
    /// room for them once. A reader that stops early, or refuses before
    /// its first row, never asks and pays no count. Not named `count`:
    /// on a reader of rows that is `Iterator::count`, which consumes them.
    pub fn total(&self) -> Result<usize> {
        let Some(Counted { conn, sql, realm }) = &self.counted else {
            return Ok(0);
        };
        let rows: i64 = conn.query_row(&format!("SELECT count(*) FROM ({sql})"), [realm], |r| {
            r.get(0)
        })?;
        Ok(usize::try_from(rows).unwrap_or(0))
    }
}

impl Iterator for CorpusItems<'_> {
    type Item = Result<CorpusItem>;

    fn next(&mut self) -> Option<Self::Item> {
        let row = match self.rows.next() {
            Ok(Some(row)) => row,
            Ok(None) => return None,
            Err(e) => return Some(Err(e.into())),
        };
        Some(corpus_item(row).map_err(Into::into))
    }
}

fn corpus_item(r: &rusqlite::Row<'_>) -> rusqlite::Result<CorpusItem> {
    let crate::snapshot::BodyFields {
        note, note_unread, ..
    } = crate::snapshot::BodyFields::of_row(r, 11)?;
    Ok(CorpusItem {
        id: r.get(0)?,
        realm: r.get(1)?,
        league: r.get(2)?,
        location_kind: r.get(3)?,
        location_id: r.get(4)?,
        container: r.get(5)?,
        socketed_in: r.get(6)?,
        first_seen: r.get(7)?,
        last_seen: r.get(8)?,
        body: r.get(9)?,
        removed_at: r.get(10)?,
        note,
        note_unread,
    })
}

/// Every item the file holds, at the place it was last seen: the same
/// joins without the tests of liveness, and when each removed one left —
/// its own time, or its location's where only that says so. A live
/// character item's league is its character's today, as the live read
/// joins it (S131); a removed one's is the league its last sighting
/// stamped on it, as a removed stash item's is its tab's. Each row's note
/// follows, as [`items_sql`] selects it.
const ALL_ITEMS_SQL: &str = "SELECT i.id, i.realm,
        CASE WHEN i.location_kind = 'character' AND i.removed_at IS NULL AND c.removed_at IS NULL
             THEN c.league ELSE i.league END,
        i.location_kind, i.location_id, i.container, i.socketed_in, i.first_seen, i.last_seen, i.json,
        COALESCE(i.removed_at, t.removed_at, c.removed_at,
                 (SELECT p.removed_at FROM tabs p WHERE p.realm = t.realm AND p.league = t.league AND p.id = t.parent)),
        {note}
   FROM items i
   LEFT JOIN tabs t ON i.location_kind = 'stash' AND t.realm = i.realm AND t.league = i.league
                   AND t.id = i.location_id
   LEFT JOIN characters c ON i.location_kind = 'character' AND c.realm = i.realm
                   AND c.id = i.location_id
  WHERE (?1 IS NULL OR i.realm = ?1)
    AND (t.id IS NOT NULL OR c.id IS NOT NULL){at}
  ORDER BY i.location_kind, i.location_id, i.realm, i.id";

const ITEMS_SQL: &str = "SELECT i.id, i.realm,
        CASE WHEN i.location_kind = 'character' THEN c.league ELSE i.league END,
        i.location_kind, i.location_id, i.container, i.socketed_in, i.first_seen, i.last_seen, i.json, NULL,
        {note}
   FROM items i
   LEFT JOIN tabs t ON i.location_kind = 'stash' AND t.realm = i.realm AND t.league = i.league
                   AND t.id = i.location_id AND t.removed_at IS NULL
   LEFT JOIN characters c ON i.location_kind = 'character' AND c.realm = i.realm
                   AND c.id = i.location_id AND c.removed_at IS NULL
  WHERE i.removed_at IS NULL AND (?1 IS NULL OR i.realm = ?1)
    AND (t.id IS NOT NULL OR c.id IS NOT NULL){at}
  ORDER BY i.location_kind, i.location_id, i.realm, i.id";

/// [`ITEMS_SQL`]'s `{at}` for the rows of one live tab, and of one live
/// character: the live statement itself, narrowed to the rows it joins
/// to that one row, so that the rows of every [`Holding`] together are
/// the whole read's rows and no second reading of "at this place" is
/// written (C108). The predicates name the columns `items_live_at` is
/// keyed by.
const AT_TAB: &str =
    " AND i.location_kind = 'stash' AND i.location_id = ?4 AND i.realm = ?2 AND i.league = ?3";
const AT_CHARACTER: &str =
    " AND i.location_kind = 'character' AND i.location_id = ?3 AND i.realm = ?2";

/// [`ALL_ITEMS_SQL`]'s `{at}` for one item, found by its key.
const AT_ID: &str = " AND i.id = ?2";

/// A membership's statement, each row's note after its eleven columns:
/// the five [`crate::snapshot::body_fields_read_sql`] selects, which
/// [`corpus_item`] reads through the pricing read's one maker.
/// `at` narrows it to some of its rows, or is empty.
fn items_sql(membership: Membership, at: &str) -> String {
    let sql = match membership {
        Membership::Live => ITEMS_SQL,
        Membership::All => ALL_ITEMS_SQL,
    };
    sql.replace("{note}", &crate::snapshot::body_fields_read_sql("i"))
        .replace("{at}", at)
}

/// A live tab or a live character of the scope: one row the live read
/// joins item rows to, with the digest of the rows it holds
/// (`digest.rs`). Every row [`Store::read_corpus`] hands over is the row
/// of exactly one holding, and a holding may hold none. A substash whose
/// parent is retired is one, though the header's locations leave it out
/// (`TAB_GONE`): the live read hands its rows over too.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Holding {
    /// `stash` or `character`: its rows' `location_kind`.
    pub kind: String,
    pub id: String,
    pub realm: String,
    /// A tab's league, which its rows carry; a character's today, which
    /// the read joins onto its rows, `None` on a league-less one.
    pub league: Option<String>,
    /// As [`LocationRow::items_digest`]: `None` is not settled.
    pub items_digest: Option<String>,
}

/// The rows of one [`Store::read_corpus_located`], a holding at a time.
pub struct Located<'a> {
    realm: Option<&'a str>,
    tab: rusqlite::Statement<'a>,
    character: rusqlite::Statement<'a>,
}

impl Located<'_> {
    /// The rows of `at`, in id order: the rows the whole read hands over
    /// for it, each as the whole read hands it over.
    pub fn items(&mut self, at: &Holding) -> Result<Vec<CorpusItem>> {
        let rows = match at.kind.as_str() {
            "stash" => self
                .tab
                .query(rusqlite::params![self.realm, at.realm, at.league, at.id])?,
            _ => self
                .character
                .query(rusqlite::params![self.realm, at.realm, at.id])?,
        };
        CorpusItems {
            rows,
            counted: None,
        }
        .collect()
    }
}

fn read_holdings(tx: &rusqlite::Transaction, realm: Option<&str>) -> Result<Vec<Holding>> {
    let mut stmt = tx.prepare(
        "SELECT 'stash', t.id, t.realm, t.league, t.items_digest FROM tabs t
          WHERE t.removed_at IS NULL AND (?1 IS NULL OR t.realm = ?1)
         UNION ALL
         SELECT 'character', c.id, c.realm, c.league, c.items_digest FROM characters c
          WHERE c.removed_at IS NULL AND (?1 IS NULL OR c.realm = ?1)",
    )?;
    let rows = stmt.query_map([realm], |r| {
        Ok(Holding {
            kind: r.get(0)?,
            id: r.get(1)?,
            realm: r.get(2)?,
            league: r.get(3)?,
            items_digest: r.get(4)?,
        })
    })?;
    Ok(sized(rows)?)
}

fn read_revision(tx: &rusqlite::Transaction) -> Result<Revision> {
    let (response, at) = tx
        .query_row(
            "SELECT id, fetched_at FROM responses ORDER BY id DESC LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?
        .unwrap_or((0, 0));
    Ok(Revision {
        response,
        at,
        facts_version: tx.query_row("PRAGMA user_version", [], |r| r.get(0))?,
    })
}

fn read_realms(tx: &rusqlite::Transaction) -> Result<Vec<String>> {
    let mut stmt =
        tx.prepare("SELECT realm FROM tabs UNION SELECT realm FROM characters ORDER BY 1")?;
    let rows = stmt.query_map([], |r| r.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// The realm and league of a listing live in its params and default as
/// `stash_basis` and `character_basis` default them; the bare `fetched_at`
/// is the row `MAX(id)` chose, which SQLite guarantees.
fn read_listings(tx: &rusqlite::Transaction, realm: Option<&str>) -> Result<Vec<ListingSeen>> {
    let mut stmt = tx.prepare(
        "SELECT COALESCE(json_extract(params, '$.realm'), 'pc'),
                CASE WHEN endpoint = 'stashes' THEN COALESCE(json_extract(params, '$.league'), 'Standard') END,
                CASE WHEN endpoint = 'stashes' THEN 'stash' ELSE 'character' END,
                MAX(id), fetched_at
           FROM responses
          WHERE endpoint IN ('stashes', 'characters') AND status BETWEEN 200 AND 299
            AND (?1 IS NULL OR COALESCE(json_extract(params, '$.realm'), 'pc') = ?1)
          GROUP BY 1, 2, 3 ORDER BY 1, 3 DESC, 2",
    )?;
    let rows = stmt.query_map([realm], |r| {
        Ok(ListingSeen {
            realm: r.get(0)?,
            league: r.get(1)?,
            kind: r.get(2)?,
            response_id: r.get(3)?,
            fetched_at: r.get(4)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// C188: per realm, the newest release its live, fetched characters
/// state as text, the most recently fetched of that release giving the
/// version and the time; a tie broken by the version's text, so the read
/// is one answer whatever the row order.
fn read_games(tx: &rusqlite::Transaction, realm: Option<&str>) -> Result<Vec<GameSeen>> {
    let mut stmt = tx.prepare(
        "SELECT realm, json_extract(json, '$.metadata.version'), fetched_at FROM characters
          WHERE removed_at IS NULL AND fetched_at IS NOT NULL AND json_valid(json)
            AND json_type(json, '$.metadata.version') = 'text'
            AND (?1 IS NULL OR realm = ?1)",
    )?;
    let rows = stmt.query_map([realm], |r| {
        Ok(GameSeen {
            realm: r.get(0)?,
            version: r.get(1)?,
            fetched_at: r.get(2)?,
        })
    })?;
    let mut newest: std::collections::BTreeMap<String, ((u32, u32), GameSeen)> =
        std::collections::BTreeMap::new();
    for row in rows {
        let seen = row?;
        let Some(of) = release(&seen.version) else {
            continue;
        };
        let key = |r: (u32, u32), g: &GameSeen| (r, g.fetched_at, g.version.clone());
        if newest
            .get(&seen.realm)
            .is_none_or(|(r, held)| key(of, &seen) > key(*r, held))
        {
            newest.insert(seen.realm.clone(), (of, seen));
        }
    }
    Ok(newest.into_values().map(|(_, seen)| seen).collect())
}

use crate::TAB_GONE;

fn read_locations(
    tx: &rusqlite::Transaction,
    realm: Option<&str>,
    membership: Membership,
) -> Result<Vec<LocationRow>> {
    let all = membership == Membership::All;
    let tabs = location_rows(tx, &tabs_sql(""), rusqlite::params![realm, all])?;
    let characters = location_rows(tx, &characters_sql(""), rusqlite::params![realm, all])?;
    let mut locations = Vec::with_capacity(tabs.len() + characters.len());
    locations.extend(tabs);
    locations.extend(characters);
    Ok(locations)
}

/// The tabs of a scope, `?1` its realm and `?2` whether the retired are
/// in it, in listing order; `at` narrows them, or is empty.
fn tabs_sql(at: &str) -> String {
    format!(
        "SELECT t.realm, t.league, 'stash', t.id, t.parent, COALESCE(t.name, ''), t.listed_at, t.fetched_at, t.type, {TAB_GONE},
                t.items_digest
           FROM tabs t WHERE (?2 OR {TAB_GONE} IS NULL) AND (?1 IS NULL OR t.realm = ?1){at}
          ORDER BY t.realm, t.league, {TAB_ORDER_KEYS}"
    )
}

/// [`tabs_sql`] of the characters.
fn characters_sql(at: &str) -> String {
    format!(
        "SELECT c.realm, c.league, 'character', c.id, NULL, c.name, c.listed_at, c.fetched_at, NULL, c.removed_at,
                c.items_digest
           FROM characters c WHERE (?2 OR c.removed_at IS NULL) AND (?1 IS NULL OR c.realm = ?1){at}
          ORDER BY c.realm, c.league, c.level DESC, c.name"
    )
}

/// The rows of [`tabs_sql`] or of [`characters_sql`].
fn location_rows(
    tx: &rusqlite::Transaction,
    sql: &str,
    params: impl rusqlite::Params,
) -> Result<Vec<LocationRow>> {
    let mut stmt = tx.prepare(sql)?;
    let rows = stmt.query_map(params, |r| {
        Ok(LocationRow {
            realm: r.get(0)?,
            league: r.get(1)?,
            kind: r.get(2)?,
            id: r.get(3)?,
            parent: r.get(4)?,
            name: r.get(5)?,
            listed_at: r.get(6)?,
            fetched_at: r.get(7)?,
            tab_type: r.get(8)?,
            removed_at: r.get(9)?,
            items_digest: r.get(10)?,
        })
    })?;
    Ok(sized(rows)?)
}

/// The row of one location, live or retired, found by its key; a
/// character's league is no part of it.
fn location_at(
    tx: &rusqlite::Transaction,
    kind: &str,
    realm: &str,
    league: Option<&str>,
    id: &str,
) -> Result<Option<LocationRow>> {
    let rows = match kind {
        "stash" => location_rows(
            tx,
            &tabs_sql(" AND t.realm = ?1 AND t.league = ?3 AND t.id = ?4"),
            rusqlite::params![realm, true, league, id],
        ),
        _ => location_rows(
            tx,
            &characters_sql(" AND c.id = ?3"),
            rusqlite::params![realm, true, id],
        ),
    }?;
    Ok(rows.into_iter().next())
}

/// The location `id` names, live or retired, in any realm and league:
/// the first live one in the header's order, or the first retired.
fn location_named(tx: &rusqlite::Transaction, id: &str) -> Result<Option<LocationRow>> {
    let any = rusqlite::params![None::<&str>, true, id];
    let tabs = location_rows(tx, &tabs_sql(" AND t.id = ?3"), any)?;
    let characters = location_rows(tx, &characters_sql(" AND c.id = ?3"), any)?;
    Ok(tabs
        .into_iter()
        .chain(characters)
        .min_by_key(|l| l.removed_at.is_some()))
}

/// Every id in scope a live read leaves out, with when it left: removed
/// items, retired tabs — a substash that went with its tab among them —
/// and retired characters.
fn read_gone(tx: &rusqlite::Transaction, realm: Option<&str>) -> Result<Vec<Gone>> {
    let mut stmt = tx.prepare(&format!(
        "SELECT realm, 'item', id, removed_at FROM items
          WHERE removed_at IS NOT NULL AND (?1 IS NULL OR realm = ?1)
         UNION ALL
         SELECT t.realm, 'stash', t.id, {TAB_GONE} FROM tabs t
          WHERE {TAB_GONE} IS NOT NULL AND (?1 IS NULL OR t.realm = ?1)
         UNION ALL
         SELECT realm, 'character', id, removed_at FROM characters
          WHERE removed_at IS NOT NULL AND (?1 IS NULL OR realm = ?1)
         ORDER BY 2, 3, 1"
    ))?;
    let rows = stmt.query_map([realm], |r| {
        Ok(Gone {
            realm: r.get(0)?,
            kind: r.get(1)?,
            id: r.get(2)?,
            removed_at: r.get(3)?,
        })
    })?;
    Ok(sized(rows)?)
}

/// [`Store::coverage`] inside `conn`, the read transaction a document's
/// reads share.
pub(crate) fn coverage_in(
    conn: &rusqlite::Transaction,
    realm: Option<&str>,
    league: Option<&str>,
    tabs_only: bool,
    now: i64,
) -> Result<crate::coverage::Coverage> {
    let kept = |kind: &str, of: Option<&str>| {
        (!tabs_only || kind == "stash") && league.is_none_or(|l| of == Some(l))
    };
    let locations: Vec<LocationRow> = read_locations(conn, realm, Membership::Live)?
        .into_iter()
        .filter(|l| kept(&l.kind, l.league.as_deref()))
        .collect();
    let listings: Vec<ListingSeen> = read_listings(conn, realm)?
        .into_iter()
        .filter(|l| kept(&l.kind, l.league.as_deref()) || (l.kind == "character" && !tabs_only))
        .collect();
    let realms = read_realms(conn)?;
    // live items by location: a tab's by its league too, a
    // character's by its id alone
    let mut at: std::collections::HashMap<(String, String, String, Option<String>), i64> =
        std::collections::HashMap::new();
    {
        let mut stmt = conn.prepare(
            "SELECT realm, location_kind, location_id,
                    CASE WHEN location_kind = 'stash' THEN league END, count(*)
               FROM items WHERE removed_at IS NULL AND (?1 IS NULL OR realm = ?1)
              GROUP BY 1, 2, 3, 4",
        )?;
        let rows = stmt.query_map([realm], |r| {
            Ok(((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?), r.get(4)?))
        })?;
        for row in rows {
            let (key, n) = row?;
            at.insert(key, n);
        }
    }
    let counted: Vec<(&LocationRow, i64)> = locations
        .iter()
        .map(|l| {
            let league = (l.kind == "stash").then(|| l.league.clone()).flatten();
            let key = (l.realm.clone(), l.kind.clone(), l.id.clone(), league);
            (l, at.get(&key).copied().unwrap_or(0))
        })
        .collect();
    let items = counted.iter().map(|(_, n)| *n as usize).sum();
    let mut coverage = crate::coverage::of(
        match realm {
            Some(only) => RealmScope::One(only),
            None => RealmScope::All,
        },
        &counted,
        &listings,
        &realms,
        items,
    );
    coverage.span.aged(now);
    Ok(coverage)
}

/// A league's stash listing as the store holds it (C164): when the
/// latest listing of the realm and league was fetched, the clock `tabs`
/// says its age by, and the tabs that stand, by the one test of a live
/// tab (`TAB_GONE`): a tab the listing dropped, or a retired parent's
/// substash, is in none of them.
#[derive(Debug, Clone)]
pub struct StashListing {
    pub fetched_at: i64,
    pub tabs: Vec<crate::TabRow>,
}

impl Store {
    /// The stash listing of `realm` and `league` the store last took and
    /// the tabs that stand in it, read in one read transaction; none
    /// where no listing of that realm and league is stored. What the
    /// daemon judges a client's stash job against (C164), through this
    /// read API, never its SQL.
    pub fn stash_listing(&self, realm: &str, league: &str) -> Result<Option<StashListing>> {
        let tx = self.conn.unchecked_transaction()?;
        let seen = read_listings(&tx, Some(realm))?
            .into_iter()
            .find(|l| l.kind == "stash" && l.league.as_deref() == Some(league));
        let listing = match seen {
            Some(seen) => Some(StashListing {
                fetched_at: seen.fetched_at,
                tabs: crate::tabs_in(&tx, realm, league)?,
            }),
            None => None,
        };
        tx.finish()?;
        Ok(listing)
    }

    /// A league's tabs, the coverage of its tabs and what the store holds
    /// of each of the realm's leagues ([`Store::leagues_held`], the
    /// `leagues_held` beside them), for `tabs`: one read transaction, so a
    /// write committed between the reads never makes the rows, the facts
    /// and the holdings disagree, as [`Store::refresh_snapshot`] reads.
    pub fn tabs_document(
        &self,
        realm: &str,
        league: &str,
        now: i64,
    ) -> Result<(
        Vec<crate::TabRow>,
        crate::coverage::Coverage,
        Vec<crate::LeagueHeld>,
    )> {
        let tx = self.conn.unchecked_transaction()?;
        let rows = crate::tabs_in(&tx, realm, league)?;
        let coverage = coverage_in(&tx, Some(realm), Some(league), true, now)?;
        let held = crate::leagues_held_in(&tx, realm)?;
        tx.finish()?;
        Ok((rows, coverage, held))
    }

    /// C162: how old the facts are over a set of live locations, by the
    /// one derivation every answer takes (`coverage::of`), its ages said
    /// at `now`: the locations of `realm` (every realm where none), of
    /// `league` where one is named, the tabs alone where `tabs_only`, each
    /// with its live items, and the listings that name them (`store
    /// status` over every realm and league, `tabs` over a league's tabs).
    pub fn coverage(
        &self,
        realm: Option<&str>,
        league: Option<&str>,
        tabs_only: bool,
        now: i64,
    ) -> Result<crate::coverage::Coverage> {
        let tx = self.conn.unchecked_transaction()?;
        let coverage = coverage_in(&tx, realm, league, tabs_only, now)?;
        tx.finish()?;
        Ok(coverage)
    }

    /// The revision of the facts as they stand: what a consumer holding a
    /// corpus compares before every answer (C98).
    pub fn revision(&self) -> Result<Revision> {
        let tx = self.conn.unchecked_transaction()?;
        let revision = read_revision(&tx)?;
        tx.finish()?;
        Ok(revision)
    }

    /// Read every live item of the scope under one snapshot: `read` is
    /// handed the header and then the items, and what it returns is
    /// returned. A facts file that records no account identity is refused,
    /// as the snapshots refuse it.
    pub fn read_corpus<T>(
        &self,
        realm: RealmScope<'_>,
        read: impl FnOnce(&CorpusHeader, &mut CorpusItems<'_>) -> Result<T>,
    ) -> Result<T> {
        self.read_corpus_of(realm, Membership::Live, read)
    }

    /// [`Store::read_corpus`] over a membership: under `All`, every item
    /// the file holds at the place it was last seen, each removed one with
    /// when it left, and the retired locations in the header, marked.
    pub fn read_corpus_of<T>(
        &self,
        realm: RealmScope<'_>,
        membership: Membership,
        read: impl FnOnce(&CorpusHeader, &mut CorpusItems<'_>) -> Result<T>,
    ) -> Result<T> {
        let realm = match realm {
            RealmScope::One(realm) => Some(realm),
            RealmScope::All => None,
        };
        let tx = self.conn.unchecked_transaction()?;
        let header = self.header(&tx, realm, membership)?;
        let out = {
            let sql = items_sql(membership, "");
            let mut stmt = tx.prepare(&sql)?;
            let mut items = CorpusItems {
                rows: stmt.query([realm])?,
                counted: Some(Counted {
                    conn: &tx,
                    sql: sql.clone(),
                    realm,
                }),
            };
            read(&header, &mut items)?
        };
        tx.finish()?;
        Ok(out)
    }

    /// What the file holds under `id`, in every realm, under one snapshot:
    /// an item, live or removed, as [`Store::read_corpus_of`] hands it
    /// over under [`Membership::All`], with its location's row, and no
    /// other item's row read; or what else the id is.
    pub fn read_corpus_item(&self, id: &str) -> Result<ItemRead> {
        let tx = self.conn.unchecked_transaction()?;
        let revision = read_revision(&tx)?;
        let (account_uuid, _) = self.account_identity(&tx)?;
        let item = tx
            .query_row(
                &items_sql(Membership::All, AT_ID),
                rusqlite::params![None::<&str>, id],
                corpus_item,
            )
            .optional()?;
        let found = match item {
            Some(item) => {
                let (realm, league) = (item.realm.as_str(), item.league.as_deref());
                let location =
                    location_at(&tx, &item.location_kind, realm, league, &item.location_id)?
                        .with_context(|| {
                            format!("item `{id}` was read at a location that was not")
                        })?;
                let parent = match &location.parent {
                    Some(parent) if *parent != location.id => {
                        location_at(&tx, "stash", realm, league, parent)?
                    }
                    _ => None,
                };
                Ok(Box::new(ItemAt {
                    item,
                    location,
                    parent,
                }))
            }
            None => match location_named(&tx, id)? {
                Some(location) => Err(Missed::Location(Box::new(location))),
                None if tx
                    .prepare("SELECT 1 FROM items WHERE id = ?1")?
                    .exists([id])? =>
                {
                    Err(Missed::Unplaced)
                }
                None => Err(Missed::Nothing {
                    live: crate::history_in(&tx)?.items,
                }),
            },
        };
        tx.finish()?;
        Ok(ItemRead {
            revision,
            account_uuid,
            found,
        })
    }

    /// A corpus read's header, read first in its transaction.
    fn header(
        &self,
        tx: &rusqlite::Transaction,
        realm: Option<&str>,
        membership: Membership,
    ) -> Result<CorpusHeader> {
        // First, so that the number names the snapshot everything after
        // it is read from.
        let revision = read_revision(tx)?;
        let (account_uuid, account_name) = self.account_identity(tx)?;
        Ok(CorpusHeader {
            revision,
            account_uuid,
            account_name,
            realms: read_realms(tx)?,
            listings: read_listings(tx, realm)?,
            locations: read_locations(tx, realm, membership)?,
            games: read_games(tx, realm)?,
            gone: match membership {
                Membership::Live => read_gone(tx, realm)?,
                Membership::All => Vec::new(),
            },
        })
    }

    /// [`Store::read_corpus`], its live rows asked for a holding at a
    /// time: `read` is handed the header, every [`Holding`] of the scope
    /// with its digest, and the rows of whichever it asks, all under the
    /// one snapshot. A reader that holds what it once derived from a
    /// holding's rows, under that digest, asks for the rows of the others
    /// alone; the rows of every holding together are the rows
    /// `read_corpus` hands over.
    pub fn read_corpus_located<T>(
        &self,
        realm: RealmScope<'_>,
        read: impl FnOnce(&CorpusHeader, &[Holding], &mut Located<'_>) -> Result<T>,
    ) -> Result<T> {
        let realm = match realm {
            RealmScope::One(realm) => Some(realm),
            RealmScope::All => None,
        };
        let tx = self.conn.unchecked_transaction()?;
        let header = self.header(&tx, realm, Membership::Live)?;
        let holdings = read_holdings(&tx, realm)?;
        let out = {
            let mut located = Located {
                realm,
                tab: tx.prepare(&items_sql(Membership::Live, AT_TAB))?,
                character: tx.prepare(&items_sql(Membership::Live, AT_CHARACTER))?,
            };
            read(&header, &holdings, &mut located)?
        };
        tx.finish()?;
        Ok(out)
    }
}

#[cfg(test)]
#[path = "../unit/tests/corpus.rs"]
pub(crate) mod tests;
