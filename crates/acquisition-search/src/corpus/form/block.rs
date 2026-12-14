//! A kept block (the corpus layout's decision 5,
//! `roadmap/briefs/layout-4k.md`): what the kept file holds of one
//! location, its body as the corpus holds it with a table of the values
//! it names, so a load finds each value's number and copies rows, and
//! makes no item twice.
//!
//! - **A block is a body and the values it names.** Every number in it
//!   is local: the `n`th value of its kind in the block's own tables,
//!   written as a word `n + 1`, and `0` where a number may be absent. A
//!   block names no other block and no number of any corpus, so it
//!   decodes alone, and a key can state everything it was derived from
//!   (C98, the kept key).
//! - **A value is said once a block,** each in its own table, in the
//!   order the tables are read: the strings of each role, then the
//!   unread reasons, classes and categories, the sockets, the lists, the
//!   lines and the properties, each naming only what an earlier table
//!   holds. A line and a property are their words, as the corpus's index
//!   compares them (`line_words`, `property_words`), their strings and
//!   lists by local number. A list carries its kind ([`ListKind`]),
//!   which says what each of its words names, so a list the corpus holds
//!   once may be written once for each kind it is read as.
//! - **A string carries its hash, and so do a class, a category and an
//!   unread reason:** the hash a corpus finds that value by (`hash_of`),
//!   which a load trusts. It looks the hash up, compares the value on a
//!   hit and adds it on a miss, and hashes no text and no value it reads;
//!   a wrong hash costs a value held twice, never an item read as
//!   another, since a hit is taken only where the values are equal. A
//!   socket, a list, a line and a property are found by the hash of
//!   their words once their numbers are the corpus's: a few words, the
//!   one hash a carried value and a new one are found by.
//! - **The body follows its values:** what its location says
//!   ([`At`](super::At)), the words its fixed rows place, each fixed row
//!   with its lines, properties and requirements counted (the run is
//!   theirs in order, so a row's place in it is never written), the run,
//!   and the removed items, the leagues apart and what few items have
//!   ([`Rare`](super::Rare)), each by its row, rows in order.
//! - **Every fault is a miss** (C47, malformed input is no panic; C212,
//!   kept bytes are best effort): a count the bytes left cannot hold, a
//!   local number past its table, a word of no table, a list of another
//!   kind than its reader's or shorter than its kind's, a text that is
//!   not UTF-8, a row out of order, bytes left over. What decodes is
//!   safe for every reader of a body: each assumption a reader makes of
//!   one is checked here, and the property test reads every block that
//!   decodes through the handles and the document.
//!
//! The bytes, after one byte that is `0` for a location of no items and
//! `1` for a body, are written by [`Writer`](crate::kept::Writer): an
//! unsigned integer is LEB128, a signed one zigzag over that, a hash its
//! eight bytes, a number of a line its tag and its eight bytes.
//!
//! ```text
//! strings     each role: count; each hash; each length; the texts
//! unread      count; each: hash, the value as it keeps itself
//! classes     count; each: hash, the value as it keeps itself
//! categories  count; each: hash, the value as it keeps itself
//! sockets     count; each: group (tag, zigzag), colour, unread, type
//! lists       count; each: kind, length, words
//! lines       count; each: length, words (`line_words`)
//! properties  count; each: length, words (`property_words`)
//! body        at: realm, league, kind, id; the words placed: count,
//!             each; the items: count, each fixed row; the run; the
//!             removed: count, each row and when; the leagues apart:
//!             count, each row and league; the rare: count, each row and
//!             what it has
//! ```
#![allow(dead_code, reason = "the layout's types, read by its codec once it is written")]

use super::{At, Fixed, ROLES, Rare, SocketRec, Str, WORD};
use crate::category::Category;
use crate::class::Classed;
use crate::derive::Unread;

/// What a list's words name, written before them: a reader of a list
/// takes it only where its kind is the one it reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub(crate) enum ListKind {
    /// Strings of [`WORD`](super::WORD): a body's or a line's flags.
    Words = 0,
    /// Strings of [`SHOWN`](super::SHOWN): a property's values.
    Shown = 1,
    /// A body's texts: a string of `WORD` and one of `TEXT` by turns.
    Texts = 2,
    /// The three ages, each a string of `TEXT` or none.
    Ages = 3,
    /// Sockets.
    Sockets = 4,
    /// Unread reasons.
    Unreads = 5,
    /// The words and times a fixed row spills: three strings of `WORD`
    /// or none, then four words as they are.
    Spilled = 6,
    /// The six small numbers of [`Small::Wide`](super::Small::Wide):
    /// eighteen words as they are.
    Wide = 7,
}

/// What one word of a list names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Elem {
    /// A string of the role, or none.
    Str(usize),
    /// A socket, or none.
    Socket,
    /// An unread reason, or none.
    Unread,
    /// A word as it is.
    Raw,
}

/// A block's strings of one role: their hashes, and their texts, one
/// after another, with where each ends.
#[derive(Debug, Default)]
pub(crate) struct Texts {
    pub(crate) hashes: Vec<u64>,
    pub(crate) ends: Vec<u32>,
    pub(crate) text: Vec<u8>,
}

/// Runs of words, one after another, with where each ends: a block's
/// lists, lines or properties.
#[derive(Debug, Default)]
pub(crate) struct Runs {
    pub(crate) words: Vec<u32>,
    pub(crate) ends: Vec<u32>,
}

/// A block as it decodes (the module doc): its tables and its body, every
/// number local, every one checked. Made once and filled again by each
/// block a worker decodes, so a load asks the allocator for its buffers
/// once.
#[derive(Debug, Default)]
pub(crate) struct Block {
    pub(crate) strings: [Texts; ROLES],
    pub(crate) unreads: Vec<(u64, Unread)>,
    pub(crate) classes: Vec<(u64, Classed)>,
    pub(crate) categories: Vec<(u64, Category)>,
    pub(crate) sockets: Vec<SocketRec>,
    pub(crate) lists: Runs,
    pub(crate) kinds: Vec<ListKind>,
    pub(crate) lines: Runs,
    pub(crate) properties: Runs,
    /// What its location says: none where it holds no items, and then
    /// every table is empty.
    pub(crate) at: Option<At>,
    pub(crate) words: Vec<Option<Str<WORD>>>,
    pub(crate) fixed: Vec<Fixed>,
    pub(crate) run: Vec<u32>,
    pub(crate) removed: Vec<(u32, i64)>,
    pub(crate) leagues: Vec<(u32, Option<Str<WORD>>)>,
    pub(crate) rare: Vec<(u32, Rare)>,
}
