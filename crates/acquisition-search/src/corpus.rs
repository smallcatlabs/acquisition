//! The held corpus (C98, C103): every item of a scope — the live ones,
//! under membership `all` the removed beside them, or under `removed`
//! the removed alone — derived once
//! from one snapshot of the store's read (C108), with the basis that
//! snapshot is labelled by and the places the items sit at.
//!
//! # As built
//!
//! - **One read, one snapshot.** [`Corpus::load`] is one read of the
//!   store: the revision, the locations and every row describe one
//!   state, and no body outlives the item derived from it.
//! - **A location's items are derived once, by whichever reader first
//!   lacks them** (C98, `kept.rs`). A live load asks the store for each
//!   live location with the digest of its rows
//!   (`Store::read_corpus_located`), finds what an earlier reader kept
//!   of each under a key that states everything it was derived from
//!   (`kept::key`), and is handed the rows of the locations that missed
//!   and of no other; what it derives of those it keeps beside the
//!   facts once the read has ended, and reads back from the bytes it
//!   kept, so the first load and the next hold what the same bytes say.
//!   Kept: each item as `derive` gives it, its class, its category and
//!   its raw note, a location's items in the order they lie in. Never
//!   kept, and made at every load from the header read then: its place,
//!   the reason an unreadable tab type adds, the socketed names, the
//!   order of locations, the ranges, the ids, the pages, the coverage,
//!   what left, and every price. The removed are derived at
//!   every load that asks for them. No answer is kept anywhere (C48).
//! - **The basis** names what an answer was computed from: the store,
//!   the account, the build, the facts revision, the derivation's
//!   version ([`DERIVATION`]) and each table's; `Basis::parts` is the
//!   one list of them the text reads. The build is a digest of the
//!   sources an answer is computed by (`build.rs`; B1,
//!   `search/LEDGER.md`), so that two builds never label different
//!   answers with one basis, as every evaluator fix did while the
//!   versions were all that named one. The store is named by twelve hex
//!   digits of the SHA-256 of its file's canonical path, as C83 names a
//!   world (the owner's choice): no path in an answer, no migration, and
//!   two files of one account are two stores. A file moved is another store, which
//!   costs a reload; a file deleted and refetched at one path is told by
//!   when its highest response was recorded (the store's `corpus.rs`).
//!   Stores that are no file — a test's, in memory — share one name. The
//!   intent file's revision joins it with the price (`price.rs`), with the
//!   currency table's and the note parser's versions the listing state was
//!   resolved under. [`Corpus::is_current`] is C98's check before every
//!   answer: a consumer that holds a corpus across asks compares, and
//!   makes the next from it when it differs ([`Corpus::advance`]); an
//!   answer already given stays what its basis says it was. [`Holder`] is
//!   that consumer, one shape for every resident frontend.
//! - **Each item's price is the listing state's** (`price.rs`, C81, C100):
//!   after the one read, the store's pricing frame of each (realm, league)
//!   the scope's locations name — the pricing read but its items — and
//!   each item asked of the first frame that would list it, by its place
//!   and the raw note the read handed over beside its body, which the
//!   corpus keeps beside the item and no answer prints. Those frames are
//!   reads of their own, so the facts revision and the intent revision are
//!   read again after them and the whole corpus is read again where either
//!   moved — three times, then an error — so no answer is labelled with a
//!   basis its prices were not read at. A search reads an item's row
//!   once, for what the corpus holds of it, and never again for its
//!   price: a row whose other columns the pricing read decodes and cannot
//!   (a `stack_size` that is no integer, which no ingest writes) refuses
//!   `acq price`, and no search, which does not read them.
//! - **Each item is classed as it is derived** (`class.rs`), and its
//!   category computed from that class beside it (`category.rs`): the
//!   tables are checked before the read, so a build whose table does not
//!   load answers nothing rather than an unclassed corpus; the totals
//!   table is checked with it, so a total is never asked of a corpus over a table that
//!   does not load.
//! - **Place is the store's** (C103): the league as the read joined it, the
//!   location by its full coordinate (C54), its name, its parent's and
//!   its tab's `type` (V10: `tab.type`, verbatim, a substash's own or its
//!   tab's) and when the location was last fetched (C118: a character's
//!   item has its character's) from the header. An item whose location the header does not
//!   list cannot occur — the read hands over live items at live
//!   locations, and under `all` the retired locations with the removed
//!   items — and would carry its ids and no names. A folder's name is no
//!   part of an item's place. A stash item has no character and a
//!   character's no tab: known absence.
//! - **Membership is the read's** (C108):
//!   a corpus holds the live items, or all of them, a removed one at the
//!   place it was last seen with when it left (`Facts::removed_at`) and a
//!   price that is lacked (`price.rs`), while `note:` still reads its
//!   body — or the removed alone, which are
//!   the removed of the store's read of all: the live rows of that read
//!   are counted and passed over, never derived. Coverage and the listing
//!   states are the live locations' whichever it holds, and the scope's
//!   items are the live ones, the removed counted beside them. Under `live` the corpus
//!   keeps the ids the read left out, each with when it left, for an
//!   `id:` term that matches nothing (`answer.rs`).
//! - **The order** is the one an answer's rows stand in where no sort
//!   is named, at every door (`answer.rs`, "Rows"): by the items'
//!   location, locations in the order the store's read first hands them
//!   over (by kind, id and realm, and where a tab's id is in two leagues,
//!   the one whose least item id is the lesser), then within one as they
//!   lie in their place, by the cell `cell_of` reads from the item's own
//!   facts, top row first and left to right, then by id. An item with no
//!   cell there — worn, socketed, or with no cell in its body — stands
//!   after those with one, by id: a worn or socketed item's body names a
//!   cell of no place it sits in. Never the store's SQL, whose order a
//!   body's cell is not part of. A live load keeps each location's items
//!   in the order they lie in, sorted once when they are derived, and
//!   orders the locations alone at every load (`gather_kept`); the
//!   reference sorts every item after its read (`as_they_lie`). So a
//!   location's items lie together, and the corpus keeps a table of its
//!   locations by number (`Table`), each with its range of them and a
//!   tab with its pages: a scope that names places
//!   (C204, `answer.rs`) reads those ranges alone, in this order, and its
//!   coverage is the one derivation over their live locations
//!   (`Corpus::coverage_of`).
//! - **A corpus holds its items in the normal form, a location at a
//!   time** (`form.rs`; the corpus layout's decisions 1 to 7). Each
//!   location's items are derived, or decoded from what is kept of them,
//!   into the structs, made into a body over the corpus's tables of
//!   distinct values on the thread that reads them, and dropped: no load
//!   holds the structs of more than the locations in hand. A body's items
//!   name what they are socketed in from its own items; one whose holder
//!   lies at another location takes its name from the whole read, on the
//!   location's placement. Each location's header is read once into its
//!   place (`LocationPlace`), and its placement holds that, the reason an
//!   unreadable tab type adds, those names and its items' prices: made
//!   once the prices are joined, and changed by nothing after. Every item
//!   is read through the handles (`handle.rs`).
//! - **The next corpus is made from the last** ([`Corpus::advance`], what
//!   a [`Holder`] does when its corpus is no longer current). A live
//!   corpus records how it made each holding, one of no items too: the
//!   key it read it under, its header's reading (`LocationPlace`), whether
//!   every item socketed in it was named from its own items, and what its
//!   prices rested on — the frame that took it and what the plan's reading
//!   of its container (`listing::Container`) is a function of — with the
//!   intent's rows the join priced with. The next read carries a holding's body where both keys
//!   are present and equal and its sockets were named within: its body is
//!   the earlier corpus's own, and it is asked of neither the kept file
//!   nor the rows. Its placement is a candidate where the header reads it
//!   alike too, and a body carried under a header read otherwise is
//!   placed and priced again. A candidate the same frame takes, what its
//!   container's reading rests on alike and the intent's rows equal as
//!   values, is carried whole, its placement
//!   too; any other is priced again on a placement of its own, its body
//!   untouched (`price::join_blocks`). The new bodies are made over the
//!   earlier corpus's tables and add at most one segment to them; where
//!   those tables hold twice what the lineage's last whole load made them
//!   hold, the next is a whole load (decision 2). Under `all` or
//!   `removed`, or where the store's name or account moved, the next is a
//!   load; the reference records nothing.
//! - **Coverage is stated from the header**: a folder is a row no fetch
//!   fills and is counted apart; a location never fetched is one no item
//!   predicate supports a claim about (invariant 6 of the surface). The
//!   derivation is the store's one (`acquisition_store::coverage`, C162),
//!   given the header's live locations in the scope's realm, each with the
//!   live items the read found there; the removed and the leagues the
//!   scope's items sit in are the membership's, set here over its result.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use acquisition_store::corpus::{
    CorpusHeader, CorpusItem, GameSeen, Holding, ListingSeen, Located, LocationRow, RealmScope,
    Revision,
};
use acquisition_store::{Annotations, Store, age};
// C162: coverage is the store's one derivation, under the paths it had here
pub(crate) use acquisition_store::coverage::is_folder;
// a location's name is the store's one rule, the scope's and a row's alike
pub use acquisition_store::coverage::{Coverage, FetchSpan, FetchedLocation};
use acquisition_store::coverage::{REMOVE_ONLY, location_name};
use serde::{Deserialize, Serialize};

use crate::answer::{Membership, Request};
use crate::category::{self, CATEGORY_TABLE_VERSION, COLOUR_TABLE_VERSION, Category};
use crate::class::{self, CLASS_TABLE_VERSION, ClassTable, Classed};
use crate::defences::{self, DEFENCE_TABLE_VERSION};
use crate::derive::{Facts, Item, Part, Unread, derive};
use crate::error::SearchError;
use crate::kept::{self, Kept};
use crate::price::{self, CURRENCY_TABLE_VERSION, NOTE_PARSER_VERSION, Priced};
use crate::properties::{self, PROPERTY_TABLE_VERSION};
use crate::show::ShownItem;
use crate::totals::{self, TOTALS_TABLE_VERSION, TotalsTable};

pub(crate) mod form;
mod handle;
pub use handle::{
    BodyRef, Id, IdText, ItemRef, LineRef, PlaceRef, PropRef, SocketRead, Sockets, Where,
};
pub(crate) use handle::{Lone, Shown};

/// The version of [`derive()`]'s reading of a body: it moves when the same
/// body would derive to another item.
pub const DERIVATION: u32 = 12;

/// The realms GGG has (the owner: "the full list").
pub const REALMS: [&str; 4] = ["pc", "xbox", "sony", "poe2"];

/// Which realms a request covers (C96): the scope, never a term.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Realm {
    All,
    One(String),
}

impl Serialize for Realm {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Realm {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Realm, D::Error> {
        let word = String::deserialize(deserializer)?;
        Realm::parse(&word).map_err(serde::de::Error::custom)
    }
}

impl Realm {
    /// A realm word as a request or a terminal spells it.
    pub fn parse(word: &str) -> Result<Realm, SearchError> {
        if word.eq_ignore_ascii_case("all") {
            return Ok(Realm::All);
        }
        match REALMS.iter().find(|r| r.eq_ignore_ascii_case(word)) {
            Some(realm) => Ok(Realm::One(realm.to_string())),
            None => Err(SearchError::scope(
                "realm_unknown",
                format!("`{word}` is no realm: {}, or all", REALMS.join(", ")),
            )),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Realm::All => "all",
            Realm::One(realm) => realm,
        }
    }
}

/// What an answer is labelled with (C98). `Basis::parts` is the one
/// list of its parts the text reads: the basis line and what a refusal
/// across a change says moved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Basis {
    /// The facts file, by a short hash of its canonical path.
    pub store: String,
    pub account: String,
    /// The build that answered: a digest of the sources an answer is
    /// computed by (`build.rs`).
    pub build: String,
    /// The facts revision: the highest response id, when it was recorded,
    /// and the facts schema.
    pub snapshot: Revision,
    pub derivation: u32,
    /// The class table's version (C106).
    pub classes: u32,
    /// The category table's version (C106; `category.rs`).
    pub categories: u32,
    /// The beast colour table's version (C106; `category.rs`).
    pub beast_colours: u32,
    /// The totals table's version (C94).
    pub totals: u32,
    /// The defence table's version (C101, C106; `defences.rs`).
    pub defences: u32,
    /// The property table's version (C114, C106; `properties.rs`).
    pub properties: u32,
    /// The intent file's revision the prices were read at (C98, C81): the
    /// account's hand-written prices and sync policy, which every write to
    /// either moves; the text says it in those words (C146).
    pub intent: i64,
    /// The currency table's version (C68).
    pub currency: u32,
    /// The note parser's version (C69).
    pub notes: u32,
}

/// An epoch as the time it is, to the second, in UTC: what a message
/// says where the JSON beside it carries the epoch (C53). The civil
/// date is counted from days since 1970 in the proleptic Gregorian
/// calendar, 400 years at a time.
pub(crate) fn utc(epoch: i64) -> String {
    let (days, second) = (epoch.div_euclid(86_400), epoch.rem_euclid(86_400));
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 {
        month_from_march + 3
    } else {
        month_from_march - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC",
        second / 3_600,
        second % 3_600 / 60,
        second % 60
    )
}

/// One part of a basis as the text says it: its key in the basis's JSON,
/// the name it is said by, its value as said, and whether the basis line
/// says it. The line leaves out the account, which the scope line says,
/// and when the snapshot was recorded, which the snapshot's id names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BasisPart {
    pub(crate) key: &'static str,
    pub(crate) name: &'static str,
    pub(crate) value: String,
    pub(crate) in_line: bool,
}

impl BasisPart {
    /// The part said with its value: a version's name ends in `v`, which
    /// its number follows (`facts v9`), any other name a space.
    pub(crate) fn said(&self) -> String {
        let gap = if self.name.ends_with('v') { "" } else { " " };
        format!("{}{gap}{}", self.name, self.value)
    }
}

impl Basis {
    /// Every part of the basis, each once, in the order the text says
    /// them: the one list the basis line and [`Basis::against`] read, so
    /// a part added to the struct is said by both or by neither, and a
    /// test holds it to the struct's own serialization (#376). The intent
    /// file's revision is said as what it holds, the hand-written prices
    /// and the sync policy (C146, a count says what it counts), where
    /// `intent 33` reads as a count nobody can name.
    pub(crate) fn parts(&self) -> [BasisPart; 16] {
        let part = |key, name, value: String, in_line| BasisPart {
            key,
            name,
            value,
            in_line,
        };
        let n = |v: u32| v.to_string();
        [
            part("store", "store", self.store.clone(), true),
            part("account", "account", self.account.clone(), false),
            part("build", "build", self.build.clone(), true),
            part(
                "snapshot.response",
                "snapshot",
                self.snapshot.response.to_string(),
                true,
            ),
            part("snapshot.at", "recorded", utc(self.snapshot.at), false),
            part(
                "snapshot.facts_version",
                "facts v",
                self.snapshot.facts_version.to_string(),
                true,
            ),
            part(
                "intent",
                "prices and policy revision",
                self.intent.to_string(),
                true,
            ),
            part("derivation", "derivation", n(self.derivation), true),
            part("classes", "classes v", n(self.classes), true),
            part("categories", "categories v", n(self.categories), true),
            part(
                "beast_colours",
                "beast colours v",
                n(self.beast_colours),
                true,
            ),
            part("totals", "totals v", n(self.totals), true),
            part("defences", "defences v", n(self.defences), true),
            part("properties", "properties v", n(self.properties), true),
            part("currency", "currency v", n(self.currency), true),
            part("notes", "notes v", n(self.notes), true),
        ]
    }

    /// What differs between this basis and another, each part named
    /// with both its values: what a refusal across a change says.
    pub fn against(&self, now: &Basis) -> String {
        self.parts()
            .iter()
            .zip(now.parts().iter())
            .filter(|(then, now)| then.value != now.value)
            .map(|(then, now)| format!("{} then, {} now", then.said(), now.said()))
            .collect::<Vec<_>>()
            .join("; ")
    }
}

/// Where an item sits, by name and id. A key added here is added to
/// `answer::PlaceRead` too, which reads a row's place back and refuses
/// any key it does not list; `c204_a_rows_place_read_back_is_a_scope_place`
/// builds one with every key set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Place {
    pub realm: String,
    pub league: Option<String>,
    /// `stash` or `character`.
    pub kind: String,
    pub id: String,
    /// The location's name as GGG gives it, or none where it gives no
    /// text: a unique tab's page comes with an empty name, or with the
    /// ` (Remove-only)` mark alone, and is shown by its id (C53: every
    /// nothing says which nothing).
    pub name: Option<String>,
    /// GGG's `type` of the tab, verbatim, as the store's read hands it
    /// over (C108); a substash's own, or its tab's where it has none; a
    /// character has none (the field `tab.type`, V10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tab_type: Option<String>,
    /// A substash's tab.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<Named>,
    pub container: Option<String>,
    /// The item this one is socketed in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub socketed_in: Option<Named>,
    /// Where in a tab or a character's inventory the item sits: GGG's
    /// cell, so a reader can say where to pick it up (without it, a reader
    /// found it in the body alone). None on a worn item or a socketed one,
    /// whose place is its slot or its holder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell: Option<crate::derive::Cell>,
    /// When the location the item sits in was last fetched — a tab's, a
    /// page's, a character's — so a reader can say how old the place is
    /// (C118); none where the store holds no fetch of it.
    pub fetched_at: Option<i64>,
    /// C53: `fetched_at` in words at the answer's time (`6d ago`,
    /// `never`), said by the answer that holds the place, absent from a
    /// place no answer has aged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetched_at_age: Option<String>,
    /// Whether the tab is public — GGG's `metadata.public` as the listing
    /// state reads it, a substash's its tab's (C117, C80): none on a
    /// character's item, and on an item no listing state lists (a removed
    /// one, or one whose league none covers). The field `tab.public`; no
    /// row prints it unless a term asks.
    #[serde(skip)]
    pub public: Option<bool>,
    /// Whether the tab's name ends with GGG's ` (Remove-only)` mark (C117,
    /// N47), a substash's its tab's: none on a character's item. The field
    /// `tab.remove_only`.
    #[serde(skip)]
    pub remove_only: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Named {
    pub id: String,
    pub name: Option<String>,
}

/// One item as the structs say it: what the body says, where it is,
/// what the class table says of it, what the category ids answer of it,
/// and what the listing state prices it at. What the reference holds
/// each item as, and what a corpus's item is read back to and compared
/// by ([`ItemRef`]'s `held`); no corpus holds one.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Held {
    item: Item,
    place: Place,
    class: Classed,
    category: Category,
    price: Priced,
    /// What the seller's item search on the trade site shows of it, as
    /// the plan's rule answered over the listing state's reading of its
    /// place and its own facts (C117, `price.rs`): the field `site`.
    site: price::Sited,
    /// The body's raw note as the store's read handed it over (C108):
    /// what the listing state reads the price from (`price.rs`), kept
    /// beside the item and out of every answer, which says the note
    /// through its derived field.
    note: Option<String>,
    /// The body carries a `note` that is no string.
    note_unread: bool,
}

impl Held {
    /// A held item of its parts: what an item reads back as.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        item: Item,
        place: Place,
        class: Classed,
        category: Category,
        price: Priced,
        site: price::Sited,
        note: Option<String>,
        note_unread: bool,
    ) -> Held {
        Held {
            item,
            place,
            class,
            category,
            price,
            site,
            note,
            note_unread,
        }
    }

    /// Whether two held items say the same, bit for bit: equal, and their
    /// kept bytes and their price's amount equal, which `==` on a number
    /// is not where it is `-0.0` or a NaN. What a reference is compared by
    /// ([`Corpus::unlike`]).
    pub(crate) fn same(&self, other: &Held) -> bool {
        let bits = |held: &Held| {
            let amount = match &held.price {
                Priced::Is(price) => price.amount.map(f64::to_bits),
                _ => None,
            };
            let kept = Kept {
                item: held.item.clone(),
                class: held.class.clone(),
                category: held.category.clone(),
                note: held.note.clone(),
                note_unread: held.note_unread,
            };
            (kept::encode(&[kept]), amount)
        };
        self == other && bits(self) == bits(other)
    }

    /// What the join made of the item set in place: its price, its tab's
    /// `public` and what the item search shows of it.
    pub(crate) fn joined(&mut self, joined: price::Joined) {
        let price::Joined {
            price,
            public,
            site,
        } = joined;
        (self.price, self.place.public, self.site) = (price, public.flag(), site);
    }
}

impl Place {
    /// C53 (an age the text prints stands in words beside its epoch):
    /// the place with its fetch's age said at `now`, the answer's time.
    pub fn aged(&mut self, now: i64) {
        self.fetched_at_age = Some(age::ago(now, self.fetched_at));
    }
}

#[derive(Debug)]
pub struct Corpus {
    pub basis: Basis,
    pub account_name: Option<String>,
    pub realm: Realm,
    pub coverage: Coverage,
    /// Which items it holds: the live ones, every item with the removed
    /// marked, or the removed alone (the module doc).
    pub membership: Membership,
    /// The ids the scope held and no item of this corpus answers to: under
    /// `live`, an item removed and a tab or a character retired; under
    /// `all` and `removed`, where the removed items are rows, the retired
    /// locations alone. Each with what it was and when it left; never an id that is
    /// also a live location's, and the latest time where two rows share
    /// one. What an `id:` that matches nothing is looked up in.
    pub(crate) gone: Gone,
    /// Its items in the normal form (`form.rs`), their prices joined,
    /// and shared from then on: a corpus hands its items out through the
    /// handles and changes none of them.
    pub(crate) form: form::Form,
    /// The realm's location lists, each with its realm, its league
    /// (`None`: the character list) and when it was last seen.
    pub(crate) listings: Vec<ListingSeen>,
    /// C188: per realm in scope, the game its live characters state
    /// ([`acquisition_store::GameSeen`]), as the store read it.
    pub(crate) games: Vec<GameSeen>,
    /// The location table: a row for each location the header lists,
    /// by its number ([`Table`]).
    pub(crate) table: Table,
    /// Where each item lies in the corpus's order, sorted by its id and
    /// then by where it lies, so the first of an id held twice is the
    /// first found ([`Corpus::held`]; the corpus layout's decision 7). A
    /// function of the items, made at its first use, and so no part of a
    /// corpus's equality.
    ids: OnceLock<Box<[u32]>>,
    /// The scope's live locations, each by its number in the location
    /// table, which holds its live items, in the store's order: what the
    /// coverage of a set of places is derived from (C162), as the scope's
    /// is.
    pub(crate) locations: Vec<usize>,
    /// How a live corpus made each of its holdings ([`Made`]), which the
    /// next corpus is made from ([`Corpus::advance`]): none under `all`
    /// or `removed` and in the reference. What the corpus holds is its
    /// items, and this says only how they came to be, so it is no part
    /// of a corpus's equality.
    made: Option<Made>,
}

/// How a live corpus made each holding, a holding of no items among
/// them, by its location's number in the location table, which says its
/// place (the corpus layout's decision 11); and the intent's rows the
/// join priced with. What [`Corpus::advance`] asks before it carries a
/// holding.
#[derive(Debug)]
struct Made {
    holdings: Box<[Option<MadeHolding>]>,
    rows: price::FrameRows,
}

/// How one holding was made: the store's digest of the rows its items
/// were read under, none where it was not settled; whether every item
/// socketed in it was named from its own items; and what its prices
/// rested on, none where no frame took it. Its kept key is the digest's
/// with the build and the location's coordinate and league (`kept::key`),
/// which the table says, so the digest stands for it.
#[derive(Debug, Clone, Copy)]
struct MadeHolding {
    digest: Option<Digest>,
    within: bool,
    priced: Option<price::Rested>,
}

/// A digest of 64 lowercase hex digits as its 32 bytes: a holding's whose
/// digest is any other text is held as unsettled, and is never carried,
/// so it is read again, as every load reads it.
type Digest = [u8; 32];

/// What a set of places holds of a corpus (C204), resolved once and the
/// one source of everything an answer says of its scope: the items lying
/// in them — each place's own and a tab's pages' — as indexes into the
/// corpus's items in its order, each once; the live locations they are,
/// in the store's order, each by its place in [`Corpus::locations`],
/// whose coverage and listing age the scope block is
/// ([`Corpus::coverage_of`]); and whether each place is held: the corpus
/// holds an item at, or a live location of, the place or one of its
/// pages, whatever the membership (a tab its listing retired is held
/// where its pages' items answer).
#[derive(Debug, Default)]
pub(crate) struct Within {
    pub at: Vec<usize>,
    pub locations: Vec<usize>,
    pub held: Vec<bool>,
}

impl Corpus {
    /// When the oldest of the lists a query over `league` reads was last
    /// seen: that league's tab list, any case, and the character list;
    /// `None` where no list names the league.
    pub fn list_seen_in(&self, league: &str) -> Option<i64> {
        self.listings
            .iter()
            .filter(|l| {
                l.league
                    .as_deref()
                    .is_none_or(|of| crate::bind::folded(of) == crate::bind::folded(league))
            })
            .map(|l| l.fetched_at)
            .min()
    }
}

/// The reference every corpus the tests are handed is held to
/// ([`Corpus::derived_fresh`]; the corpus layout's decision 1): a corpus
/// but its items, and each item as the structs deriving gave it, its
/// place, class, category, price and what the site shows beside it. It
/// holds no table, so a corpus whose tables lose anything is unequal to
/// it.
#[derive(Debug)]
pub struct Reference {
    corpus: Corpus,
    items: Vec<Held>,
}

impl Reference {
    /// What differs between `corpus` and this, the first thing named:
    /// none where they are equal.
    pub fn unlike(&self, corpus: &Corpus) -> Option<String> {
        corpus.unlike(&self.corpus, self.items.iter().map(Cow::Borrowed))
    }

    /// Each item's id, in the order it holds them.
    pub fn ids(&self) -> impl ExactSizeIterator<Item = &str> + '_ {
        self.items.iter().map(|held| held.item.facts.id.as_str())
    }

    /// Whether `item` reads back as the item at `at` says.
    pub fn holds(&self, at: usize, item: ItemRef<'_>) -> bool {
        self.items
            .get(at)
            .is_some_and(|held| held.same(&item.held()))
    }
}

impl Corpus {
    /// What differs between this corpus and `other`, its items given apart
    /// as held items, the first thing named: none where they are equal.
    /// Beside the items every field is compared, the index of ids, a
    /// function of the items, and how it was made aside; every field is
    /// named, so one added is compared or set aside here before it
    /// compiles. The items are equal where each reads back as the other
    /// says, in order ([`Held::same`]), whatever tables hold them (the
    /// corpus layout's decision 8).
    fn unlike<'h>(
        &self,
        other: &Corpus,
        items: impl ExactSizeIterator<Item = Cow<'h, Held>>,
    ) -> Option<String> {
        let Corpus {
            basis,
            account_name,
            realm,
            coverage,
            membership,
            gone,
            form: _,
            listings,
            games,
            table,
            ids: _,
            locations,
            made: _,
        } = self;
        let beside = [
            ("basis", *basis == other.basis),
            ("account name", *account_name == other.account_name),
            ("realm", *realm == other.realm),
            ("coverage", *coverage == other.coverage),
            ("membership", *membership == other.membership),
            ("what left", *gone == other.gone),
            ("listings", *listings == other.listings),
            ("games", *games == other.games),
            ("location table", *table == other.table),
            ("locations", *locations == other.locations),
        ];
        if let Some((name, _)) = beside.iter().find(|(_, same)| !same) {
            return Some(format!("its {name} differs"));
        }
        if self.items().len() != items.len() {
            return Some(format!(
                "it holds {} items where the other holds {}",
                self.items().len(),
                items.len()
            ));
        }
        self.items()
            .zip(items)
            .enumerate()
            .find_map(|(at, (item, other))| {
                let read = item.held();
                (!read.same(&other)).then(|| {
                    format!("its item at {at} reads back as\n{read:#?}\nwhere the other holds\n{other:#?}")
                })
            })
    }
}

/// Two corpora are equal where everything they hold is, each item read
/// back (`Corpus::unlike`).
impl PartialEq for Corpus {
    fn eq(&self, other: &Corpus) -> bool {
        self.unlike(other, other.items().map(|item| Cow::Owned(item.held())))
            .is_none()
    }
}

/// A corpus is its reference's where it holds what that says
/// (`Corpus::unlike`).
impl PartialEq<Reference> for Corpus {
    fn eq(&self, other: &Reference) -> bool {
        other.unlike(self).is_none()
    }
}

/// The ids the scope held and no item answers to, each with what it was
/// and when it left (`Corpus::gone`): rows sorted by id, read by a
/// binary search (the corpus layout's decision 7).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Gone(Box<[(Box<str>, Left)]>);

impl Gone {
    /// What `id` was and when it left, none where it is no id that left.
    pub(crate) fn get(&self, id: &str) -> Option<&Left> {
        let at = self.0.binary_search_by(|(have, _)| (**have).cmp(id)).ok()?;
        Some(&self.0[at].1)
    }

    pub(crate) fn contains_key(&self, id: &str) -> bool {
        self.get(id).is_some()
    }
}

/// What an id that left was, and when it left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Left {
    /// `item`, `stash` or `character`, as the store spells them.
    pub kind: String,
    pub removed_at: i64,
}

pub(crate) type Coordinate = (String, String, String, Option<String>);

pub(crate) fn coordinate(realm: &str, kind: &str, id: &str, league: Option<&str>) -> Coordinate {
    // a tab's coordinate carries its league; a character's is its realm's
    let league = (kind == "stash").then(|| league.unwrap_or_default().to_string());
    (realm.to_string(), kind.to_string(), id.to_string(), league)
}

/// One row of the location table: a location the header lists, said
/// once, with what the corpus holds of it and what an item placed there
/// reads of it (the corpus layout's decision 11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Location {
    /// The header's row, or, for a location the header does not list,
    /// which a read cannot hand over, a row of its coordinate alone.
    pub row: LocationRow,
    /// Whether the header lists it: an item at one it does not carries its
    /// ids and no names (the module doc, "Place is the store's").
    pub listed: bool,
    /// The tab a substash's items sit in, by its number: its parent of its
    /// realm and league, where the table lists it and it is no folder
    /// (`LocationPlace::of`'s `tab`).
    pub tab: Option<usize>,
    /// Where its items lie in the corpus's items: empty where it holds
    /// none. The order lays a location's items together (the module doc,
    /// "The order"), so a place named is read as a range (C204).
    pub range: std::ops::Range<usize>,
    /// A tab's pages, by number: the stash locations whose parent it is,
    /// as an item's place names its tab.
    pub pages: Vec<usize>,
    /// Its place among the scope's live locations
    /// ([`Corpus::locations`]): none where it is retired or of another
    /// realm.
    pub live: Option<usize>,
    /// The live items the read found at it, for the scope's never fetched
    /// by type (C118), whatever the membership.
    pub items: i64,
    /// The reason an unreadable tab type adds to each item's unread
    /// ([`tab_type_unread`]).
    pub unread: Option<Box<Unread>>,
}

/// The location table: a row for each location the header lists, in the
/// header's order, so a location's number is its place in the store's
/// order of locations, by which an answer's span breaks a tie, as the
/// scope's does. Each location is said here once, and everything a
/// corpus keeps of a location is a row or a column by its number (the
/// corpus layout's decision 11). Beside the rows, the one map that finds
/// a number by the hash of a coordinate, and the locations that hold
/// items by where their items start: the items do not lie in the
/// header's order, so where an item lies is found by a search of those,
/// never stored on it. A row whose items lie at a coordinate the header
/// does not list, which a read cannot hand over, follows the header's, by
/// where its items start.
#[derive(Debug, Default)]
pub(crate) struct Table {
    pub rows: Vec<Location>,
    /// Each row's number by the hash of its coordinate, and beside it the
    /// rows whose hash an earlier row's already stood at.
    by_coordinate: HashMap<u64, usize, Fx>,
    collided: Vec<usize>,
    /// The numbers of the rows that hold items, ordered by where their
    /// items start.
    lying: Vec<usize>,
}

/// Two tables are equal where their rows are: the rest is a function of
/// them.
impl PartialEq for Table {
    fn eq(&self, other: &Table) -> bool {
        self.rows == other.rows
    }
}

/// The hasher of the keys an answer looks up by the thousand, a scope's
/// places and their numbers: the multiply and rotate of rustc's FxHash,
/// several times cheaper than the default's SipHash on a short text. The
/// keys are the store's and the request's own, so no hash is chosen
/// against it.
pub(crate) type Fx = std::hash::BuildHasherDefault<FxHasher>;

#[derive(Default)]
pub(crate) struct FxHasher(u64);

impl std::hash::Hasher for FxHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut word = [0u8; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            self.word(u64::from_le_bytes(word));
        }
    }

    // a number is the one word its bytes make, as `write` makes it, and
    // never a loop over them: what an ask's readings are keyed by
    // (`readings.rs`)
    fn write_u32(&mut self, n: u32) {
        self.word(u64::from(n));
    }

    fn write_u64(&mut self, n: u64) {
        self.word(n);
    }

    fn write_usize(&mut self, n: usize) {
        self.word(n as u64);
    }
}

impl FxHasher {
    fn word(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

/// A location's coordinate as a key (C54): a tab's carries its league, a
/// character's is its realm's.
fn key_of<'a>(
    realm: &'a str,
    kind: &'a str,
    id: &'a str,
    league: Option<&'a str>,
) -> (&'a str, &'a str, &'a str, Option<&'a str>) {
    (
        realm,
        kind,
        id,
        (kind == "stash").then(|| league.unwrap_or_default()),
    )
}

impl Location {
    fn key(&self) -> (&str, &str, &str, Option<&str>) {
        let l = &self.row;
        key_of(&l.realm, &l.kind, &l.id, l.league.as_deref())
    }
}

/// A tab's id and its name as a place names it ([`PlaceRef::parent`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TabRef<'a> {
    pub id: &'a str,
    pub name: Option<&'a str>,
}

/// Everything an item placed at a location reads of it, borrowed from the
/// table: what decides whether a holding one corpus made stands in the
/// next ([`Corpus::advance`]).
#[derive(Debug, PartialEq, Eq)]
struct PlaceKey<'a> {
    coordinate: (&'a str, &'a str, &'a str, Option<&'a str>),
    league: Option<&'a str>,
    name: Option<&'a str>,
    tab_type: Option<&'a str>,
    parent: Option<TabRef<'a>>,
    fetched_at: Option<i64>,
    remove_only: Option<bool>,
}

impl Table {
    /// The table of `rows`, in that order, each live where `live` holds
    /// of it: no range yet ([`Table::lay`]).
    fn of(
        rows: impl IntoIterator<Item = LocationRow>,
        live: impl Fn(&LocationRow) -> bool,
    ) -> Table {
        let mut lives = 0..;
        let rows: Vec<Location> = rows
            .into_iter()
            .map(|row| Location {
                live: live(&row).then(|| lives.next()).flatten(),
                row,
                listed: true,
                tab: None,
                range: 0..0,
                pages: Vec::new(),
                items: 0,
                unread: None,
            })
            .collect();
        let mut table = Table {
            by_coordinate: HashMap::with_capacity_and_hasher(rows.len(), Fx::default()),
            rows,
            collided: Vec::new(),
            lying: Vec::new(),
        };
        for number in 0..table.rows.len() {
            table.enter(number);
        }
        for number in 0..table.rows.len() {
            let l = &table.rows[number].row;
            if l.kind != "stash" {
                continue;
            }
            let Some(parent) = l.parent.as_deref() else {
                continue;
            };
            // a tab's parent is its folder: only a substash's parent is
            // where an item sits
            let tab = table
                .number(&l.realm, "stash", parent, l.league.as_deref())
                .filter(|&tab| !is_folder(&table.rows[tab].row));
            // each tab's pages: a stash location whose parent, not itself,
            // is a stash location of its league that is no folder
            if let Some(tab) = tab.filter(|_| parent != l.id) {
                let pages = &mut table.rows[tab].pages;
                if !pages.contains(&number) {
                    pages.push(number);
                }
            }
            table.rows[number].tab = tab;
        }
        for number in 0..table.rows.len() {
            let unread = tab_type_unread_at(
                &table.rows[number].row.kind,
                table.tab_type(number),
                &table.rows[number].row.id,
            );
            table.rows[number].unread = unread.map(Box::new);
        }
        table
    }

    /// The table of the location `kind` `id` of `realm` and `league` as
    /// `header` lists it, and of its tab where it is a substash, with the
    /// location's number there: what a lone item's place reads (`show`).
    pub(crate) fn around(
        header: &CorpusHeader,
        realm: &str,
        league: Option<&str>,
        kind: &str,
        id: &str,
    ) -> (Table, usize) {
        let find = |kind: &str, id: &str| {
            let sought = key_of(realm, kind, id, league);
            header
                .locations
                .iter()
                .find(|l| key_of(&l.realm, &l.kind, &l.id, l.league.as_deref()) == sought)
        };
        let location = find(kind, id);
        let tab = location
            .filter(|l| l.kind == "stash")
            .and_then(|l| l.parent.as_deref())
            .and_then(|parent| find("stash", parent))
            .filter(|tab| location.is_none_or(|l| !std::ptr::eq(l, *tab)));
        let mut table = Table::of(location.into_iter().chain(tab).cloned(), |_| false);
        let number = table.number_or_add(realm, kind, id, league);
        (table, number)
    }

    /// The row `number` entered in the map of coordinates.
    fn enter(&mut self, number: usize) {
        let hash = Fx::default().hash_one(self.rows[number].key());
        match self.by_coordinate.entry(hash) {
            std::collections::hash_map::Entry::Vacant(at) => {
                at.insert(number);
            }
            std::collections::hash_map::Entry::Occupied(_) => self.collided.push(number),
        }
    }

    /// The number of the location `kind` `id` of `realm` and `league`
    /// (a character's league is no part of its coordinate), none where
    /// the table has no row of it.
    pub(crate) fn number(
        &self,
        realm: &str,
        kind: &str,
        id: &str,
        league: Option<&str>,
    ) -> Option<usize> {
        let sought = key_of(realm, kind, id, league);
        let at = |n: &usize| self.rows[*n].key() == sought;
        self.by_coordinate
            .get(&Fx::default().hash_one(sought))
            .filter(|n| at(n))
            .or_else(|| self.collided.iter().find(|n| at(n)))
            .copied()
    }

    /// [`Table::number`], a row of the coordinate alone added where the
    /// header lists none, which a read cannot hand over.
    pub(crate) fn number_or_add(
        &mut self,
        realm: &str,
        kind: &str,
        id: &str,
        league: Option<&str>,
    ) -> usize {
        if let Some(number) = self.number(realm, kind, id, league) {
            return number;
        }
        let number = self.rows.len();
        self.rows.push(Location {
            row: LocationRow {
                realm: realm.to_string(),
                league: (kind == "stash").then(|| league.unwrap_or_default().to_string()),
                kind: kind.to_string(),
                id: id.to_string(),
                parent: None,
                name: String::new(),
                tab_type: None,
                listed_at: None,
                fetched_at: None,
                removed_at: None,
                items_digest: None,
            },
            listed: false,
            tab: None,
            range: 0..0,
            pages: Vec::new(),
            live: None,
            items: 0,
            unread: tab_type_unread_at(kind, None, id).map(Box::new),
        });
        self.enter(number);
        number
    }

    /// The rows' ranges laid: each location that holds items with where
    /// they lie, in the corpus's order, so a row the header does not list
    /// follows its own by where its items start.
    fn lay(&mut self, ranges: impl IntoIterator<Item = (usize, std::ops::Range<usize>)>) {
        for (number, range) in ranges {
            self.rows[number].range = range;
        }
        let mut lying: Vec<usize> = Vec::with_capacity(self.rows.len());
        lying.extend((0..self.rows.len()).filter(|&n| !self.rows[n].range.is_empty()));
        lying.sort_by_key(|&n| self.rows[n].range.start);
        self.lying = lying;
    }

    /// The number of the location the item at `at` lies in: every item
    /// lies in one row's range.
    pub(crate) fn lying_in(&self, at: usize) -> usize {
        self.lying[self
            .lying
            .partition_point(|&n| self.rows[n].range.end <= at)]
    }

    /// `at`, indexes into the corpus's items in ascending order, as a
    /// scope's and its matches are, cut into a run for each location they
    /// lie in, each with that location's number.
    pub(crate) fn by_location<'a>(
        &'a self,
        at: &'a [usize],
    ) -> impl Iterator<Item = (usize, &'a [usize])> + 'a {
        let mut rest = at;
        std::iter::from_fn(move || {
            let &first = rest.first()?;
            let number = self.lying_in(first);
            let range = &self.rows[number].range;
            let run = rest.partition_point(|at| *at < range.end);
            let (run, after) = rest.split_at(run);
            rest = after;
            Some((number, run))
        })
    }

    /// The header's row of the location `number`, where it lists one.
    #[inline]
    fn listed(&self, number: usize) -> Option<&LocationRow> {
        let location = &self.rows[number];
        location.listed.then_some(&location.row)
    }

    /// The location's name as GGG gives it ([`Place::name`]).
    #[inline]
    pub(crate) fn name(&self, number: usize) -> Option<&str> {
        self.listed(number)
            .filter(|l| location_name(&l.name).is_some())
            .map(|l| l.name.as_str())
    }

    /// GGG's `type` of the tab, or of a substash's tab ([`Place::tab_type`]).
    #[inline]
    pub(crate) fn tab_type(&self, number: usize) -> Option<&str> {
        self.listed(number)
            .filter(|l| l.kind == "stash")
            .and_then(|l| l.tab_type.as_deref())
            .or_else(|| {
                self.rows[number]
                    .tab
                    .and_then(|tab| self.rows[tab].row.tab_type.as_deref())
            })
    }

    /// A substash's tab ([`Place::parent`]).
    #[inline]
    pub(crate) fn parent(&self, number: usize) -> Option<TabRef<'_>> {
        self.rows[number].tab.map(|tab| {
            let l = &self.rows[tab].row;
            TabRef {
                id: &l.id,
                name: location_name(&l.name).map(|_| l.name.as_str()),
            }
        })
    }

    /// When the location was last fetched ([`Place::fetched_at`]).
    #[inline]
    pub(crate) fn fetched_at(&self, number: usize) -> Option<i64> {
        self.listed(number).and_then(|l| l.fetched_at)
    }

    /// Whether the tab's name carries the remove-only mark
    /// ([`Place::remove_only`]).
    #[inline]
    pub(crate) fn remove_only(&self, number: usize) -> Option<bool> {
        self.listed(number).filter(|l| l.kind == "stash").map(|l| {
            let named = self.rows[number].tab.map_or(l, |tab| &self.rows[tab].row);
            named.name.trim_end().ends_with(REMOVE_ONLY)
        })
    }

    /// The reason an unreadable tab type adds to each item's unread.
    #[inline]
    pub(crate) fn unread(&self, number: usize) -> Option<&Unread> {
        self.rows[number].unread.as_deref()
    }

    /// Everything an item placed at `number` reads of it.
    fn place_key(&self, number: usize) -> PlaceKey<'_> {
        PlaceKey {
            coordinate: self.rows[number].key(),
            league: self.rows[number].row.league.as_deref(),
            name: self.name(number),
            tab_type: self.tab_type(number),
            parent: self.parent(number),
            fetched_at: self.fetched_at(number),
            remove_only: self.remove_only(number),
        }
    }

    /// Whether the location at `number` here and at `then` of `earlier`
    /// is under one kept key but for its digest: its coordinate and its
    /// league, which a character's rows are joined to and do not hold
    /// (`kept::key`).
    fn keyed_alike(&self, number: usize, earlier: &Table, then: usize) -> bool {
        let (now, then) = (&self.rows[number], &earlier.rows[then]);
        now.key() == then.key() && now.row.league == then.row.league
    }

    /// Whether an item reads alike placed at `number` here and at `then`
    /// of `earlier`.
    fn places_alike(&self, number: usize, earlier: &Table, then: usize) -> bool {
        self.place_key(number) == earlier.place_key(then)
    }
}

pub(crate) type Locations<'a> = HashMap<Coordinate, &'a LocationRow>;

pub(crate) fn locations(header: &CorpusHeader) -> Locations<'_> {
    header
        .locations
        .iter()
        .map(|l| (coordinate(&l.realm, &l.kind, &l.id, l.league.as_deref()), l))
        .collect()
}

/// The cell an item's place gives it, from the item's own facts alone: a
/// tab's, or a character's inventory's; a worn or socketed item's place
/// is its slot or its holder, and has none. So a location's items are put
/// in the order they lie in before any header is read (`gather_kept`).
pub(crate) fn cell_of(item: &crate::derive::Item) -> Option<crate::derive::Cell> {
    let facts = &item.facts;
    cell_at(
        item.cell,
        facts.socketed_in.is_some(),
        &facts.location_kind,
        facts.container.as_deref(),
    )
}

/// [`cell_of`] of an item's parts: the cell its body names, whether it
/// is socketed, its location's kind and its container. The one rule.
pub(crate) fn cell_at(
    cell: Option<crate::derive::Cell>,
    socketed: bool,
    kind: &str,
    container: Option<&str>,
) -> Option<crate::derive::Cell> {
    cell.filter(|_| !socketed && (kind == "stash" || container == Some("inventory")))
}

/// The place with its item's cell ([`cell_of`]).
pub(crate) fn celled(mut place: Place, item: &crate::derive::Item) -> Place {
    place.cell = cell_of(item);
    place
}

/// One row of the store's read as the deriver's facts and the item's
/// place, by name and id. What an item is socketed in is named by
/// [`Corpus::load`], which holds every item.
pub(crate) fn placed(index: &Locations<'_>, row: CorpusItem) -> (Facts, Place) {
    let facts = facts_of(row);
    let place = place_of(index, &facts);
    (facts, place)
}

/// An item's place under the header `index` is of, from the facts its
/// row gave: made at every read, and never kept (`kept.rs`), since a
/// listing changes it and moves no item row. Its location's part is
/// [`LocationPlace`]'s, the one reading of the header.
pub(crate) fn place_of(index: &Locations<'_>, row: &Facts) -> Place {
    LocationPlace::of(
        index,
        &row.realm,
        row.league.as_deref(),
        &row.location_kind,
        &row.location_id,
    )
    .place(row.container.clone(), row.socketed_in.clone())
}

/// What the header says of one location, read once: everything of an
/// item's [`Place`] but its container, what it is socketed in and its
/// cell, which are the item's own. A live load makes one per location and
/// places each of its items through it (`gather_kept`); [`place_of`]
/// makes one per item. Two are equal where every item placed through
/// them would be: what a holding carried from one corpus into the next
/// must hold ([`Corpus::advance`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LocationPlace {
    realm: String,
    league: Option<String>,
    kind: String,
    id: String,
    name: Option<String>,
    tab_type: Option<String>,
    parent: Option<Named>,
    fetched_at: Option<i64>,
    remove_only: Option<bool>,
}

impl LocationPlace {
    /// The location `kind` `id` of `realm` and `league` as the header
    /// `index` is of names it: a page's tab where it is a substash's, and
    /// when the location itself was last fetched.
    pub(crate) fn of(
        index: &Locations<'_>,
        realm: &str,
        league: Option<&str>,
        kind: &str,
        id: &str,
    ) -> LocationPlace {
        let at = |kind: &str, id: &str| index.get(&coordinate(realm, kind, id, league)).copied();
        let location = at(kind, id);
        let tab = location
            .filter(|l| l.kind == "stash")
            .and_then(|l| l.parent.as_deref())
            .and_then(|parent| at("stash", parent))
            // a tab's parent is its folder: only a substash's parent is
            // where an item sits
            .filter(|p| !is_folder(p));
        LocationPlace {
            realm: realm.to_string(),
            league: league.map(str::to_string),
            kind: kind.to_string(),
            id: id.to_string(),
            name: location.and_then(|l| location_name(&l.name)),
            tab_type: location
                .filter(|l| l.kind == "stash")
                .and_then(|l| l.tab_type.clone())
                .or_else(|| tab.and_then(|t| t.tab_type.clone())),
            // the parent's name by the store's one rule, as the scope names it
            parent: tab.map(|p| Named {
                id: p.id.clone(),
                name: location_name(&p.name),
            }),
            fetched_at: location.and_then(|l| l.fetched_at),
            remove_only: location
                .filter(|l| l.kind == "stash")
                .map(|l| tab.unwrap_or(l).name.trim_end().ends_with(REMOVE_ONLY)),
        }
    }

    /// An item's place here, with its container and what it is socketed
    /// in, by id: no cell, which [`celled`] gives, no name of its holder,
    /// which the corpus gives, and no `public`, which the price's join
    /// gives.
    pub(crate) fn place(&self, container: Option<String>, socketed_in: Option<String>) -> Place {
        Place {
            realm: self.realm.clone(),
            league: self.league.clone(),
            kind: self.kind.clone(),
            id: self.id.clone(),
            name: self.name.clone(),
            tab_type: self.tab_type.clone(),
            parent: self.parent.clone(),
            container,
            socketed_in: socketed_in.map(|id| Named { id, name: None }),
            cell: None,
            fetched_at: self.fetched_at,
            fetched_at_age: None,
            // joined with the price, from the listing state (`Corpus::read`)
            public: None,
            remove_only: self.remove_only,
        }
    }
}

/// One row of the store's read as the deriver's facts.
pub(crate) fn facts_of(row: CorpusItem) -> Facts {
    Facts {
        id: row.id,
        realm: row.realm,
        league: row.league,
        location_kind: row.location_kind,
        location_id: row.location_id,
        container: row.container,
        socketed_in: row.socketed_in,
        first_seen: row.first_seen,
        first_seen_age: None,
        last_seen: row.last_seen,
        last_seen_age: None,
        removed_at: row.removed_at,
        removed_at_age: None,
    }
}

impl Basis {
    /// The basis of what one read of `store` handed over, with the intent
    /// revision the prices were read at.
    pub(crate) fn of(store: &Store, header: &CorpusHeader, intent: i64) -> Basis {
        Basis {
            store: store_name(store),
            account: header.account_uuid.clone(),
            build: env!("ACQ_SEARCH_BUILD").to_string(),
            snapshot: header.revision,
            derivation: DERIVATION,
            classes: CLASS_TABLE_VERSION,
            categories: CATEGORY_TABLE_VERSION,
            beast_colours: COLOUR_TABLE_VERSION,
            totals: TOTALS_TABLE_VERSION,
            defences: DEFENCE_TABLE_VERSION,
            properties: PROPERTY_TABLE_VERSION,
            intent,
            currency: CURRENCY_TABLE_VERSION,
            notes: NOTE_PARSER_VERSION,
        }
    }
}

/// The store's name in a basis: twelve hex digits of the SHA-256 of its
/// file's canonical path (the module doc), read from no row.
fn store_name(store: &Store) -> String {
    use sha2::{Digest as _, Sha256};
    let path = store.path();
    let path = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let digest = Sha256::digest(path.as_os_str().as_encoded_bytes());
    digest.iter().take(6).map(|b| format!("{b:02x}")).collect()
}

/// The class table, or the error a build whose table does not load
/// answers with (`class.rs`).
pub(crate) fn class_table() -> Result<&'static ClassTable, SearchError> {
    class::table().map_err(|e| SearchError::scope("class_table", e.to_string()))
}

/// The category tables, or the error a build whose tables do not load
/// answers with (`category.rs`).
pub(crate) fn category_tables() -> Result<&'static category::Tables, SearchError> {
    category::tables().map_err(|e| SearchError::scope("category_table", e.to_string()))
}

/// The totals table, or the error a build whose table does not load
/// answers with (`totals.rs`).
pub(crate) fn totals_table() -> Result<&'static TotalsTable, SearchError> {
    totals::table().map_err(|e| SearchError::scope("totals_table", e.to_string()))
}

/// The defence table, or the error a build whose table does not load
/// answers with (`defences.rs`).
pub(crate) fn defence_table() -> Result<&'static defences::DefenceTable, SearchError> {
    defences::table().map_err(|e| SearchError::scope("defence_table", e.to_string()))
}

/// The property table, or the error a build whose table does not load
/// answers with (`properties.rs`).
pub(crate) fn property_table() -> Result<&'static properties::PropertyTable, SearchError> {
    properties::table().map_err(|e| SearchError::scope("property_table", e.to_string()))
}

/// Where a load's time went, in buckets that share no time: what
/// `examples/ask-split.rs` prints beside an ask's evaluation and its
/// serialization. A load handed one adds to it, over every read a moving
/// store makes it repeat; a load handed none reads no clock, so the split
/// costs nothing unasked. What no bucket names — the header's read, the
/// tables' checks, the revisions read again — is the whole's remainder.
#[derive(Debug, Clone, Copy, Default)]
pub struct Split {
    /// The store's stepping of the corpus rows: each row read and handed
    /// over.
    pub rows: Duration,
    /// An item made from its row: its place, its body derived, its cell;
    /// and a derived location's items put in the order they lie in.
    pub derive: Duration,
    /// Its class and its category.
    pub class: Duration,
    /// What follows the rows: the pages, what left and the coverage; the
    /// reference's passes over every item besides (the socketed names,
    /// the order, the ranges, the ids).
    pub after_rows: Duration,
    /// The pricing's reads of the store and the intent file.
    pub pricing_read: Duration,
    /// The pricing's resolution: each item's listing state, read as a
    /// price.
    pub pricing_resolve: Duration,
    /// Each location's placement: a carried one's own where its prices
    /// stand, else one made of the header's reading, the names of its
    /// items socketed elsewhere and its column of prices.
    pub pricing_put: Duration,
    /// The kept file's read: the store's call from its start to its
    /// return, less the time inside each hit it handed over, at any
    /// number of workers.
    pub kept_read: Duration,
    /// The decode as the caller's thread pays for it, a location's body
    /// made of its block, and a derived location's made a body of its
    /// items (the sockets within the location named) and its block
    /// written. On the caller's thread that is each hit decoded and
    /// made. On workers it is each hit's copy and its hand-over, a wait
    /// for a worker to take one included, each body made of what a worker
    /// handed back, and from the store's return to the last worker's end,
    /// whether or not any had bytes left: what the workers decoded beside
    /// the read is on no bucket, since it took none of the caller's
    /// time.
    pub kept_decode: Duration,
    /// What is left of placing on the caller's thread once each body is
    /// made where it is decoded: each location's header read once, and
    /// whether an earlier corpus's items stand for it; the locations
    /// ordered, their ranges, and the items socketed in another
    /// location's named.
    pub placing: Duration,
    /// What this read derived, kept.
    pub kept_write: Duration,
    /// How many item rows the store handed a read through the kept form:
    /// none where every location's key stood.
    pub rows_read: usize,
    /// How many locations it derived from their rows.
    pub locations_derived: usize,
    /// How many locations it asked of the kept file: every one with a key
    /// but those an earlier corpus's items stood for.
    pub holdings_asked: usize,
    /// How many locations an advance carried from the earlier corpus, their
    /// prices with them ([`Corpus::advance`]).
    pub holdings_carried: usize,
    /// How many locations whose items an advance took from the earlier
    /// corpus it priced again, since what their prices rested on moved.
    pub holdings_repriced: usize,
    /// The most workers any read of the load had for the kept bytes,
    /// whether or not the kept file handed it any: one where they were
    /// decoded on the caller's thread, none where nothing was asked of
    /// the kept file.
    pub workers: usize,
}

/// When a bucket of a held split started; none, and no clock read, where
/// no split is held.
pub(crate) fn started(split: &Option<&mut Split>) -> Option<Instant> {
    split.as_ref().map(|_| Instant::now())
}

/// The time since `started` added to the bucket `at` picks, where a split
/// is held.
pub(crate) fn stopped(
    split: &mut Option<&mut Split>,
    at: fn(&mut Split) -> &mut Duration,
    started: Option<Instant>,
) {
    if let (Some(split), Some(started)) = (split, started) {
        *at(split) += started.elapsed();
    }
}

/// `f`, its time added to the bucket `at` picks where a split is held;
/// where none is, `f` alone, and no clock is read.
pub(crate) fn timed<T>(
    split: &mut Option<&mut Split>,
    at: fn(&mut Split) -> &mut Duration,
    f: impl FnOnce() -> T,
) -> T {
    let from = started(split);
    let out = f();
    stopped(split, at, from);
    out
}

/// What a read made of the store's rows beside its items: what the
/// corpus says of them beside the header and the location table, whose
/// ranges and live items the read laid. A read through the normal form
/// makes it with the form ([`Laid`]); the reference by its passes over
/// every item ([`laid`]). [`assemble`] reads none of the items.
struct Gathered {
    /// How many items the read holds.
    count: usize,
    /// Under `removed`, the live items the read handed over: counted for
    /// the scope block and never derived.
    passed_over: usize,
    /// Where each item lies by its id, where the read made it.
    ids: OnceLock<Box<[u32]>>,
    /// How many of the items are removed, and the leagues those sit in.
    removed: usize,
    removed_leagues: Vec<String>,
}

/// A read's items in the normal form, before their prices (`form.rs`):
/// the tables, and each location that holds items in the corpus's order
/// ([`Lying`]); under a live read, each holding as it was placed.
struct Laid {
    tables: form::Tables,
    lying: Vec<Lying>,
    placed: Option<Vec<Placed>>,
}

/// One location that holds items, as a read lays it: its body, made by
/// this read or carried with its placement from an earlier corpus that
/// shares it; its number in the location table; and the names its items
/// socketed in another location's item take, by where they lie.
struct Lying {
    body: Arc<form::Body>,
    carried: Option<Arc<form::Placement>>,
    location: usize,
    elsewhere: Box<[(u32, Option<String>)]>,
}

impl Laid {
    /// Each item socketed in an item of another location named from the
    /// whole read: its holder is the first item of that id in the
    /// corpus's order, under a live read, or the last that is socketed in
    /// none, under `all` and `removed` (where every socketed item asks),
    /// as the reference names them ([`name_sockets`]). An item a holder
    /// is socketed in itself, or none found, names none.
    fn name_elsewhere(&mut self, last_unsocketed: bool) {
        let tables = &self.tables;
        let mut wanted: HashMap<String, Option<(usize, u32)>> = HashMap::new();
        for lying in &self.lying {
            for row in 0..lying.body.fixed.len() as u32 {
                if lying.body.rare(row).holder.is_none()
                    && let Some(id) = handle::socketed_in(tables, &lying.body, row)
                {
                    wanted.insert(id.to_string(), None);
                }
            }
        }
        if wanted.is_empty() {
            return;
        }
        for (n, lying) in self.lying.iter().enumerate() {
            for row in 0..lying.body.fixed.len() as u32 {
                let body = handle::BodyRef::bare(tables, &lying.body, row);
                if last_unsocketed && body.is_socketed() {
                    continue;
                }
                if let Some(found) = wanted.get_mut(&*body.id().text())
                    && (last_unsocketed || found.is_none())
                {
                    *found = Some((n, row));
                }
            }
        }
        let names: Vec<Vec<(u32, Option<String>)>> = self
            .lying
            .iter()
            .map(|lying| {
                (0..lying.body.fixed.len() as u32)
                    .filter(|&row| lying.body.rare(row).holder.is_none())
                    .filter_map(|row| {
                        let id = handle::socketed_in(tables, &lying.body, row)?;
                        let name = wanted
                            .get(id)
                            .copied()
                            .flatten()
                            .map(|(n, at)| handle::BodyRef::bare(tables, &self.lying[n].body, at))
                            .filter(|holder| !holder.is_socketed())
                            .and_then(handle::BodyRef::holder_name);
                        Some((row, name))
                    })
                    .collect()
            })
            .collect();
        for (lying, names) in self.lying.iter_mut().zip(names) {
            if !names.is_empty() {
                lying.elsewhere = names.into_boxed_slice();
            }
        }
    }
}

/// One holding of a live read the location table lists, as it was
/// placed: its location's number; the
/// store's digest of its rows; whether every item socketed in it was named
/// from its own items; where its items lie, an empty range where it holds
/// none, and where among the read's lying locations; and, where an earlier
/// corpus's items stand for it (a candidate), what their prices rested on
/// there.
struct Placed {
    location: usize,
    digest: Option<Digest>,
    within: bool,
    range: std::ops::Range<usize>,
    lying: Option<usize>,
    was: Option<Option<price::Rested>>,
}

/// The realm a read is of: the one named, or the one the store holds, and
/// a refusal where it holds several and none was named.
fn scoped(named: Option<Realm>, header: &CorpusHeader) -> Result<Realm, SearchError> {
    Ok(match named {
        Some(realm) => realm,
        None => match header.realms.as_slice() {
            [] => Realm::All,
            [one] => Realm::One(one.clone()),
            several => {
                return Err(realm_needed(
                    several,
                    header
                        .account_name
                        .as_deref()
                        .unwrap_or(&header.account_uuid),
                ));
            }
        },
    })
}

/// Whether a location of `realm`'s is in the scope of `scope`.
fn in_realm(scope: &Realm, realm: &str) -> bool {
    match scope {
        Realm::One(only) => realm == only,
        Realm::All => true,
    }
}

/// The location table of a read's header (the corpus layout's decision
/// 11): each location it lists, said once, the live ones of the scope's
/// realm numbered among the live; ranges and live items laid by the read.
fn table_of(header: &CorpusHeader, realm: &Realm) -> Table {
    // coverage and the listing states are the live locations': a retired
    // one is in the header only to name what left
    Table::of(header.locations.iter().cloned(), |l| {
        l.removed_at.is_none() && in_realm(realm, &l.realm)
    })
}

/// The corpus of what a read gathered, its items apart: everything made
/// from the header the rows were read under, and so made again at every
/// read, the kept form's included (`kept.rs`), and the leagues its
/// prices are read for. It reads none of the items: what is said of
/// them the read gathered, and laid in `table`. The items are handed to
/// it once priced (`Corpus::read`).
#[allow(clippy::too_many_arguments)]
fn assemble(
    store: &Store,
    header: &CorpusHeader,
    table: Table,
    realm: Realm,
    membership: Membership,
    intent_revision: i64,
    gathered: Gathered,
    split: &mut Option<&mut Split>,
) -> (Corpus, price::Leagues) {
    let Gathered {
        count,
        passed_over,
        ids,
        removed,
        removed_leagues,
    } = gathered;
    let after_rows = started(split);
    let mut locations: Vec<usize> = Vec::with_capacity(table.rows.len());
    locations.extend((0..table.rows.len()).filter(|&n| table.rows[n].live.is_some()));
    let live_rows = || locations.iter().map(|&n| &table.rows[n].row);
    let mut gone: HashMap<&str, Left> = HashMap::new();
    // one lookup per gone id: a store's removed items grow
    // with its age, and a scan of every live location for
    // each made the age a multiplier of the ask (0a)
    let live_ids: HashSet<&str> = live_rows().map(|l| l.id.as_str()).collect();
    let left = header
        .gone
        .iter()
        .map(|g| (&g.realm, &g.kind, &g.id, g.removed_at))
        .chain(
            header
                .locations
                .iter()
                .filter_map(|l| l.removed_at.map(|at| (&l.realm, &l.kind, &l.id, at))),
        );
    for (of, kind, id, removed_at) in left {
        let live = live_ids.contains(id.as_str());
        let later = gone
            .get(id.as_str())
            .is_some_and(|l| l.removed_at >= removed_at);
        if in_realm(&realm, of) && !live && !later {
            gone.insert(
                id.as_str(),
                Left {
                    kind: kind.clone(),
                    removed_at,
                },
            );
        }
    }
    // the leagues the scope's items sit in: under `all`, a
    // league whose every location is retired among them
    let sat_in: Vec<String> = header
        .locations
        .iter()
        .filter(|l| in_realm(&realm, &l.realm))
        .filter_map(|l| l.league.as_deref())
        // a removed character item sits in the league it left in,
        // which its character may have left since
        .chain(removed_leagues.iter().map(String::as_str))
        .collect::<std::collections::BTreeSet<&str>>()
        .into_iter()
        .map(str::to_string)
        .collect();
    let leagues = price::leagues(live_rows());
    let coverage = acquisition_store::coverage::of(
        match &realm {
            Realm::One(only) => RealmScope::One(only),
            Realm::All => RealmScope::All,
        },
        &locations
            .iter()
            .map(|&n| (&table.rows[n].row, table.rows[n].items))
            .collect::<Vec<_>>(),
        &header.listings,
        &header.realms,
        count - removed + passed_over,
    );
    let gone = {
        let mut rows: Vec<(Box<str>, Left)> = gone
            .into_iter()
            .map(|(id, left)| (Box::from(id), left))
            .collect();
        rows.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        Gone(rows.into_boxed_slice())
    };
    let read = (
        Corpus {
            basis: Basis::of(store, header, intent_revision),
            account_name: header.account_name.clone(),
            coverage: Coverage {
                removed: (membership != Membership::Live).then_some(removed),
                leagues: sat_in,
                ..coverage
            },
            listings: header
                .listings
                .iter()
                .filter(|l| in_realm(&realm, &l.realm))
                .cloned()
                .collect(),
            games: header
                .games
                .iter()
                .filter(|g| in_realm(&realm, &g.realm))
                .cloned()
                .collect(),
            realm,
            membership,
            gone,
            // handed over once priced (`Corpus::read`)
            form: form::Form::default(),
            table,
            ids,
            locations,
            // recorded once the prices are joined (`Corpus::read`)
            made: None,
        },
        leagues,
    );
    stopped(split, |s| &mut s.after_rows, after_rows);
    read
}

/// The live items of the scope in the normal form (`form.rs`), each
/// location's made from its kept block where its key stands and derived
/// from its rows where none does (`kept.rs`): the store is asked for the
/// rows of the locations that missed and of no other. What was derived
/// is made a body, and the block written from that body
/// (`form/block.rs`) is pushed onto `keep` under its key, where it has
/// one, for the caller to keep once the facts read has ended; the next
/// read makes the same body of it, which the corpus a test loads from
/// what was kept holds it to (`common::held_to_fresh`). Each location's
/// block is decoded on the workers and made a body on the caller's thread
/// as each is handed back (`kept::decode_each`): no load holds more
/// blocks than the locations in hand. What is left here is the
/// order of locations, their ranges and live items, laid in `table`, and
/// the names of the items socketed in another location's.
///
/// Where `earlier` is a live corpus of this scope, store and account, a
/// location's body is carried where it records one at the same
/// coordinate and league, both digests are present and equal (its kept
/// key stands, [`Table::keyed_alike`]) and every item socketed in it was named from its own items: the body
/// is the earlier corpus's own, and it is asked of neither the kept file
/// nor the rows. Its placement is a candidate too where the table reads
/// its place alike in both ([`Table::places_alike`]); whether its prices
/// stand is the join's to say, once the frames are read
/// (`Corpus::read`). A body carried under a place read otherwise is
/// placed and priced again. The new bodies are made over the earlier
/// corpus's tables, and add at most one segment to them.
#[allow(clippy::too_many_arguments)]
fn gather_kept(
    store: &Store,
    table: &mut Table,
    holdings: &[Holding],
    located: &mut Located<'_>,
    realm: &Realm,
    classes: &ClassTable,
    categories: &category::Tables,
    earlier: Option<&Corpus>,
    workers: Option<usize>,
    split: &mut Option<&mut Split>,
    keep: &mut Vec<acquisition_store::derived::Kept>,
) -> anyhow::Result<(Gathered, Laid)> {
    // no realm named over a store holding one reads every realm, which is
    // that one: the filter then drops nothing
    let mut kept_holdings: Vec<&Holding> = Vec::with_capacity(holdings.len());
    kept_holdings.extend(holdings.iter().filter(|at| in_realm(realm, &at.realm)));
    let holdings = kept_holdings;
    // each location's number, and the earlier corpus's body and placement
    // where they stand for it
    let from = started(split);
    // each holding's location, none where the header lists none: a
    // holding of no items it does not list has no row, and one of items
    // follows the header's, by where its items start
    let mut numbers: Vec<Option<usize>> = holdings
        .iter()
        .map(|at| table.number(&at.realm, &at.kind, &at.id, at.league.as_deref()))
        .collect();
    let digests: Vec<Option<Digest>> = holdings
        .iter()
        .map(|at| at.items_digest.as_deref().and_then(form::Packed::hex))
        .collect();
    let made = earlier.and_then(|earlier| Some((earlier, earlier.made.as_ref()?)));
    // carried: the earlier body, with its placement where the place reads
    // alike; none where it held no items
    type Carried = Option<Option<(Arc<form::Body>, Option<Arc<form::Placement>>)>>;
    type Was = Option<Option<price::Rested>>;
    let (mut carried, mut was): (Vec<Carried>, Vec<Was>) = (0..holdings.len())
        .map(|n| {
            let (Some((earlier, made)), Some(number)) = (made, numbers[n]) else {
                return (None, None);
            };
            let at = holdings[n];
            let Some(then_at) =
                earlier
                    .table
                    .number(&at.realm, &at.kind, &at.id, at.league.as_deref())
            else {
                return (None, None);
            };
            let Some(then) = made.holdings.get(then_at).copied().flatten() else {
                return (None, None);
            };
            // two holdings whose digest is not settled are never equal
            let keyed = then.digest.is_some()
                && then.digest == digests[n]
                && table.keyed_alike(number, &earlier.table, then_at);
            if !(keyed && then.within) {
                return (None, None);
            }
            let alike = table.places_alike(number, &earlier.table, then_at);
            let range = earlier.table.rows[then_at].range.clone();
            let holding = (!range.is_empty()).then(|| {
                let holding = earlier.form.at(range.start).0;
                let placement = alike.then(|| holding.placement.clone());
                (holding.body.clone(), placement)
            });
            (Some(holding), alike.then_some(then.priced))
        })
        .unzip();
    // each location carried has no key: it is asked of nothing
    let keys: Vec<Option<Vec<u8>>> = holdings
        .iter()
        .zip(&carried)
        .map(|(at, carried)| carried.is_none().then(|| kept::key(at)).flatten())
        .collect();
    let none = form::Tables::default();
    let mut making = form::Making::over(made.map_or(&none, |(earlier, _)| &earlier.form.tables));
    stopped(split, |s| &mut s.placing, from);
    // what each location found of its items: its body, none where it holds
    // none
    let mut found: Vec<Option<Option<Arc<form::Body>>>> = holdings.iter().map(|_| None).collect();
    {
        // each location that has a key and no carried items is asked for
        // by its slot and that key: the store hands over the bytes kept
        // under both, and reads no other location's
        let mut slots: Vec<(usize, String)> =
            Vec::with_capacity(keys.iter().filter(|key| key.is_some()).count());
        slots.extend(
            keys.iter()
                .enumerate()
                .filter(|(_, key)| key.is_some())
                .map(|(n, _)| (n, kept::slot(holdings[n]))),
        );
        if let Some(split) = split.as_deref_mut() {
            split.holdings_asked += slots.len();
        }
        let asked = slots
            .iter()
            .filter_map(|(n, slot)| Some((slot.as_str(), keys[*n].as_deref()?)));
        let workers = workers.unwrap_or_else(|| kept::workers_for(slots.len()));
        let from = started(split);
        // the store's call by its own ends, and the time inside each hit:
        // the decode and the making on the caller's thread, the copy and
        // the hand-over on workers
        let mut handing = Duration::ZERO;
        let mut reading = Duration::ZERO;
        let decode = |_: usize, bytes: &[u8], block: &mut form::Block| {
            form::block::decode(bytes, block).is_some()
        };
        // a hit is made a body of the holding its slot was asked for:
        // where a holding before it is carried, the hit's place among the
        // slots is not that holding's
        let took = |asked: usize, block: Option<&form::Block>| {
            if let Some(block) = block {
                found[slots[asked].0] = Some(making.body_of(block).map(Arc::new));
            }
        };
        let workers = kept::decode_each(
            slots.len(),
            workers,
            decode,
            |hit| {
                let read_from = from.map(|_| Instant::now());
                store.kept(kept::KIND, asked, |asked, value| {
                    let from = from.map(|_| Instant::now());
                    hit(asked, value);
                    handing += from.map_or(Duration::ZERO, |from| from.elapsed());
                });
                reading = read_from.map_or(Duration::ZERO, |from| from.elapsed());
            },
            took,
        );
        if let (Some(split), Some(from)) = (split.as_deref_mut(), from) {
            split.workers = split.workers.max(workers);
            // one rule at any number of workers, so a spawn the system
            // refused changes no bucket's meaning
            let read = reading.saturating_sub(handing);
            split.kept_read += read;
            split.kept_decode += from.elapsed().saturating_sub(read);
        }
    }
    for (n, at) in holdings.iter().enumerate() {
        if found[n].is_some() || carried[n].is_some() {
            continue;
        }
        let rows = timed(split, |s| &mut s.rows, || located.items(at))?;
        if let Some(split) = split.as_deref_mut() {
            split.rows_read += rows.len();
            split.locations_derived += 1;
        }
        let mut derived = Vec::with_capacity(rows.len());
        for mut row in rows {
            let from = started(split);
            let body = std::mem::take(&mut row.body);
            let note = std::mem::take(&mut row.note);
            let note_unread = row.note_unread;
            let item = derive(facts_of(row), &body);
            stopped(split, |s| &mut s.derive, from);
            let from = started(split);
            let class = classes.classify(&item);
            let category = categories.of(&item, &class);
            stopped(split, |s| &mut s.class, from);
            derived.push(Kept {
                item,
                class,
                category,
                note,
                note_unread,
            });
        }
        // kept in the order the location's items lie in, which each
        // item's own facts give, so no load sorts them again
        timed(split, |s| &mut s.derive, || lie_in_place(&mut derived));
        let from = started(split);
        let body = making.body(&derived);
        drop(derived);
        // its block is written from its body, and a location whose digest
        // is not settled has no key, and nothing of it is kept
        if let Some(key) = &keys[n] {
            keep.push(acquisition_store::derived::Kept {
                slot: kept::slot(at),
                key: key.clone(),
                value: form::block::encode(&making, body.as_ref()),
            });
        }
        found[n] = Some(body.map(Arc::new));
        stopped(split, |s| &mut s.kept_decode, from);
    }
    drop(keys);
    let from = started(split);
    let tables = making.tables().ok_or_else(|| {
        anyhow::anyhow!("the corpus holds more distinct values than it can number")
    })?;
    // the whole read's order: by location and realm, and where one id is
    // a tab in two leagues, the one whose least item id is the lesser,
    // which is read only there
    let mut lying: Vec<(usize, Arc<form::Body>, Option<Arc<form::Placement>>)> =
        Vec::with_capacity(holdings.len());
    lying.extend(
        (0..holdings.len()).filter_map(|n| match (carried[n].take(), found[n].take()) {
            // a carried body: made, ordered and named by the read that
            // made it, with its placement where the header reads it alike
            (Some(holding), _) => holding.map(|(body, placement)| (n, body, placement)),
            (None, Some(body)) => body.map(|body| (n, body, None)),
            // each location is carried, found or derived
            (None, None) => None,
        }),
    );
    drop(found);
    drop(carried);
    fn least<'t>(tables: &'t form::Tables, body: &'t form::Body) -> Option<handle::Id<'t>> {
        body.fixed.iter().map(|f| f.id.read(tables)).min()
    }
    lying.sort_by(|(a, a_body, _), (b, b_body, _)| {
        let (a, b) = (holdings[*a], holdings[*b]);
        (&a.kind, &a.id, &a.realm)
            .cmp(&(&b.kind, &b.id, &b.realm))
            .then_with(|| least(&tables, a_body).cmp(&least(&tables, b_body)))
    });
    // where each holding's items lie, and whether each named its own
    // socketed items from within; a holding of none, as it stands
    let mut range_of: Vec<std::ops::Range<usize>> = vec![0..0; holdings.len()];
    let mut lying_of: Vec<Option<usize>> = vec![None; holdings.len()];
    let mut within: Vec<bool> = vec![true; holdings.len()];
    let mut count = 0;
    let mut ranges: Vec<(usize, std::ops::Range<usize>)> = Vec::with_capacity(lying.len());
    let lying: Vec<Lying> = lying
        .into_iter()
        .enumerate()
        .map(|(at, (n, body, carried))| {
            let first = count;
            count += body.fixed.len();
            range_of[n] = first..count;
            lying_of[n] = Some(at);
            within[n] = carried.is_some()
                || (0..body.fixed.len() as u32).all(|row| {
                    body.rare(row).holder.is_some()
                        || handle::socketed_in(&tables, &body, row).is_none()
                });
            let h = holdings[n];
            let location = *numbers[n].get_or_insert_with(|| {
                table.number_or_add(&h.realm, &h.kind, &h.id, h.league.as_deref())
            });
            ranges.push((location, first..count));
            if table.rows[location].listed {
                table.rows[location].items = body.fixed.len() as i64;
            }
            Lying {
                body,
                carried,
                location,
                elsewhere: Box::new([]),
            }
        })
        .collect();
    table.lay(ranges);
    let mut placed = Vec::with_capacity(holdings.len());
    placed.extend((0..holdings.len()).filter_map(|n| {
        Some(Placed {
            location: numbers[n]?,
            digest: digests[n],
            within: within[n],
            range: range_of[n].clone(),
            lying: lying_of[n],
            was: was[n].take(),
        })
    }));
    let mut laid = Laid {
        tables,
        lying,
        placed: Some(placed),
    };
    // an item whose holder lies at another location is named from the
    // whole corpus: a carried location named every socket within
    laid.name_elsewhere(false);
    stopped(split, |s| &mut s.placing, from);
    Ok((
        Gathered {
            count,
            passed_over: 0,
            ids: OnceLock::new(),
            // a live read holds no removed item
            removed: 0,
            removed_leagues: Vec::new(),
        },
        laid,
    ))
}

/// The items of the scope under `all` or `removed` in the normal form,
/// derived from the store's rows as they are read (`form.rs`): the rows
/// come in the store's order, a location's together, so each location's
/// items are made into a body and dropped once the read moves past it,
/// and no read holds the structs of more than one run of rows of a
/// location's id. A location's items lie as the reference lays them
/// ([`as_they_lie`]): the locations in the order the read first hands
/// each over, each one's items by cell then id. Their ranges and the live
/// items at each location are laid in `table`.
fn gather_rows(
    table: &mut Table,
    rows: &mut acquisition_store::corpus::CorpusItems<'_>,
    realm: &Realm,
    membership: Membership,
    classes: &ClassTable,
    categories: &category::Tables,
    split: &mut Option<&mut Split>,
) -> anyhow::Result<(Gathered, Laid)> {
    // the locations of one run of the store's order: its kind, its id and
    // its realm, a tab's id in two leagues being two locations; each by
    // its number, which a location the header does not list takes as the
    // read first hands it over
    type Run = Vec<(usize, Vec<Kept>)>;
    let mut making = form::Making::over(&form::Tables::default());
    let mut lying: Vec<(usize, form::Body)> = Vec::new();
    let mut run: Run = Vec::new();
    let mut flush = |run: &mut Run, making: &mut form::Making| {
        for (location, mut kept) in run.drain(..) {
            lie_in_place(&mut kept);
            // every socketed item is named from the whole read, as the
            // reference names it
            if let Some(body) = making.body_named(&kept, false) {
                lying.push((location, body));
            }
        }
    };
    // under `removed`, the live items the read hands over: counted for
    // the scope block and never derived
    let mut passed_over = 0usize;
    while let Some(row) = timed(split, |s| &mut s.rows, || rows.next()) {
        let mut row = row?;
        // no realm named over a store holding one reads every realm,
        // which is that one: the filter then drops nothing
        if !in_realm(realm, &row.realm) {
            continue;
        }
        let key = (&row.realm, &row.location_kind, &row.location_id);
        if row.removed_at.is_none() {
            // the live items at each location, for the scope's never
            // fetched by type (C118), whatever the membership
            if let Some(at) = table
                .number(key.0, key.1, key.2, row.league.as_deref())
                .filter(|&at| table.rows[at].listed)
            {
                table.rows[at].items += 1;
            }
            if membership == Membership::Removed {
                passed_over += 1;
                continue;
            }
        }
        let same_run = run.first().is_some_and(|(first, _)| {
            let l = &table.rows[*first].row;
            (&l.realm, &l.kind, &l.id) == key
        });
        if !same_run {
            flush(&mut run, &mut making);
        }
        let location = table.number_or_add(key.0, key.1, key.2, row.league.as_deref());
        let from = started(split);
        let body = std::mem::take(&mut row.body);
        let note = std::mem::take(&mut row.note);
        let note_unread = row.note_unread;
        let facts = facts_of(row);
        let item = derive(facts, &body);
        stopped(split, |s| &mut s.derive, from);
        let from = started(split);
        let class = classes.classify(&item);
        let category = categories.of(&item, &class);
        stopped(split, |s| &mut s.class, from);
        let kept = Kept {
            item,
            class,
            category,
            note,
            note_unread,
        };
        match run.iter_mut().find(|(at, _)| *at == location) {
            Some((_, items)) => items.push(kept),
            None => run.push((location, vec![kept])),
        }
    }
    flush(&mut run, &mut making);
    let from = started(split);
    let tables = making.tables().ok_or_else(|| {
        anyhow::anyhow!("the corpus holds more distinct values than it can number")
    })?;
    let mut count = 0;
    let mut removed = 0;
    let mut removed_leagues = Vec::new();
    let mut ranges: Vec<(usize, std::ops::Range<usize>)> = Vec::with_capacity(lying.len());
    let lying: Vec<Lying> = lying
        .into_iter()
        .map(|(location, body)| {
            let first = count;
            count += body.fixed.len();
            ranges.push((location, first..count));
            for (row, _) in body.removed.iter() {
                removed += 1;
                removed_leagues.extend(handle::league(&tables, &body, *row).map(str::to_string));
            }
            Lying {
                body: Arc::new(body),
                carried: None,
                location,
                elsewhere: Box::new([]),
            }
        })
        .collect();
    table.lay(ranges);
    let mut laid = Laid {
        tables,
        lying,
        placed: None,
    };
    laid.name_elsewhere(true);
    stopped(split, |s| &mut s.after_rows, from);
    Ok((
        Gathered {
            count,
            passed_over,
            ids: OnceLock::new(),
            removed,
            removed_leagues,
        },
        laid,
    ))
}

/// The scope a read asks the store of, and the realm it names: one, or
/// none, which the store's own realms resolve ([`scoped`]).
fn scope_of(realm: Option<&Realm>) -> (RealmScope<'_>, Option<Realm>) {
    let scope = match realm {
        Some(Realm::One(realm)) => RealmScope::One(realm),
        _ => RealmScope::All,
    };
    (scope, realm.cloned())
}

/// The class table and the category tables a read classes its items by,
/// each table a corpus is asked through checked to load first.
fn tables() -> Result<(&'static ClassTable, &'static category::Tables), SearchError> {
    let table = class_table()?;
    let categories = category_tables()?;
    totals_table()?;
    defence_table()?;
    property_table()?;
    currency_table()?;
    Ok((table, categories))
}

/// How many times a corpus is read again when the facts or the intent
/// moved while its prices were being joined, before that is an error.
pub const REREADS: usize = 3;

/// `read` made again while it fails as a moving store does
/// (`basis_moved`), [`REREADS`] times in all, then that failure in the
/// search's one wording ([`moved`]); any other answer, the first. A read
/// of several parts at one basis is one `read`, so a store that moves
/// between them is read again whole and no part is kept of the move. A
/// `read` that itself reads through `reread` multiplies the reads where
/// the store never settles, `REREADS` within `REREADS`: bounded, and
/// met only under a store that moves at every read, so nothing marks or
/// counts the depth.
pub fn reread<T>(mut read: impl FnMut() -> Result<T, SearchError>) -> Result<T, SearchError> {
    for _ in 0..REREADS {
        match read() {
            Err(e) if e.kind() == "basis_moved" => continue,
            answered => return answered,
        }
    }
    Err(moved())
}

impl Corpus {
    /// Read and derive every live item of `realm` under one snapshot, and
    /// join each item's price from the listing state (`price.rs`). A named
    /// realm the store does not hold is a valid scope of no items; no realm
    /// named is resolved against what the store holds (C96): the one it
    /// holds, all when it holds none, and an error listing them when it
    /// holds several.
    pub fn load(
        store: &Store,
        intent: &Annotations,
        realm: Option<&Realm>,
    ) -> Result<Corpus, SearchError> {
        Self::load_of(store, intent, realm, Membership::Live)
    }

    /// [`Corpus::load`] over a membership: under `all`, every item the
    /// file holds at the place it was last seen, the removed marked;
    /// under `removed`, those alone.
    pub fn load_of(
        store: &Store,
        intent: &Annotations,
        realm: Option<&Realm>,
        membership: Membership,
    ) -> Result<Corpus, SearchError> {
        reread(|| {
            Self::read(store, intent, realm, membership, &mut None, None, None)?.ok_or_else(moved)
        })
    }

    /// The reference every corpus the tests are handed is held to:
    /// [`Corpus::load_of`] whole, read fresh, its prices from one whole
    /// pricing snapshot and one `resolve` per league, joined by item id
    /// (`price::join_by_snapshots`), where a load asks the plan's maker of
    /// each item it holds.
    pub fn derived_fresh(
        store: &Store,
        intent: &Annotations,
        realm: Option<&Realm>,
        membership: Membership,
    ) -> Result<Reference, SearchError> {
        reread(|| Self::read_reference(store, intent, realm, membership)?.ok_or_else(moved))
    }

    /// [`Corpus::load_of`], its time added to `split` by where it went.
    pub fn load_split(
        store: &Store,
        intent: &Annotations,
        realm: Option<&Realm>,
        membership: Membership,
        split: &mut Split,
    ) -> Result<Corpus, SearchError> {
        Self::split_at(store, intent, realm, membership, None, split)
    }

    /// [`Corpus::load_split`], what it asks of the kept file decoded by
    /// as many as `workers` workers (`kept::decode_each`), where every
    /// other load is given the count `kept::workers_for` makes of the
    /// machine and the locations asked. What it holds is the same at
    /// every count: the count is for the tests and the measurement
    /// alone.
    pub fn load_split_with(
        store: &Store,
        intent: &Annotations,
        realm: Option<&Realm>,
        membership: Membership,
        workers: usize,
        split: &mut Split,
    ) -> Result<Corpus, SearchError> {
        Self::split_at(store, intent, realm, membership, Some(workers), split)
    }

    fn split_at(
        store: &Store,
        intent: &Annotations,
        realm: Option<&Realm>,
        membership: Membership,
        workers: Option<usize>,
        split: &mut Split,
    ) -> Result<Corpus, SearchError> {
        let mut split = Some(split);
        reread(|| {
            Self::read(store, intent, realm, membership, &mut split, None, workers)?
                .ok_or_else(moved)
        })
    }

    /// The corpus of this one's scope over `store` and `intent` now, made
    /// from this one: a location whose items, place and prices rest on
    /// what they rested on here is carried, its items this corpus's own,
    /// and nothing of it is asked of the kept file, read as rows, decoded,
    /// placed or priced (`gather_kept`, `price::join_blocks`). What it
    /// holds equals [`Corpus::load_of`] over the same scope: under `all`
    /// or `removed`, or where the store's name or account is not this
    /// basis's, it is that load.
    pub fn advance(&self, store: &Store, intent: &Annotations) -> Result<Corpus, SearchError> {
        self.advanced(store, intent, Some(&self.realm), &mut None)
    }

    /// [`Corpus::advance`], its time added to `split` by where it went.
    pub fn advance_split(
        &self,
        store: &Store,
        intent: &Annotations,
        split: &mut Split,
    ) -> Result<Corpus, SearchError> {
        self.advanced(store, intent, Some(&self.realm), &mut Some(split))
    }

    /// [`Corpus::advance`] over `realm` as a request names it, so a holder
    /// asked for no realm resolves it against the store as a load does
    /// (C96): this corpus is carried from only where the realm the read
    /// resolves is this one's.
    fn advanced(
        &self,
        store: &Store,
        intent: &Annotations,
        realm: Option<&Realm>,
        split: &mut Option<&mut Split>,
    ) -> Result<Corpus, SearchError> {
        // tables that hold twice what the lineage's last whole load made
        // them hold are not carried: the next corpus is a whole load
        // (the corpus layout's decision 2)
        let earlier = (self.membership == Membership::Live
            && self.made.is_some()
            && store_name(store) == self.basis.store
            && !self.form.tables.doubled())
        .then_some(self);
        reread(|| {
            Self::read(store, intent, realm, self.membership, split, earlier, None)?
                .ok_or_else(moved)
        })
    }

    /// One read: the corpus, or nothing where the facts or the intent moved
    /// before its prices were joined. Made from `earlier` where it is a
    /// live corpus of the store's account and of the realm this read
    /// resolves ([`gather_kept`]).
    fn read(
        store: &Store,
        intent: &Annotations,
        realm: Option<&Realm>,
        membership: Membership,
        split: &mut Option<&mut Split>,
        earlier: Option<&Corpus>,
        workers: Option<usize>,
    ) -> Result<Option<Corpus>, SearchError> {
        let (scope, named) = scope_of(realm);
        let (classes, categories) = tables()?;
        let intent_revision = price::intent_revision(intent)?;
        let mut keep = Vec::new();
        let read = if membership == Membership::Live {
            store.read_corpus_located(scope, |header, holdings, located| {
                let realm = match scoped(named, header) {
                    Ok(realm) => realm,
                    // no row has been asked for: the error costs no read
                    Err(refused) => return Ok(Err(refused)),
                };
                let mut locations = table_of(header, &realm);
                // what the earlier corpus holds stands for no other
                // account's store, and no other realm's
                let earlier = earlier
                    .filter(|earlier| earlier.basis.account == header.account_uuid)
                    .filter(|earlier| earlier.realm == realm);
                let (gathered, laid) = gather_kept(
                    store,
                    &mut locations,
                    holdings,
                    located,
                    &realm,
                    classes,
                    categories,
                    earlier,
                    workers,
                    split,
                    &mut keep,
                )?;
                let (corpus, leagues) = assemble(
                    store,
                    header,
                    locations,
                    realm,
                    membership,
                    intent_revision,
                    gathered,
                    split,
                );
                Ok(Ok((corpus, leagues, laid)))
            })
        } else {
            store.read_corpus_of(scope, membership.read(), |header, rows| {
                let realm = match scoped(named, header) {
                    Ok(realm) => realm,
                    // no row has been stepped to: the error costs no read
                    Err(refused) => return Ok(Err(refused)),
                };
                let mut locations = table_of(header, &realm);
                let (gathered, laid) = gather_rows(
                    &mut locations,
                    rows,
                    &realm,
                    membership,
                    classes,
                    categories,
                    split,
                )?;
                let (corpus, leagues) = assemble(
                    store,
                    header,
                    locations,
                    realm,
                    membership,
                    intent_revision,
                    gathered,
                    split,
                );
                Ok(Ok((corpus, leagues, laid)))
            })
        };
        // after the facts read has ended, whatever became of it: each was
        // derived from rows read under its key (`kept.rs`)
        timed(
            split,
            |s| &mut s.kept_write,
            || store.keep(kept::KIND, &keep),
        );
        let (mut corpus, leagues, laid) = read.map_err(SearchError::store)??;
        let Laid {
            tables,
            lying,
            placed,
        } = laid;
        // each lying location's first item, and the location each item
        // lies in, by its place in the corpus's order
        let count = lying.iter().map(|l| l.body.fixed.len()).sum();
        let mut starts = Vec::with_capacity(lying.len());
        let mut of_item: Vec<u32> = Vec::with_capacity(count);
        for (n, l) in lying.iter().enumerate() {
            starts.push(of_item.len());
            of_item.extend(std::iter::repeat_n(n as u32, l.body.fixed.len()));
        }
        let of_item = of_item.into_boxed_slice();
        let asked = |at: usize| {
            let n = of_item[at] as usize;
            handle::asked(&tables, &lying[n].body, (at - starts[n]) as u32)
        };
        // a block a location: under a live read each holding the store
        // lists, a holding of none among them, whose prices are recorded
        // for the next corpus; else each location that holds items
        let blocks: Vec<price::Block<'_>> = match &placed {
            Some(placed) => placed
                .iter()
                .map(|placed| {
                    let at = &corpus.table.rows[placed.location].row;
                    price::Block {
                        realm: &at.realm,
                        kind: &at.kind,
                        id: &at.id,
                        league: at.league.as_deref(),
                        range: placed.range.clone(),
                        was: placed.was,
                    }
                })
                .collect(),
            // a location's items as its first item says
            None => lying
                .iter()
                .enumerate()
                .map(|(n, l)| price::Block {
                    realm: tables.str(l.body.at.realm),
                    kind: tables.str(l.body.at.kind),
                    id: tables.str(l.body.at.id),
                    league: tables.opt(l.body.at.league),
                    range: starts[n]..starts[n] + l.body.fixed.len(),
                    was: None,
                })
                .collect(),
        };
        let mut columns: Vec<Option<price::Column>> = lying.iter().map(|_| None).collect();
        let rows = earlier
            .and_then(|earlier| earlier.made.as_ref())
            .map(|made| &made.rows);
        let joining = price::join_blocks(
            store,
            intent,
            &leagues,
            &blocks,
            rows,
            asked,
            |b, column| {
                let at = match &placed {
                    Some(placed) => placed[b].lying,
                    None => Some(b),
                };
                if let Some(at) = at {
                    columns[at] = column;
                }
            },
            split,
        )?;
        drop(blocks);
        if !still_at(store, intent, &corpus.basis)? {
            return Ok(None);
        }
        if let (Some(split), Some(placed)) = (split.as_deref_mut(), &placed) {
            for (placed, carried) in placed.iter().zip(&joining.carried) {
                match (&placed.was, carried) {
                    (None, _) => {}
                    (Some(_), true) => split.holdings_carried += 1,
                    (Some(_), false) => split.holdings_repriced += 1,
                }
            }
        }
        let price::Joining {
            rested,
            carried: _,
            rows,
        } = joining;
        // each location's placement: a carried one's own, where its
        // prices stand; else made of the header's reading, the names of
        // its items socketed elsewhere and its prices, a carried body's
        // repriced on a placement of its own, so the earlier corpus says
        // what it said
        timed(
            split,
            |s| &mut s.pricing_put,
            || {
                let holdings = lying
                    .into_iter()
                    .zip(columns)
                    .zip(starts)
                    .map(|((lying, column), start)| {
                        let placement = match (column, lying.carried) {
                            (None, Some(placement)) => placement,
                            (column, _) => {
                                let len = lying.body.fixed.len();
                                let prices = column.unwrap_or_else(|| {
                                    price::Column::of(
                                        std::iter::repeat_n((), len)
                                            .map(|()| price::Joined::uncovered()),
                                    )
                                });
                                Arc::new(form::Placement::of(lying.elsewhere, prices))
                            }
                        };
                        form::Holding {
                            body: lying.body,
                            placement,
                            start: start as u32,
                            location: lying.location as u32,
                        }
                    })
                    .collect();
                corpus.form = form::Form::laid(tables, holdings, of_item);
            },
        );
        corpus.made = placed.map(|placed| {
            let mut holdings: Box<[Option<MadeHolding>]> =
                (0..corpus.table.rows.len()).map(|_| None).collect();
            for (placed, priced) in placed.into_iter().zip(rested) {
                holdings[placed.location] = Some(MadeHolding {
                    digest: placed.digest,
                    within: placed.within,
                    priced,
                });
            }
            Made { holdings, rows }
        });
        Ok(Some(corpus))
    }

    /// The reference's one read ([`Corpus::derived_fresh`]): every row
    /// derived from its body into the structs, laid by the reference's
    /// passes ([`laid`]), and priced by whole snapshots, joined by item
    /// id; or nothing where the facts or the intent moved before its
    /// prices were joined.
    fn read_reference(
        store: &Store,
        intent: &Annotations,
        realm: Option<&Realm>,
        membership: Membership,
    ) -> Result<Option<Reference>, SearchError> {
        let (scope, named) = scope_of(realm);
        let (classes, categories) = tables()?;
        let intent_revision = price::intent_revision(intent)?;
        let read = store.read_corpus_of(scope, membership.read(), |header, rows| {
            let realm = match scoped(named, header) {
                Ok(realm) => realm,
                // no row has been stepped to: the error costs no read
                Err(refused) => return Ok(Err(refused)),
            };
            let index = locations(header);
            let mut items = Vec::with_capacity(rows.total()?);
            let mut passed_over = 0usize;
            let mut items_at: HashMap<Coordinate, i64> = HashMap::new();
            for row in rows {
                let mut row = row?;
                if let Realm::One(only) = &realm
                    && row.realm != *only
                {
                    continue;
                }
                if row.removed_at.is_none() {
                    *items_at
                        .entry(coordinate(
                            &row.realm,
                            &row.location_kind,
                            &row.location_id,
                            row.league.as_deref(),
                        ))
                        .or_default() += 1;
                }
                if membership == Membership::Removed && row.removed_at.is_none() {
                    passed_over += 1;
                    continue;
                }
                let body = std::mem::take(&mut row.body);
                let note = std::mem::take(&mut row.note);
                let note_unread = row.note_unread;
                let (facts, place) = placed(&index, row);
                let mut item = derive(facts, &body);
                let place = celled(place, &item);
                item.unread.extend(tab_type_unread(&place));
                let class = classes.classify(&item);
                let category = categories.of(&item, &class);
                items.push(Held {
                    category,
                    class,
                    item,
                    place,
                    // joined below, once the read is done
                    price: Priced::open(price::PriceGap::Uncovered, "not joined yet"),
                    site: price::Sited::uncovered(),
                    note,
                    note_unread,
                });
            }
            let mut locations = table_of(header, &realm);
            let (gathered, items) = laid(&mut locations, items, passed_over, items_at);
            let (corpus, leagues) = assemble(
                store,
                header,
                locations,
                realm,
                membership,
                intent_revision,
                gathered,
                &mut None,
            );
            Ok(Ok((corpus, leagues, items)))
        });
        let (corpus, leagues, mut items) = read.map_err(SearchError::store)??;
        let mut prices = price::join_by_snapshots(store, intent, &leagues)?;
        if !still_at(store, intent, &corpus.basis)? {
            return Ok(None);
        }
        for held in &mut items {
            let joined = match held.item.facts.removed_at {
                // an item not in the stash has no listing state
                Some(_) => price::Joined::removed(),
                None => price::of_item(
                    &mut prices,
                    &held.item.facts,
                    price::stack_of(held.item.unread.iter(), held.item.stack, &held.class),
                ),
            };
            held.joined(joined);
        }
        Ok(Some(Reference { corpus, items }))
    }

    /// C98's check before every answer: whether this is the store the
    /// corpus was read from, its facts still stand at that revision, and
    /// the intent file at its.
    ///
    /// It compares each component of the basis that can differ — the
    /// store's name, made from its path; the account the file records;
    /// the revision's one row (`Store::revision`); the intent's revision
    /// — and never reads the header a corpus is read with (#381): every
    /// other component is this build's own constant.
    pub fn is_current(&self, store: &Store, intent: &Annotations) -> Result<bool, SearchError> {
        if store_name(store) != self.basis.store
            || store.account_uuids().map_err(SearchError::store)? != [self.basis.account.as_str()]
        {
            return Ok(false);
        }
        still_at(store, intent, &self.basis)
    }

    /// Each item, in the corpus's order (`corpus.rs`, "The order").
    pub fn items(
        &self,
    ) -> impl ExactSizeIterator<Item = ItemRef<'_>> + DoubleEndedIterator + Clone + '_ {
        (0..self.form.len()).map(|at| self.item(at))
    }

    /// How many items it holds.
    #[inline]
    pub fn len(&self) -> usize {
        self.form.len()
    }

    /// The bytes its tables hold, and what they held at its lineage's
    /// last whole load: where the two are equal it is a whole load, and
    /// where the first is twice the second the next is one (the corpus
    /// layout's decision 2). What the measurement reads.
    pub fn tables_bytes(&self) -> (usize, usize) {
        (self.form.tables.bytes(), self.form.tables.whole)
    }

    /// What it holds of its items by bytes, each table and column by
    /// name, from their lengths, and the index of ids where it was made
    /// (the corpus layout's decision 9): what the measurement reads,
    /// never what the allocator gave them.
    pub fn bytes(&self) -> Vec<(&'static str, usize)> {
        let mut bytes = self.form.bytes();
        let ids = self
            .ids
            .get()
            .map_or(0, |ids| std::mem::size_of_val(&**ids));
        bytes.push(("index of ids", ids));
        let gone = self.gone.0.iter().map(|(id, left)| {
            std::mem::size_of::<(Box<str>, Left)>() + id.len() + left.kind.capacity()
        });
        bytes.push(("what left", gone.sum()));
        bytes
    }

    /// Whether it holds no item.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.form.len() == 0
    }

    /// The item `id` as `show` carries it (`show::ShownItem::of`, the one
    /// maker), from this corpus through its index of ids and reading no
    /// store, its ages said at `now`; none where the corpus holds no item
    /// `id` — under `live`, a removed one among them. Its place is the
    /// row's, and its basis this corpus's (#395, a resident corpus's
    /// item by id).
    pub fn shown(&self, id: &str, now: i64) -> Result<Option<ShownItem>, SearchError> {
        let Some(held) = self.held(id) else {
            return Ok(None);
        };
        let mut shown = ShownItem::of(held, category_tables()?);
        shown.aged(now);
        Ok(Some(shown))
    }

    /// The item `id` as this corpus holds it, with its place, through
    /// the index of ids [`Corpus::shown`] reads: none where the corpus
    /// holds no item `id`. A reader that wants where an item lies reads
    /// it here and is handed the corpus's own, never a clone. The index is
    /// made at the first lookup a corpus answers, by one pass over its
    /// items, and no lookup after it scans them.
    pub fn held(&self, id: &str) -> Option<ItemRef<'_>> {
        let ids = self.ids.get_or_init(|| ids_of(self.items()));
        let first = ids.partition_point(|&at| self.item(at as usize).id().cmp_text(id).is_lt());
        let at = *ids.get(first)? as usize;
        (self.item(at).id() == id).then(|| self.item(at))
    }

    /// The item at `at` in the corpus's order: what an answer's
    /// bookkeeping, which keeps items by their place in it, reads.
    #[inline]
    pub(crate) fn item(&self, at: usize) -> ItemRef<'_> {
        ItemRef::at(&self.form, &self.table, at)
    }

    /// What `places` hold of this corpus ([`Within`]), each place by its
    /// number in the location table, none where the table has no row of
    /// it.
    pub(crate) fn within(&self, places: impl IntoIterator<Item = Option<usize>>) -> Within {
        let rows = &self.table.rows;
        let mut named: Vec<usize> = Vec::new();
        let held = places
            .into_iter()
            .map(|place| {
                let Some(place) = place else {
                    return false;
                };
                let covers = std::iter::once(place).chain(rows[place].pages.iter().copied());
                let before = named.len();
                named.extend(covers);
                named[before..]
                    .iter()
                    .any(|&at| !rows[at].range.is_empty() || rows[at].live.is_some())
            })
            .collect();
        // in the store's order, each once
        named.sort_unstable();
        named.dedup();
        let mut ranges: Vec<std::ops::Range<usize>> = named
            .iter()
            .map(|&at| rows[at].range.clone())
            .filter(|range| !range.is_empty())
            .collect();
        ranges.sort_unstable_by_key(|r| r.start);
        Within {
            at: ranges.into_iter().flatten().collect(),
            locations: named.iter().filter_map(|&at| rows[at].live).collect(),
            held,
        }
    }

    /// The coverage of a set of places (C162, the one derivation): their
    /// live locations, the listings that name them, the live items there
    /// and, under a membership beside the live, the removed among `at`,
    /// the places' items; the realms held are the store's.
    pub(crate) fn coverage_of(&self, within: &Within) -> Coverage {
        let located: Vec<(&LocationRow, i64)> = within
            .locations
            .iter()
            .map(|&at| {
                let location = &self.table.rows[self.locations[at]];
                (&location.row, location.items)
            })
            .collect();
        let listings: Vec<ListingSeen> = self
            .listings
            .iter()
            .filter(|seen| {
                located.iter().any(|(l, _)| {
                    l.realm == seen.realm
                        && l.kind == seen.kind
                        && (l.kind != "stash" || l.league == seen.league)
                })
            })
            .cloned()
            .collect();
        // a live corpus holds no removed item
        let removed: Vec<ItemRef<'_>> = match self.membership {
            Membership::Live => Vec::new(),
            Membership::All | Membership::Removed => within
                .at
                .iter()
                .map(|at| self.item(*at))
                .filter(|h| h.body().removed())
                .collect(),
        };
        let live: i64 = located.iter().map(|(_, n)| *n).sum();
        let mut coverage = acquisition_store::coverage::of(
            match &self.realm {
                Realm::One(only) => RealmScope::One(only),
                Realm::All => RealmScope::All,
            },
            &located,
            &listings,
            &self.coverage.realms_held,
            usize::try_from(live).unwrap_or_default(),
        );
        coverage.removed = (self.membership != Membership::Live).then_some(removed.len());
        coverage.leagues.extend(
            removed
                .iter()
                .filter_map(|h| h.place().league().map(str::to_string)),
        );
        coverage.leagues.sort();
        coverage.leagues.dedup();
        coverage
    }
}

/// One corpus held across asks by a process that answers many (C98, the
/// consumer holds the corpus and checks before every answer): `acq web`
/// and `acq-mcp` each hold one, and a GUI's server will.
///
/// One slot, keyed on what [`Request::corpus`] loads by — the realm the
/// request resolves to, a site search's URL's where the scope names none
/// (C113), and the membership — and checked by [`Corpus::is_current`]
/// before it is handed out, so the store and the account (the basis's
/// digest and uuid), the facts revision and the intent's are each
/// compared on every ask; time is never a component. Another scope loads
/// anew and replaces; a moved basis makes the next corpus from the one
/// held ([`Corpus::advance`]), which loads anew where the store's name or
/// account moved, and replaces it. The slot holds one corpus; a call
/// still answering keeps the one it was handed until it finishes, and the
/// slot lets its own go once the next is made from it, or before a load.
/// Nothing is kept across processes (C48, no cached search service).
///
/// The lock is held while the corpus is checked or loaded and released
/// before it is answered over, so a concurrent ask waits for a load and
/// never for another's evaluation. A lock poisoned by a panic elsewhere
/// is taken as it stands (C47): the slot is either empty or a whole
/// corpus with its scope, and the check runs before it is used.
#[derive(Debug, Default)]
pub struct Holder {
    slot: Mutex<Option<Slot>>,
}

/// What the holder holds: the corpus and the scope it was loaded for.
#[derive(Debug)]
struct Slot {
    realm: Option<Realm>,
    membership: Membership,
    corpus: Arc<Corpus>,
}

impl Holder {
    pub fn new() -> Holder {
        Holder::default()
    }

    /// The corpus `request` is answered over: the one held where it is of
    /// the request's scope and current against `store` and `intent`; else,
    /// where it is of the request's scope, the next made from it
    /// ([`Corpus::advance`]), and otherwise one loaded now; held in its
    /// place.
    pub fn corpus(
        &self,
        request: &Request,
        store: &Store,
        intent: &Annotations,
    ) -> Result<Arc<Corpus>, SearchError> {
        let realm = request.realm()?;
        let membership = request.scope.membership;
        let mut slot = self.slot.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(held) = slot.as_ref()
            && held.realm == realm
            && held.membership == membership
            && held.corpus.is_current(store, intent)?
        {
            return Ok(Arc::clone(&held.corpus));
        }
        let earlier = slot
            .take()
            .filter(|held| held.realm == realm && held.membership == membership);
        let corpus = Arc::new(match earlier {
            // the request's realm, so it is resolved as a load resolves it
            Some(earlier) => earlier
                .corpus
                .advanced(store, intent, realm.as_ref(), &mut None)
                .map_err(|e| e.asked_by(request))?,
            None => request.corpus(store, intent)?,
        });
        *slot = Some(Slot {
            realm,
            membership: request.scope.membership,
            corpus: Arc::clone(&corpus),
        });
        Ok(corpus)
    }
}

/// Whether the facts and the intent still stand at the basis: what the
/// prices were joined after, checked before the corpus is handed over.
pub(crate) fn still_at(
    store: &Store,
    intent: &Annotations,
    basis: &Basis,
) -> Result<bool, SearchError> {
    let facts = store.revision().map_err(SearchError::store)?;
    Ok(facts == basis.snapshot && price::intent_revision(intent)? == basis.intent)
}

/// The store or the intent file kept moving while a corpus was read:
/// the one wording of `basis_moved`.
pub fn moved() -> SearchError {
    SearchError::scope(
        "basis_moved",
        format!(
            "the facts or your prices and policy changed {REREADS} times while a corpus was being read: a refresh or a price write is under way — ask again"
        ),
    )
}

/// The currency table, or the error a build whose table does not load
/// answers with (`price.rs`).
pub(crate) fn currency_table() -> Result<(), SearchError> {
    price::currency_table().map_err(|e| SearchError::scope("currency_table", e))
}

fn realm_needed(held: &[String], account: &str) -> SearchError {
    let offered: Vec<Realm> = held
        .iter()
        .map(|realm| Realm::One(realm.clone()))
        .chain([Realm::All])
        .collect();
    SearchError::scope(
        "realm_needed",
        crate::error::realm_needed_words(held.len(), &offered.iter().collect::<Vec<_>>(), false),
    )
    .offering_realms(held, account)
}

/// What the store's read could not give of a stash tab's type, said once
/// where the place is read (rule 8 of the crate): GGG's `type` that was no
/// string is stored as none, and every stash tab has one, so none on a
/// stash tab is unread — never the known absence a character's item has.
pub(crate) fn tab_type_unread(place: &Place) -> Option<Unread> {
    tab_type_unread_at(&place.kind, place.tab_type.as_deref(), &place.id)
}

/// [`tab_type_unread`] of a place's kind, tab type and id: the one rule.
fn tab_type_unread_at(kind: &str, tab_type: Option<&str>, id: &str) -> Option<Unread> {
    (kind == "stash" && tab_type.is_none()).then(|| Unread {
        part: Part::TabType,
        problem: format!(
            "the store holds no type for tab {id}: GGG's `type` was no string when it was listed"
        ),
        line: None,
        name: None,
        socket: None,
    })
}

/// The corpus's order, the one an answer's rows stand in where no sort
/// is named (the module doc, "The order"): by the item's location, in
/// the order the store's read first hands it over, then by the cell its
/// place gives it, row then column, an item with no cell after those
/// with one, then by id. A total order, so a continuation's offset is a
/// place in it (C98).
/// Each location's range of `items`, which lie as [`as_they_lie`] laid
/// them: a location's items together.
fn ranges_of(items: &[Held]) -> HashMap<Coordinate, std::ops::Range<usize>> {
    let mut ranges: HashMap<Coordinate, std::ops::Range<usize>> = HashMap::new();
    for (at, held) in items.iter().enumerate() {
        let place = &held.place;
        ranges
            .entry(coordinate(
                &place.realm,
                &place.kind,
                &place.id,
                place.league.as_deref(),
            ))
            .and_modify(|range| range.end = at + 1)
            .or_insert(at..at + 1);
    }
    ranges
}

/// Each item's place among `items`, sorted by its id and then by its
/// place, so the first of an id held twice comes first.
fn ids_of<'a>(items: impl ExactSizeIterator<Item = ItemRef<'a>>) -> Box<[u32]> {
    let mut ids: Vec<(Id<'a>, u32)> = items
        .enumerate()
        .map(|(at, held)| (held.id(), at as u32))
        .collect();
    ids.sort_unstable();
    ids.into_iter().map(|(_, at)| at).collect()
}

fn as_they_lie(items: &mut [Held]) {
    // a location's index: where its first row stands in the read, the
    // location by its full coordinate (C54), so a tab's id in two leagues
    // is two locations
    let mut first: HashMap<Coordinate, usize> = HashMap::new();
    let ranks: Vec<usize> = items
        .iter()
        .map(|held| {
            let place = &held.place;
            let seen = first.len();
            *first
                .entry(coordinate(
                    &place.realm,
                    &place.kind,
                    &place.id,
                    place.league.as_deref(),
                ))
                .or_insert(seen)
        })
        .collect();
    // the order sorted as indices and the items moved into it in place, so
    // no second corpus-sized copy of them is made
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&a, &b| {
        // no cell sorts after every cell
        let cell = |held: &Held| match held.place.cell {
            Some(cell) => (false, cell.y, cell.x),
            None => (true, 0, 0),
        };
        let (a_held, b_held) = (&items[a], &items[b]);
        (ranks[a], cell(a_held), &a_held.item.facts.id).cmp(&(
            ranks[b],
            cell(b_held),
            &b_held.item.facts.id,
        ))
    });
    // each cycle of the order walked once: the place `at` takes the item
    // that stood at `order[at]`
    for start in 0..order.len() {
        let mut at = start;
        while order[at] != start {
            let from = order[at];
            items.swap(at, from);
            order[at] = at;
            at = from;
        }
        order[at] = at;
    }
}

/// What an item is socketed in, by the name it is found under: the
/// name of the item of that id that is itself socketed in none.
fn name_sockets(items: &mut [Held]) {
    let holders = items
        .iter()
        .filter(|h| h.place.socketed_in.is_none())
        .count();
    let mut names: HashMap<String, Option<String>> = HashMap::with_capacity(holders);
    names.extend(
        items
            .iter()
            .filter(|h| h.place.socketed_in.is_none())
            .map(|h| (h.item.facts.id.clone(), holder_name(&h.item))),
    );
    for held in items {
        if let Some(parent) = &mut held.place.socketed_in {
            parent.name = names.get(&parent.id).cloned().flatten();
        }
    }
}

/// The name an item socketed in `holder` names it by: its name and its
/// type line, or whichever it has.
fn holder_name(holder: &Item) -> Option<String> {
    holder_named(holder.name.as_deref(), holder.typeline.as_deref())
}

/// [`holder_name`] of a holder's name and type line: the one rule.
pub(crate) fn holder_named(name: Option<&str>, typeline: Option<&str>) -> Option<String> {
    match (name, typeline) {
        (Some(name), Some(typeline)) => Some(format!("{name} {typeline}")),
        (name, typeline) => name.or(typeline).map(str::to_string),
    }
}

/// A location's items in the order they lie in (the module doc, "The
/// order"): by the cell each one's own facts give it ([`cell_of`]), top
/// row first and left to right, those with none after, then by id. What
/// [`as_they_lie`] does within one location, before its items are kept.
fn lie_in_place(block: &mut [Kept]) {
    fn lies(kept: &Kept) -> ((bool, i64, i64), &str) {
        let cell = match cell_of(&kept.item) {
            Some(cell) => (false, cell.y, cell.x),
            None => (true, 0, 0),
        };
        (cell, kept.item.facts.id.as_str())
    }
    block.sort_by(|a, b| lies(a).cmp(&lies(b)));
}

/// The reference's passes over every item it read, in the read's order:
/// each socketed item's holder named, the corpus's order made by one
/// sort, each location's range and each id's place read from it, and the
/// removed counted with the leagues they sit in.
fn laid(
    table: &mut Table,
    mut items: Vec<Held>,
    passed_over: usize,
    items_at: HashMap<Coordinate, i64>,
) -> (Gathered, Vec<Held>) {
    name_sockets(&mut items);
    as_they_lie(&mut items);
    for (at, n) in &items_at {
        if let Some(at) = table
            .number(&at.0, &at.1, &at.2, at.3.as_deref())
            .filter(|&at| table.rows[at].listed)
        {
            table.rows[at].items = *n;
        }
    }
    // a location the header does not list, which a read cannot hand
    // over, follows the header's, by where its items start
    let mut ranges: Vec<(Coordinate, std::ops::Range<usize>)> =
        ranges_of(&items).into_iter().collect();
    ranges.sort_by_key(|(_, range)| range.start);
    let ranges: Vec<(usize, std::ops::Range<usize>)> = ranges
        .into_iter()
        .map(|(at, range)| {
            (
                table.number_or_add(&at.0, &at.1, &at.2, at.3.as_deref()),
                range,
            )
        })
        .collect();
    table.lay(ranges);
    let removed = items
        .iter()
        .filter(|h| h.item.facts.removed_at.is_some())
        .count();
    let mut removed_leagues = Vec::with_capacity(removed);
    removed_leagues.extend(
        items
            .iter()
            .filter(|h| h.item.facts.removed_at.is_some())
            .filter_map(|h| h.place.league.clone()),
    );
    (
        Gathered {
            count: items.len(),
            passed_over,
            ids: OnceLock::new(),
            removed,
            removed_leagues,
        },
        items,
    )
}

#[cfg(test)]
pub(crate) mod tests {
    use super::{
        Basis, Classed, Held, Item, Kept, LocationRow, Lone, Place, Priced, Revision, Table, utc,
    };
    use crate::derive::{Facts, derive};

    /// An item of `item`, classed as `class` and priced at `price`, held
    /// as a corpus holds one, at a tab of a known type with nothing else
    /// said of it.
    pub(crate) fn lone_of(item: Item, class: Classed, price: Priced) -> Lone {
        let facts = &item.facts;
        let row = LocationRow {
            realm: facts.realm.clone(),
            league: facts.league.clone(),
            kind: facts.location_kind.clone(),
            id: facts.location_id.clone(),
            parent: None,
            name: String::new(),
            tab_type: Some("NormalStash".to_string()),
            listed_at: None,
            fetched_at: None,
            removed_at: None,
            items_digest: None,
        };
        let (realm, league) = (facts.realm.clone(), facts.league.clone());
        let (kind, id) = (facts.location_kind.clone(), facts.location_id.clone());
        let mut table = Table::of([row], |_| false);
        let location = table.number_or_add(&realm, &kind, &id, league.as_deref());
        let kept = Kept {
            item,
            class,
            category: crate::category::Category::none(),
            note: None,
            note_unread: false,
        };
        Lone::of(
            kept,
            table,
            location,
            crate::price::Joined {
                price,
                public: crate::price::TabPublic::Uncovered,
                site: crate::price::Sited::uncovered(),
            },
        )
    }

    /// A held item of `body`, at a tab with nothing else said of it.
    pub(crate) fn held_of(body: &str) -> Held {
        let facts = Facts {
            id: "i".to_string(),
            realm: "pc".to_string(),
            league: Some("Standard".to_string()),
            location_kind: "stash".to_string(),
            location_id: "t".to_string(),
            container: None,
            socketed_in: None,
            first_seen: 0,
            first_seen_age: None,
            last_seen: 0,
            last_seen_age: None,
            removed_at: None,
            removed_at_age: None,
        };
        Held::new(
            derive(facts, body),
            Place {
                realm: "pc".to_string(),
                league: Some("Standard".to_string()),
                kind: "stash".to_string(),
                id: "t".to_string(),
                name: None,
                tab_type: None,
                parent: None,
                container: None,
                socketed_in: None,
                cell: None,
                fetched_at: None,
                fetched_at_age: None,
                public: None,
                remove_only: None,
            },
            crate::class::Classed::BaseUnread,
            crate::category::Category::none(),
            crate::price::Priced::uncovered(),
            crate::price::Sited::uncovered(),
            None,
            false,
        )
    }

    /// The oracle holds a corpus to its reference bit for bit: a number
    /// that `==` takes for another (`-0.0` for `0.0`) is unlike it, so a
    /// table that loses the difference fails every test that holds it.
    #[test]
    fn a_held_item_is_the_same_only_bit_for_bit() {
        let held = held_of(r#"{"explicitMods": ["+1 to Strength"]}"#);
        let with = |n: f64| {
            let mut held = held.clone();
            held.item.lines[0].numbers[0] = Some(n);
            held
        };
        let (zero, negative) = (with(0.0), with(-0.0));
        assert!(zero == negative, "`==` takes the two zeros for one");
        assert!(!zero.same(&negative), "the oracle took them for one");
        assert!(zero.same(&zero.clone()));
    }

    /// Each key the basis serializes to is one part's, once, and each
    /// part says its own key's value, so a field added to the struct and
    /// left out of the list, or a part that reads its neighbour, fails
    /// here (#376).
    #[test]
    fn the_parts_are_the_keys_the_basis_serializes() {
        let basis = Basis {
            store: "s".into(),
            account: "a".into(),
            build: "b".into(),
            snapshot: Revision {
                response: 1,
                at: 2,
                facts_version: 3,
            },
            derivation: 4,
            classes: 5,
            categories: 6,
            beast_colours: 7,
            totals: 8,
            defences: 9,
            properties: 10,
            intent: 11,
            currency: 12,
            notes: 13,
        };
        let json = serde_json::to_value(&basis).expect("a basis serializes");
        let mut keys = Vec::new();
        for (key, value) in json.as_object().expect("an object") {
            match value.as_object() {
                Some(inner) => keys.extend(inner.keys().map(|k| format!("{key}.{k}"))),
                None => keys.push(key.clone()),
            }
        }
        let mut parts: Vec<String> = basis.parts().iter().map(|p| p.key.to_string()).collect();
        keys.sort();
        parts.sort();
        assert_eq!(parts, keys);
        for part in basis.parts() {
            let value = part.key.split('.').fold(&json, |v, k| &v[k]);
            let said = match (part.key, value.as_str()) {
                ("snapshot.at", _) => utc(value.as_i64().expect("an epoch")),
                (_, Some(text)) => text.to_string(),
                (_, None) => value.to_string(),
            };
            assert_eq!(part.value, said, "{}", part.key);
        }
    }

    /// The calendar is counted by hand, so it is held to dates worked
    /// outside it (Python's `datetime`): the epoch and the second before
    /// it, a leap day and the days around one, the century that is no
    /// leap year, a year's last second, and the year 2400.
    #[test]
    fn an_epoch_is_said_as_its_time_in_utc() {
        for (epoch, said) in [
            (0, "1970-01-01 00:00:00 UTC"),
            (-1, "1969-12-31 23:59:59 UTC"),
            (20, "1970-01-01 00:00:20 UTC"),
            (951782400, "2000-02-29 00:00:00 UTC"),
            (951868799, "2000-02-29 23:59:59 UTC"),
            (1709251199, "2024-02-29 23:59:59 UTC"),
            (1709251200, "2024-03-01 00:00:00 UTC"),
            (1760000000, "2025-10-09 08:53:20 UTC"),
            (4107542399, "2100-02-28 23:59:59 UTC"),
            (4107542400, "2100-03-01 00:00:00 UTC"),
            (1798761599, "2026-12-31 23:59:59 UTC"),
            (1798761600, "2027-01-01 00:00:00 UTC"),
            (13569465600, "2400-01-01 00:00:00 UTC"),
        ] {
            assert_eq!(utc(epoch), said, "{epoch}");
        }
    }
}
