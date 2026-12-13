//! An item's normal form (the corpus layout's decisions 1 to 4 and 7,
//! `roadmap/briefs/layout-4.md`): what a corpus holds of its items, each
//! distinct value once and each item as numbers, read through the handles
//! (`handle.rs`) and by nothing else.
//!
//! - **A location still derives to today's structs, and the corpus
//!   holds none of them.** A location's items are derived, or decoded
//!   from their kept block, as [`Kept`](crate::kept::Kept) and its
//!   [`Item`](crate::derive::Item); the load makes their normal form, a
//!   location at a time, and drops them. The reference the tests hold
//!   every corpus to keeps the structs (`Corpus::derived_fresh`), so a
//!   table that loses anything shows there.
//! - **A segment** ([`Segment`]) is frozen tables of distinct values:
//!   strings, a table to each role (`WORD`, `HEADER`, …), so a term reads only the
//!   strings of the role it asks; whole lines ([`LineRec`], their rows
//!   and numbers beside them); whole properties ([`PropRec`], their
//!   pieces beside them); the small lists ([`Lists`]: flags, a body's
//!   texts, sockets, unread, a property's values, a line's flags); the
//!   sockets ([`SocketRec`]); and the classes, categories and unread
//!   reasons, whole. Nothing in a segment changes once it is made.
//! - **A number** names a value by its place in the tables of the
//!   segments a corpus carries, in order: segment 0's first, then the
//!   next's. So a number means the same in every corpus that carries the
//!   segment, and a body made over a list of segments reads alike in a
//!   corpus whose list begins with them. Each kind has its own type
//!   ([`Str`], [`LineN`], …), none of which is zero, so an absent one
//!   costs what a present one does.
//! - **The tables** ([`Tables`]) are a corpus's segments. The next corpus
//!   carries them and adds at most one, of the values its new bodies
//!   hold that no segment does. What finds a value's number (the index)
//!   is no part of them, and no ask reads it.
//! - **A body** ([`Body`]) is one location's items as deriving gave them
//!   and nothing else: a fixed row an item ([`Fixed`]) and one run of
//!   line and property numbers, each allocated once at its size, and
//!   never changed. An id of 64 lowercase hex digits is its 32 bytes, any
//!   other a string's number ([`Packed`]). The next corpus carries a body
//!   whose key stands, by pointer.
//! - **A placement** ([`Placement`]) is what a corpus adds to a body at
//!   a load: what the header reads of the location, the reason an unread
//!   tab type adds, the names an item socketed in another location's
//!   item takes, and each item's price, `public` and what the site shows
//!   as a column of numbers into the distinct values of the location.
//!   A reprice makes a placement and touches no body.
//! - **A holding** ([`Holding`]) is a body with its placement, as a
//!   corpus holds a location that holds items, in the corpus's order.

#![allow(dead_code)]

use std::num::NonZeroU32;
use std::sync::Arc;

use crate::category::Category;
use crate::class::Classed;
use crate::derive::Unread;
use crate::price::Joined;

use super::LocationPlace;

// The roles a string is held in, each its own table: what a term reads
// is the strings of one role, never every string.

/// GGG's own words: a rarity, a frame, a flag, a source, an array, a
/// container, a socket's colour or type, a realm, a league, a location's
/// kind.
pub(crate) const WORD: usize = 0;
/// An item's name, type line and base.
pub(crate) const HEADER: usize = 1;
/// A line's template, and each row's of a mod over several rows.
pub(crate) const TEMPLATE: usize = 2;
/// What a player reads: a line's text, a property's name, values, text
/// and pieces, the item level's row, the requirements' row.
pub(crate) const SHOWN: usize = 3;
/// What no term reads as shown: a note, the raw note, the help line, a
/// body's texts, an icon, an age.
pub(crate) const TEXT: usize = 4;
/// An id that is no 64 hex digits, an item's location's id, and the id
/// of what it is socketed in.
pub(crate) const ID: usize = 5;
/// How many roles there are.
pub(crate) const ROLES: usize = 6;

/// A string's number in the table of its role `R`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Str<const R: usize>(NonZeroU32);

/// A whole line's number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct LineN(NonZeroU32);

/// A whole property's number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct PropN(NonZeroU32);

/// A small list's number: a run of numbers of one kind, each list's
/// reader knowing which.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ListN(NonZeroU32);

/// A socket's number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct SocketN(NonZeroU32);

/// A class's number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ClassN(NonZeroU32);

/// A category's number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct CategoryN(NonZeroU32);

/// An unread reason's number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct UnreadN(NonZeroU32);

/// Where each of a segment's tables begins among the lineage's numbers
/// of its kind: the sum of the tables before it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Starts {
    pub(crate) strings: [u32; ROLES],
    pub(crate) lines: u32,
    pub(crate) properties: u32,
    pub(crate) lists: u32,
    pub(crate) sockets: u32,
    pub(crate) classes: u32,
    pub(crate) categories: u32,
    pub(crate) unreads: u32,
}

/// The strings of one role: one text, and where each ends in it.
#[derive(Debug, Default)]
pub(crate) struct Strings {
    text: Box<str>,
    ends: Box<[u32]>,
}

/// The small lists: one run of numbers, and where each list ends in it.
#[derive(Debug, Default)]
pub(crate) struct Lists {
    words: Box<[u32]>,
    ends: Box<[u32]>,
}

/// A whole line (`derive::Line`), its numbers and rows among the
/// segment's own.
#[derive(Debug, Clone, Copy)]
pub(crate) struct LineRec {
    pub(crate) source: Str<WORD>,
    pub(crate) template: Str<TEMPLATE>,
    pub(crate) text: Str<SHOWN>,
    /// Of [`Str`]s of [`WORD`]; none where it sets none.
    pub(crate) flags: Option<ListN>,
    /// Of [`Str`]s of [`WORD`]; none where it has none.
    pub(crate) flags_unknown: Option<ListN>,
    pub(crate) flags_unread: bool,
    /// Its numbers among the segment's.
    pub(crate) numbers: Span,
    /// Its rows among the segment's.
    pub(crate) rows: Span,
}

/// A row of a mod over several rows (`derive::Row`), its numbers among
/// the segment's.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RowRec {
    pub(crate) template: Str<TEMPLATE>,
    pub(crate) numbers: Span,
    pub(crate) first: Option<u32>,
}

/// A whole property (`derive::Property`), its pieces among the segment's.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PropRec {
    pub(crate) array: Str<WORD>,
    pub(crate) name: Str<SHOWN>,
    /// Of [`Str`]s of [`SHOWN`]; none where it has none.
    pub(crate) values: Option<ListN>,
    pub(crate) text: Str<SHOWN>,
    pub(crate) pieces: Span,
    pub(crate) divided: bool,
}

/// One piece of a property's row (`derive::Piece`).
#[derive(Debug, Clone, Copy)]
pub(crate) struct PieceRec {
    pub(crate) text: Str<SHOWN>,
    pub(crate) value: Option<u32>,
}

/// One socket (`derive::Socket`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct SocketRec {
    pub(crate) group: Option<i64>,
    pub(crate) colour: Option<Str<WORD>>,
    pub(crate) colour_unread: bool,
    pub(crate) kind: Option<Str<WORD>>,
}

/// A run among a segment's own: where it starts, and how long it is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Span {
    pub(crate) start: u32,
    pub(crate) len: u32,
}

/// Frozen tables of distinct values (the module doc).
#[derive(Debug, Default)]
pub(crate) struct Segment {
    pub(crate) starts: Starts,
    pub(crate) strings: [Strings; ROLES],
    pub(crate) lines: Box<[LineRec]>,
    pub(crate) rows: Box<[RowRec]>,
    /// The numbers of the segment's lines and rows.
    pub(crate) numbers: Box<[Option<f64>]>,
    pub(crate) properties: Box<[PropRec]>,
    pub(crate) pieces: Box<[PieceRec]>,
    pub(crate) lists: Lists,
    pub(crate) sockets: Box<[SocketRec]>,
    pub(crate) classes: Box<[Classed]>,
    pub(crate) categories: Box<[Category]>,
    pub(crate) unreads: Box<[Unread]>,
}

/// A corpus's segments, in order (the module doc), and the bytes they
/// held at the lineage's last whole load: when they hold twice that, the
/// next corpus is a whole load.
#[derive(Debug, Clone, Default)]
pub(crate) struct Tables {
    pub(crate) segments: Vec<Arc<Segment>>,
    pub(crate) whole: usize,
}

/// An item's id as its body holds it: 64 lowercase hex digits as their
/// 32 bytes, any other as a string's number in the first four.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Packed {
    bytes: [u8; 32],
    text: bool,
}

/// An item's small numbers, each an `i32` where it is one and not
/// [`Small::NONE`]: its item level, stack, level requirement,
/// unidentified tier and cell. An item with one that is not is
/// [`Small::Wide`], all of them in a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Small {
    Narrow([i32; 6]),
    /// Of six numbers, each as three words: a tag, then its low and high
    /// halves.
    Wide(ListN),
}

impl Small {
    /// An absent number among the narrow.
    pub(crate) const NONE: i32 = i32::MIN;
}

/// One item of a body (the module doc): its id, its facts, its header,
/// its small numbers and lists, its class and category, and where its
/// lines and properties lie in the body's run.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Fixed {
    pub(crate) id: Packed,
    // the facts (`derive::Facts`)
    pub(crate) realm: Str<WORD>,
    pub(crate) league: Option<Str<WORD>>,
    pub(crate) location_kind: Str<WORD>,
    pub(crate) location_id: Str<ID>,
    pub(crate) container: Option<Str<WORD>>,
    pub(crate) socketed_in: Option<Str<ID>>,
    pub(crate) first_seen: i64,
    pub(crate) last_seen: i64,
    pub(crate) removed_at: Option<i64>,
    /// The three ages, where any is said: a list of three, each a
    /// [`Str`] of [`TEXT`] or none.
    pub(crate) ages: Option<ListN>,
    // the header and the fields (`derive::Item`)
    pub(crate) name: Option<Str<HEADER>>,
    pub(crate) typeline: Option<Str<HEADER>>,
    pub(crate) base: Option<Str<HEADER>>,
    pub(crate) rarity: Option<Str<WORD>>,
    pub(crate) frame: Option<Str<WORD>>,
    pub(crate) item_level: Option<Str<SHOWN>>,
    pub(crate) requires: Option<Str<SHOWN>>,
    pub(crate) monster_level: Option<Str<SHOWN>>,
    pub(crate) note: Option<Str<TEXT>>,
    pub(crate) descr: Option<Str<TEXT>>,
    pub(crate) icon: Option<Str<TEXT>>,
    pub(crate) small: Small,
    /// Of [`Str`]s of [`WORD`]; none where it says no yes.
    pub(crate) flags: Option<ListN>,
    /// Key and value by turns, of [`WORD`] and [`TEXT`];
    /// none where it has none.
    pub(crate) texts: Option<ListN>,
    /// Of [`SocketN`]s; none where the body carries no `sockets`.
    pub(crate) sockets: Option<ListN>,
    /// Of [`UnreadN`]s; none where nothing is unread.
    pub(crate) unread: Option<ListN>,
    // what is kept beside it (`kept::Kept`)
    pub(crate) class: ClassN,
    pub(crate) category: CategoryN,
    pub(crate) raw_note: Option<Str<TEXT>>,
    pub(crate) note_unread: bool,
    /// Its lines, properties and requirements, in that order, from
    /// `run` in the body's run.
    pub(crate) run: u32,
    pub(crate) lines: u16,
    pub(crate) properties: u16,
    pub(crate) requirements: u16,
    /// Where the item it is socketed in lies in the same body, the last
    /// of that id: none where it is socketed in none, or in an item of
    /// another location.
    pub(crate) holder: Option<u32>,
}

/// One location's items (the module doc).
#[derive(Debug)]
pub(crate) struct Body {
    pub(crate) fixed: Box<[Fixed]>,
    /// Each item's line, property and requirement numbers
    /// ([`LineN`], [`PropN`]), as [`Fixed::run`] places them.
    pub(crate) run: Box<[NonZeroU32]>,
}

/// What a corpus adds to a body at a load (the module doc).
#[derive(Debug)]
pub(crate) struct Placement {
    /// What the header reads of the location.
    pub(crate) place: LocationPlace,
    /// The reason an unread tab type adds to each item's unread.
    pub(crate) tab_unread: Option<Unread>,
    /// The items socketed in an item of another location, each by where
    /// it lies in the body, with the name it takes: in that order.
    pub(crate) elsewhere: Box<[(u32, Option<String>)]>,
    /// The location's distinct prices, each with its `public` and what
    /// the site shows.
    pub(crate) joined: Box<[Joined]>,
    /// Each item's, by where it lies in the body.
    pub(crate) joined_of: Box<[u32]>,
}

/// A body with its placement, and where its first item lies in the
/// corpus's order (the module doc).
#[derive(Debug, Clone)]
pub(crate) struct Holding {
    pub(crate) body: Arc<Body>,
    pub(crate) placement: Arc<Placement>,
    pub(crate) start: u32,
}
