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
//!   and nothing else: a fixed row an item ([`Fixed`]) of what most
//!   items have, its container, rarity and frame a byte that places them
//!   among the body's words; what few items have beside it, by the item
//!   ([`Rare`]); and one run of line and property numbers, each allocated
//!   once at its size, and never changed. An id of 64 lowercase hex digits is its 32 bytes, any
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

use std::collections::HashMap;
use std::hash::{BuildHasher, BuildHasherDefault, Hash, Hasher};
use std::num::NonZeroU32;
use std::sync::Arc;

use crate::category::Category;
use crate::class::Classed;
use crate::derive::{Cell, Facts, Item, Line, Part, Piece, Property, Row, Socket, Unread};
use crate::kept::Kept;
use crate::price::{Column, Joined, PriceOf, Priced, Sited};

use super::Fx;

#[cfg_attr(
    not(test),
    allow(dead_code, reason = "read by its tests until a load reads blocks")
)]
mod block;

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

/// A number of one kind (the module doc): a value's place among the
/// lineage's values of that kind, from 0, held as one more so that none
/// is zero.
pub(crate) trait Number: Copy {
    fn of(at: u32) -> Self;
    fn at(self) -> u32;
}

macro_rules! numbers {
    ($($(#[$doc:meta])* $name:ident;)+) => {
        $(
            $(#[$doc])*
            #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
            pub(crate) struct $name(NonZeroU32);

            impl Number for $name {
                #[inline]
                fn of(at: u32) -> Self {
                    $name(NonZeroU32::MIN.saturating_add(at))
                }
                #[inline]
                fn at(self) -> u32 {
                    self.0.get() - 1
                }
            }
        )+
    };
}

numbers! {
    /// A whole line's number.
    LineN;
    /// A whole property's number.
    PropN;
    /// A small list's number: a run of numbers of one kind, each list's
    /// reader knowing which.
    ListN;
    /// A socket's number.
    SocketN;
    /// A class's number.
    ClassN;
    /// A category's number.
    CategoryN;
    /// An unread reason's number.
    UnreadN;
}

/// A string's number in the table of its role `R`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Str<const R: usize>(NonZeroU32);

impl<const R: usize> Number for Str<R> {
    #[inline]
    fn of(at: u32) -> Self {
        Str(NonZeroU32::MIN.saturating_add(at))
    }
    #[inline]
    fn at(self) -> u32 {
        self.0.get() - 1
    }
}

/// A number as a list's word, and back: a word is never zero.
fn word<N: Number>(n: N) -> u32 {
    n.at() + 1
}

/// A word of a list as the number it holds, none where it is zero.
fn number<N: Number>(word: u32) -> Option<N> {
    word.checked_sub(1).map(N::of)
}

/// An optional number as a word: zero where there is none.
fn word_of<N: Number>(n: Option<N>) -> u32 {
    n.map_or(0, word)
}

/// Where each of a segment's tables begins among the lineage's numbers
/// of its kind: the sum of the tables before it. Read as counts, what a
/// segment's tables hold.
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

impl Starts {
    /// Where the tables after these begin, these holding `counts`.
    fn after(self, counts: Starts) -> Starts {
        let mut strings = self.strings;
        for (at, n) in strings.iter_mut().zip(counts.strings) {
            *at += n;
        }
        Starts {
            strings,
            lines: self.lines + counts.lines,
            properties: self.properties + counts.properties,
            lists: self.lists + counts.lists,
            sockets: self.sockets + counts.sockets,
            classes: self.classes + counts.classes,
            categories: self.categories + counts.categories,
            unreads: self.unreads + counts.unreads,
        }
    }
}

/// The strings of one role: one text, and where each ends in it.
#[derive(Debug, Default)]
pub(crate) struct Strings {
    text: Box<str>,
    ends: Box<[u32]>,
}

impl Strings {
    #[inline]
    fn get(&self, at: usize) -> &str {
        let start = at.checked_sub(1).map_or(0, |before| self.ends[before]) as usize;
        &self.text[start..self.ends[at] as usize]
    }

    fn len(&self) -> usize {
        self.ends.len()
    }

    fn bytes(&self) -> usize {
        self.text.len() + std::mem::size_of_val(&*self.ends)
    }
}

/// The small lists: one run of numbers, and where each list ends in it.
#[derive(Debug, Default)]
pub(crate) struct Lists {
    words: Box<[u32]>,
    ends: Box<[u32]>,
}

impl Lists {
    #[inline]
    fn get(&self, at: usize) -> &[u32] {
        let start = at.checked_sub(1).map_or(0, |before| self.ends[before]) as usize;
        &self.words[start..self.ends[at] as usize]
    }

    fn len(&self) -> usize {
        self.ends.len()
    }

    fn bytes(&self) -> usize {
        std::mem::size_of_val(&*self.words) + std::mem::size_of_val(&*self.ends)
    }
}

/// What a value owns beyond its own size: the lengths of the strings
/// and lists it holds, each with what its items own (the corpus layout's
/// decision 9). A table or a column says its values' sizes and this, so
/// a reading counts a class's candidates as its bytes, not its pointers.
/// Each type's fields are named whole, so a field added is a field
/// counted.
pub(crate) trait Owns {
    fn owned(&self) -> usize;
}

impl Owns for String {
    fn owned(&self) -> usize {
        self.len()
    }
}

/// A word the program holds, which no value owns.
impl Owns for &'static str {
    fn owned(&self) -> usize {
        0
    }
}

impl<T: Owns> Owns for Option<T> {
    fn owned(&self) -> usize {
        self.as_ref().map_or(0, Owns::owned)
    }
}

impl<T: Owns> Owns for Box<T> {
    fn owned(&self) -> usize {
        std::mem::size_of::<T>() + (**self).owned()
    }
}

impl<T: Owns> Owns for [T] {
    fn owned(&self) -> usize {
        std::mem::size_of_val(self) + self.iter().map(Owns::owned).sum::<usize>()
    }
}

impl<T: Owns> Owns for Vec<T> {
    fn owned(&self) -> usize {
        self.as_slice().owned()
    }
}

impl Owns for Part {
    fn owned(&self) -> usize {
        match self {
            Part::Field(s)
            | Part::Properties(s)
            | Part::Lines(s)
            | Part::Flags(s)
            | Part::Numbers(s) => s.owned(),
            Part::Body
            | Part::Sockets
            | Part::SocketGroup
            | Part::SocketColour
            | Part::Class(_)
            | Part::Total(_)
            | Part::Price(_)
            | Part::Site(_)
            | Part::TabType
            | Part::Colour
            | Part::Percentile(_)
            | Part::Weight => 0,
        }
    }
}

impl Owns for Unread {
    fn owned(&self) -> usize {
        let Unread {
            part,
            problem,
            line: _,
            name,
            socket: _,
        } = self;
        part.owned() + problem.owned() + name.owned()
    }
}

impl Owns for Classed {
    fn owned(&self) -> usize {
        match self {
            Classed::Is(name) => name.owned(),
            Classed::All(names) => names.owned(),
            Classed::Among { candidates, why } => candidates.owned() + why.owned(),
            Classed::Open(why) => why.owned(),
            Classed::BaseUnread => 0,
            Classed::FrameUnread { candidates } => candidates.owned(),
            Classed::BestiaryUnread {
                candidates,
                otherwise,
            } => candidates.owned() + otherwise.owned(),
        }
    }
}

impl Owns for PriceOf {
    fn owned(&self) -> usize {
        let PriceOf {
            kind,
            amount: _,
            amount_unread,
            lot: _,
            lot_unread,
            currency,
            text,
            side,
            from,
            why,
            order: _,
        } = self;
        kind.owned()
            + amount_unread.owned()
            + lot_unread.owned()
            + currency.owned()
            + text.owned()
            + side.owned()
            + from.owned()
            + why.owned()
    }
}

impl Owns for Priced {
    fn owned(&self) -> usize {
        match self {
            Priced::Is(price) => price.owned(),
            Priced::None { kind, why } => kind.owned() + why.owned(),
            Priced::Open(why) => why.owned(),
        }
    }
}

impl Owns for Sited {
    fn owned(&self) -> usize {
        match self {
            Sited::Open(why) => why.owned(),
            Sited::Search | Sited::None | Sited::Removed => 0,
        }
    }
}

impl Owns for Joined {
    fn owned(&self) -> usize {
        let Joined {
            price,
            public: _,
            site,
        } = self;
        price.owned() + site.owned()
    }
}

impl Owns for (u32, Option<String>) {
    fn owned(&self) -> usize {
        self.1.owned()
    }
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

impl Span {
    #[inline]
    fn range(self) -> std::ops::Range<usize> {
        self.start as usize..(self.start + self.len) as usize
    }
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

impl Segment {
    /// What its tables hold, each counted.
    fn counts(&self) -> Starts {
        let n = |len: usize| len as u32;
        Starts {
            strings: std::array::from_fn(|role| n(self.strings[role].len())),
            lines: n(self.lines.len()),
            properties: n(self.properties.len()),
            lists: n(self.lists.len()),
            sockets: n(self.sockets.len()),
            classes: n(self.classes.len()),
            categories: n(self.categories.len()),
            unreads: n(self.unreads.len()),
        }
    }

    /// A line's numbers, or a row's.
    #[inline]
    pub(crate) fn numbers(&self, span: Span) -> &[Option<f64>] {
        &self.numbers[span.range()]
    }

    /// A line's rows.
    #[inline]
    pub(crate) fn rows(&self, span: Span) -> &[RowRec] {
        &self.rows[span.range()]
    }

    /// A property's pieces.
    #[inline]
    pub(crate) fn pieces(&self, span: Span) -> &[PieceRec] {
        &self.pieces[span.range()]
    }

    /// Each table's bytes, from its length, by name (the corpus layout's
    /// decision 9): what its values hold, not what the allocator gave
    /// them.
    pub(crate) fn bytes(&self) -> Vec<(&'static str, usize)> {
        const ROLE: [&str; ROLES] = [
            "strings, words",
            "strings, headers",
            "strings, templates",
            "strings, shown",
            "strings, texts",
            "strings, ids",
        ];
        let size = |slice: usize, of: usize| slice * of;
        let mut bytes: Vec<(&'static str, usize)> = ROLE
            .iter()
            .zip(&self.strings)
            .map(|(name, strings)| (*name, strings.bytes()))
            .collect();
        bytes.extend([
            (
                "lines",
                size(self.lines.len(), std::mem::size_of::<LineRec>())
                    + size(self.rows.len(), std::mem::size_of::<RowRec>())
                    + size(self.numbers.len(), std::mem::size_of::<Option<f64>>()),
            ),
            (
                "properties",
                size(self.properties.len(), std::mem::size_of::<PropRec>())
                    + size(self.pieces.len(), std::mem::size_of::<PieceRec>()),
            ),
            ("lists", self.lists.bytes()),
            (
                "sockets",
                size(self.sockets.len(), std::mem::size_of::<SocketRec>()),
            ),
            (
                "classes, categories and unread",
                self.classes.owned() + self.categories.owned() + self.unreads.owned(),
            ),
        ]);
        bytes
    }
}

/// A corpus's segments, in order (the module doc), and the bytes they
/// held at the lineage's last whole load: when they hold twice that, the
/// next corpus is a whole load.
#[derive(Debug, Clone, Default)]
pub(crate) struct Tables {
    pub(crate) segments: Vec<Arc<Segment>>,
    pub(crate) whole: usize,
}

impl Tables {
    /// The segment a number of the kind `start` reads lies in, and its
    /// place there: the first segment's where it holds it, the fast way,
    /// and the last whose tables begin at or before it otherwise.
    #[inline]
    fn find(&self, at: u32, start: impl Fn(&Starts) -> u32) -> (&Segment, usize) {
        let segments = &self.segments;
        let s = match segments.get(1) {
            Some(second) if at >= start(&second.starts) => {
                segments.partition_point(|seg| start(&seg.starts) <= at) - 1
            }
            _ => 0,
        };
        let seg = &segments[s];
        (seg, (at - start(&seg.starts)) as usize)
    }

    #[inline]
    pub(crate) fn str<const R: usize>(&self, s: Str<R>) -> &str {
        let (seg, at) = self.find(s.at(), |starts| starts.strings[R]);
        seg.strings[R].get(at)
    }

    #[inline]
    pub(crate) fn opt<const R: usize>(&self, s: Option<Str<R>>) -> Option<&str> {
        s.map(|s| self.str(s))
    }

    #[inline]
    pub(crate) fn line(&self, n: LineN) -> (&Segment, &LineRec) {
        let (seg, at) = self.find(n.at(), |starts| starts.lines);
        (seg, &seg.lines[at])
    }

    #[inline]
    pub(crate) fn property(&self, n: PropN) -> (&Segment, &PropRec) {
        let (seg, at) = self.find(n.at(), |starts| starts.properties);
        (seg, &seg.properties[at])
    }

    #[inline]
    pub(crate) fn list(&self, n: ListN) -> &[u32] {
        let (seg, at) = self.find(n.at(), |starts| starts.lists);
        seg.lists.get(at)
    }

    /// A list, or none where there is none.
    #[inline]
    pub(crate) fn list_or_none(&self, n: Option<ListN>) -> &[u32] {
        n.map_or(&[], |n| self.list(n))
    }

    #[inline]
    pub(crate) fn socket(&self, n: SocketN) -> &SocketRec {
        let (seg, at) = self.find(n.at(), |starts| starts.sockets);
        &seg.sockets[at]
    }

    #[inline]
    pub(crate) fn class(&self, n: ClassN) -> &Classed {
        let (seg, at) = self.find(n.at(), |starts| starts.classes);
        &seg.classes[at]
    }

    #[inline]
    pub(crate) fn category(&self, n: CategoryN) -> &Category {
        let (seg, at) = self.find(n.at(), |starts| starts.categories);
        &seg.categories[at]
    }

    #[inline]
    pub(crate) fn unread(&self, n: UnreadN) -> &Unread {
        let (seg, at) = self.find(n.at(), |starts| starts.unreads);
        &seg.unreads[at]
    }

    /// Each string of a list of strings of the role `R`.
    pub(crate) fn strs<const R: usize>(
        &self,
        list: Option<ListN>,
    ) -> impl ExactSizeIterator<Item = &str> + DoubleEndedIterator + Clone + '_ {
        self.list_or_none(list)
            .iter()
            .map(|&w| number::<Str<R>>(w).map_or("", |s| self.str(s)))
    }

    /// What every segment's tables hold, by bytes.
    pub(crate) fn bytes(&self) -> usize {
        self.segments
            .iter()
            .flat_map(|seg| seg.bytes())
            .map(|(_, n)| n)
            .sum()
    }

    /// Whether the tables hold twice what they held at the lineage's last
    /// whole load, so that the next corpus is one (decision 2).
    pub(crate) fn doubled(&self) -> bool {
        self.bytes() >= self.whole.saturating_mul(2)
    }
}

// ---- an item's id ---------------------------------------------------------------------------

/// An item's id as its body holds it: 64 lowercase hex digits as their
/// 32 bytes, any other as a string's number in the first four.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Packed {
    bytes: [u8; 32],
    text: bool,
}

const HEX: &[u8; 16] = b"0123456789abcdef";

impl Packed {
    /// The 32 bytes of 64 lowercase hex digits, none of any other text.
    pub(crate) fn hex(id: &str) -> Option<[u8; 32]> {
        let digits = id.as_bytes();
        if digits.len() != 64 {
            return None;
        }
        let nibble = |d: u8| match d {
            b'0'..=b'9' => Some(d - b'0'),
            b'a'..=b'f' => Some(d - b'a' + 10),
            _ => None,
        };
        let mut bytes = [0u8; 32];
        for (byte, [high, low]) in bytes.iter_mut().zip(digits.as_chunks::<2>().0) {
            *byte = nibble(*high)? << 4 | nibble(*low)?;
        }
        Some(bytes)
    }

    /// The id as its text says it ([`Id`]).
    #[inline]
    pub(crate) fn read<'a>(&'a self, tables: &'a Tables) -> Id<'a> {
        if self.text {
            let [a, b, c, d, ..] = self.bytes;
            Id::Text(tables.str(Str::<ID>::of(u32::from_le_bytes([a, b, c, d]))))
        } else {
            Id::Packed(&self.bytes)
        }
    }
}

/// An item's id (decision 4): as its body holds it, and equal, hashed,
/// ordered and printed as its text is, a packed id against a text one
/// included. Its text is made where it is printed ([`Id::text`]).
#[derive(Debug, Clone, Copy)]
pub enum Id<'a> {
    /// 64 lowercase hex digits, as their 32 bytes.
    Packed(&'a [u8; 32]),
    Text(&'a str),
}

/// An id's text, made where it is read ([`Id::text`]).
#[derive(Debug, Clone, Copy)]
pub enum IdText<'a> {
    Packed([u8; 64]),
    Text(&'a str),
}

impl std::ops::Deref for IdText<'_> {
    type Target = str;
    fn deref(&self) -> &str {
        match self {
            // hex digits are ASCII, so this is the text whole
            IdText::Packed(digits) => std::str::from_utf8(digits).unwrap_or_default(),
            IdText::Text(text) => text,
        }
    }
}

impl<'a> Id<'a> {
    /// The id's text.
    #[inline]
    pub fn text(self) -> IdText<'a> {
        match self {
            Id::Packed(bytes) => {
                let mut digits = [0u8; 64];
                for ([high, low], byte) in digits.as_chunks_mut::<2>().0.iter_mut().zip(bytes) {
                    *high = HEX[usize::from(byte >> 4)];
                    *low = HEX[usize::from(byte & 0xf)];
                }
                IdText::Packed(digits)
            }
            Id::Text(text) => IdText::Text(text),
        }
    }
}

impl std::fmt::Display for Id<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text())
    }
}

impl PartialEq for Id<'_> {
    fn eq(&self, other: &Id<'_>) -> bool {
        match (self, other) {
            (Id::Packed(a), Id::Packed(b)) => a == b,
            (Id::Text(a), Id::Text(b)) => a == b,
            _ => *self.text() == *other.text(),
        }
    }
}

impl Eq for Id<'_> {}

impl PartialEq<str> for Id<'_> {
    fn eq(&self, other: &str) -> bool {
        match self {
            Id::Packed(bytes) => Packed::hex(other).is_some_and(|other| other == **bytes),
            Id::Text(text) => *text == other,
        }
    }
}

impl PartialEq<&str> for Id<'_> {
    fn eq(&self, other: &&str) -> bool {
        *self == **other
    }
}

impl PartialEq<String> for Id<'_> {
    fn eq(&self, other: &String) -> bool {
        *self == **other
    }
}

impl Ord for Id<'_> {
    fn cmp(&self, other: &Id<'_>) -> std::cmp::Ordering {
        match (self, other) {
            // lowercase hex orders as its bytes do
            (Id::Packed(a), Id::Packed(b)) => a.cmp(b),
            (Id::Text(a), Id::Text(b)) => a.cmp(b),
            _ => (*self.text()).cmp(&*other.text()),
        }
    }
}

impl Id<'_> {
    /// How this orders against the text `other`, as its own text would
    /// ([`Ord`]), making no text of either where both are packed.
    pub(crate) fn cmp_text(&self, other: &str) -> std::cmp::Ordering {
        match (self, Packed::hex(other)) {
            (Id::Packed(a), Some(b)) => (**a).cmp(&b),
            (Id::Text(a), _) => (*a).cmp(other),
            (Id::Packed(_), None) => (*self.text()).cmp(other),
        }
    }
}

impl PartialOrd for Id<'_> {
    fn partial_cmp(&self, other: &Id<'_>) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// As its text hashes, as `str` writes itself to a hasher.
impl Hash for Id<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write(self.text().as_bytes());
        state.write_u8(0xff);
    }
}

// ---- a body ---------------------------------------------------------------------------------

/// An item's small numbers, each an `i32` where it is one and not
/// [`Small::NONE`]: its item level, stack, level requirement,
/// unidentified tier and cell. An item with one that is not is
/// [`Small::Wide`], all of them in a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Small {
    /// The item level, the level required and the cell, where it has no
    /// stack and no tier: what most items have ([`Small::NARROW`]).
    Narrow([i32; 4]),
    /// Of six numbers, each as three words: a tag, then its low and high
    /// halves.
    Wide(ListN),
}

impl Small {
    /// An absent number among the narrow.
    pub(crate) const NONE: i32 = i32::MIN;

    /// Where each of the six lies among the narrow four: none where a
    /// narrow item has none (the stack and the tier).
    pub(crate) const NARROW: [Option<usize>; 6] = [Some(0), None, Some(1), None, Some(2), Some(3)];
}

/// The six small numbers of an item, as [`Small`] orders them.
type Six = [Option<i64>; 6];

fn six(item: &Item) -> Six {
    [
        item.ilvl,
        item.stack,
        item.reqlevel,
        item.unidentified_tier,
        item.cell.map(|c| c.x),
        item.cell.map(|c| c.y),
    ]
}

/// One item of a body (the module doc): its id, its facts but those its
/// location says for every item ([`At`]) and those only a removed item
/// has ([`Body::removed`]), its header, its small numbers and lists, its
/// class and category, and where its lines and properties lie in the
/// body's run.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Fixed {
    pub(crate) id: Packed,
    // the facts (`derive::Facts`) but what its location says ([`At`]),
    // what only a removed item has ([`Body::removed`]) and what few
    // items have ([`Rare`]): a word its place in the body's words
    // ([`Body::words`]), a time in 32 bits, each [`SPILLED`] where it is
    // not, and then in [`Rare::spilled`]; the container's high bit says
    // whether the item has a [`Rare`] ([`HAS_RARE`])
    pub(crate) container: u8,
    pub(crate) first_seen: u32,
    pub(crate) last_seen: u32,
    // the header and the fields (`derive::Item`)
    pub(crate) name: Option<Str<HEADER>>,
    pub(crate) typeline: Option<Str<HEADER>>,
    pub(crate) base: Option<Str<HEADER>>,
    pub(crate) rarity: u8,
    pub(crate) frame: u8,
    pub(crate) item_level: Option<Str<SHOWN>>,
    pub(crate) requires: Option<Str<SHOWN>>,
    pub(crate) monster_level: Option<Str<SHOWN>>,
    pub(crate) descr: Option<Str<TEXT>>,
    pub(crate) icon: Option<Str<TEXT>>,
    pub(crate) small: Small,
    /// Of [`Str`]s of [`WORD`]; none where it says no yes.
    pub(crate) flags: Option<ListN>,
    /// Key and value by turns, of [`WORD`] and [`TEXT`]; none where it
    /// has none.
    pub(crate) texts: Option<ListN>,
    // what is kept beside it (`kept::Kept`)
    pub(crate) class: ClassN,
    pub(crate) category: CategoryN,
    /// Its lines, properties and requirements, in that order, from
    /// `run` in the body's run.
    pub(crate) run: u32,
    pub(crate) lines: u32,
    pub(crate) properties: u32,
    pub(crate) requirements: u32,
}

/// A word's place or a time that [`Fixed`] does not hold itself: the
/// value is in the item's [`Rare::spilled`]. A word's place is seven
/// bits, so a body places 127 words.
pub(crate) const SPILLED_WORD: u8 = 0x7f;
/// The bit of [`Fixed::container`] that says the item has a [`Rare`]: an
/// item without one is never looked for among them.
pub(crate) const HAS_RARE: u8 = 0x80;
pub(crate) const SPILLED: u32 = u32::MAX;

/// What few items have, held beside the fixed row by the item's row
/// ([`Body::rare`]): counted over the owner's copy, each field is on a
/// sixth of the items or fewer (`transients.md`, "What the fixed row
/// holds"), so a row of its own for each would be paid by every item
/// (`roadmap/briefs/layout-4t.md`, decision 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Rare {
    pub(crate) socketed_in: Option<Str<ID>>,
    /// Where the item it is socketed in lies in the same body, the last
    /// of that id: none where it is socketed in none, or in an item of
    /// another location.
    pub(crate) holder: Option<Holder>,
    pub(crate) note: Option<Str<TEXT>>,
    pub(crate) raw_note: Option<Str<TEXT>>,
    pub(crate) note_unread: bool,
    /// The three ages, where any is said: a list of three, each a
    /// [`Str`] of [`TEXT`] or none.
    pub(crate) ages: Option<ListN>,
    /// Of [`SocketN`]s; none where the body carries no `sockets`.
    pub(crate) sockets: Option<ListN>,
    /// Of [`UnreadN`]s; none where nothing is unread.
    pub(crate) unread: Option<ListN>,
    /// Where any of the fixed row's words or times is [`SPILLED`]: seven
    /// words, the container, the rarity and the frame each a [`Str`] of
    /// [`WORD`] or none, then the two times, each low half then high.
    pub(crate) spilled: Option<ListN>,
}

impl Rare {
    /// What an item that has none of it has.
    pub(crate) const NONE: Rare = Rare {
        socketed_in: None,
        holder: None,
        note: None,
        raw_note: None,
        note_unread: false,
        ages: None,
        sockets: None,
        unread: None,
        spilled: None,
    };
}

/// Where an item's holder lies in its body: its row, held one above it,
/// so that none takes no byte of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Holder(NonZeroU32);

impl Holder {
    fn of(row: u32) -> Holder {
        Holder(NonZeroU32::MIN.saturating_add(row))
    }

    pub(crate) fn row(self) -> u32 {
        self.0.get() - 1
    }
}

impl Fixed {
    /// The six small numbers.
    pub(crate) fn six(&self, tables: &Tables) -> Six {
        match self.small {
            Small::Narrow(narrow) => Small::NARROW.map(|at| {
                at.map(|at| narrow[at])
                    .filter(|n| *n != Small::NONE)
                    .map(i64::from)
            }),
            Small::Wide(list) => {
                let words = tables.list(list);
                std::array::from_fn(|at| {
                    let w = &words[at * 3..at * 3 + 3];
                    (w[0] == 1).then(|| (u64::from(w[1]) | u64::from(w[2]) << 32) as i64)
                })
            }
        }
    }

    /// Where its lines lie in the body's run, then its properties, then
    /// its requirements.
    #[inline]
    pub(crate) fn lines_at(&self) -> std::ops::Range<usize> {
        let start = self.run as usize;
        start..start + self.lines as usize
    }

    #[inline]
    pub(crate) fn properties_at(&self) -> std::ops::Range<usize> {
        let start = (self.run + self.lines) as usize;
        start..start + self.properties as usize
    }

    #[inline]
    pub(crate) fn requirements_at(&self) -> std::ops::Range<usize> {
        let start = (self.run + self.lines + self.properties) as usize;
        start..start + self.requirements as usize
    }
}

/// What a location says of every item it holds (the corpus layout's
/// decision 11): their realm, its kind and id, and the league of each
/// but those its body names apart ([`Body::leagues`]). Said once, on its
/// body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct At {
    pub(crate) realm: Str<WORD>,
    pub(crate) league: Option<Str<WORD>>,
    pub(crate) kind: Str<WORD>,
    pub(crate) id: Str<ID>,
}

/// One location's items (the module doc), one at least.
#[derive(Debug)]
pub(crate) struct Body {
    /// What its location says of them all: its first item's.
    pub(crate) at: At,
    pub(crate) fixed: Box<[Fixed]>,
    /// Each item's line, property and requirement numbers
    /// ([`LineN`], [`PropN`]), as [`Fixed::run`] places them.
    pub(crate) run: Box<[NonZeroU32]>,
    /// Each removed item by where it lies, with when it left, in that
    /// order: what only a removed item has. Empty under a live read.
    pub(crate) removed: Box<[(u32, i64)]>,
    /// Each item whose league is not [`At::league`] by where it lies,
    /// with its own, in that order: a removed character item, which keeps
    /// the league it left in.
    pub(crate) leagues: Box<[(u32, Option<Str<WORD>>)]>,
    /// The words its items' containers, rarities and frames are, each
    /// once: what [`Fixed::container`], [`Fixed::rarity`] and
    /// [`Fixed::frame`] name by their place.
    pub(crate) words: Box<[Option<Str<WORD>>]>,
    /// Each item that has any of [`Rare`] by where it lies, in that order.
    pub(crate) rare: Box<[(u32, Rare)]>,
}

impl Body {
    /// What it holds, by bytes, from its lengths: its fixed rows, its
    /// run, and what some items have apart.
    pub(crate) fn bytes(&self) -> (usize, usize, usize) {
        (
            std::mem::size_of_val(&*self.fixed),
            std::mem::size_of_val(&*self.run),
            std::mem::size_of::<At>()
                + std::mem::size_of_val(&*self.removed)
                + std::mem::size_of_val(&*self.leagues)
                + std::mem::size_of_val(&*self.words)
                + std::mem::size_of_val(&*self.rare),
        )
    }

    /// What few items have of the item at `row` ([`Rare`]).
    #[inline]
    pub(crate) fn rare(&self, row: u32) -> &Rare {
        if self.fixed[row as usize].container & HAS_RARE == 0 {
            return &Rare::NONE;
        }
        match self.rare.binary_search_by_key(&row, |(at, _)| *at) {
            Ok(at) => &self.rare[at].1,
            Err(_) => &Rare::NONE,
        }
    }

    /// The word a fixed row names by `n`, the `at`th of its spilled.
    fn word(&self, tables: &Tables, row: u32, n: u8, at: usize) -> Option<Str<WORD>> {
        match n {
            SPILLED_WORD => self
                .rare(row)
                .spilled
                .and_then(|list| number(tables.list(list)[at])),
            n => self.words[usize::from(n)],
        }
    }

    /// The container of the item at `row`.
    #[inline]
    pub(crate) fn container(&self, tables: &Tables, row: u32) -> Option<Str<WORD>> {
        self.word(
            tables,
            row,
            self.fixed[row as usize].container & !HAS_RARE,
            0,
        )
    }

    /// The rarity of the item at `row`.
    #[inline]
    pub(crate) fn rarity(&self, tables: &Tables, row: u32) -> Option<Str<WORD>> {
        self.word(tables, row, self.fixed[row as usize].rarity, 1)
    }

    /// The frame of the item at `row`.
    #[inline]
    pub(crate) fn frame(&self, tables: &Tables, row: u32) -> Option<Str<WORD>> {
        self.word(tables, row, self.fixed[row as usize].frame, 2)
    }

    /// When the item at `row` was first seen and last seen.
    pub(crate) fn seen(&self, tables: &Tables, row: u32) -> (i64, i64) {
        let fixed = &self.fixed[row as usize];
        if fixed.first_seen != SPILLED && fixed.last_seen != SPILLED {
            return (i64::from(fixed.first_seen), i64::from(fixed.last_seen));
        }
        let words = self
            .rare(row)
            .spilled
            .map_or(&[0u32; 7][..], |list| tables.list(list));
        let time = |at: usize| (u64::from(words[at]) | u64::from(words[at + 1]) << 32) as i64;
        (time(3), time(5))
    }

    /// When the item at `row` left, none where it is not removed.
    #[inline]
    pub(crate) fn removed_at(&self, row: u32) -> Option<i64> {
        self.removed
            .binary_search_by_key(&row, |(at, _)| *at)
            .ok()
            .map(|at| self.removed[at].1)
    }

    /// The league of the item at `row`.
    #[inline]
    pub(crate) fn league(&self, row: u32) -> Option<Str<WORD>> {
        match self.leagues.binary_search_by_key(&row, |(at, _)| *at) {
            Ok(at) => self.leagues[at].1,
            Err(_) => self.at.league,
        }
    }
}

/// What a corpus adds to a body at a load (the module doc). Its place
/// is no part of it: the location table says it ([`Holding::location`]).
#[derive(Debug)]
pub(crate) struct Placement {
    /// The items socketed in an item of another location, each by where
    /// it lies in the body, with the name it takes: in that order.
    pub(crate) elsewhere: Box<[(u32, Option<String>)]>,
    /// Each item's price, `public` and what the site shows, by where it
    /// lies in the body.
    pub(crate) prices: Column,
}

impl Placement {
    /// A placement of the names `elsewhere` and the prices `prices`.
    pub(crate) fn of(elsewhere: Box<[(u32, Option<String>)]>, prices: Column) -> Placement {
        Placement { elsewhere, prices }
    }

    /// The name an item socketed in another location's item takes: none
    /// where it is no such item.
    pub(crate) fn elsewhere(&self, row: u32) -> Option<Option<&str>> {
        self.elsewhere
            .binary_search_by_key(&row, |(at, _)| *at)
            .ok()
            .map(|at| self.elsewhere[at].1.as_deref())
    }

    /// The item's price, `public` and what the site shows.
    #[inline]
    pub(crate) fn joined(&self, row: u32) -> &Joined {
        self.prices.get(row)
    }

    /// What it holds, by bytes, from its lengths: the price column, and
    /// the rest beside it, each distinct price and each name with what it
    /// owns.
    pub(crate) fn bytes(&self) -> (usize, usize) {
        (
            std::mem::size_of_val(&*self.prices.of),
            std::mem::size_of::<Placement>()
                + self.prices.distinct.owned()
                + self.elsewhere.owned(),
        )
    }
}

/// A body with its placement, where its first item lies in the corpus's
/// order, and its location's number in the corpus's location table,
/// which says its place (the module doc).
#[derive(Debug, Clone)]
pub(crate) struct Holding {
    pub(crate) body: Arc<Body>,
    pub(crate) placement: Arc<Placement>,
    pub(crate) start: u32,
    pub(crate) location: u32,
}

/// What a corpus holds of its items (the module doc): its tables, its
/// holdings in its order, and the holding each item lies in, by its
/// place in that order.
#[derive(Debug, Clone, Default)]
pub(crate) struct Form {
    pub(crate) tables: Tables,
    pub(crate) holdings: Vec<Holding>,
    pub(crate) of_item: Box<[u32]>,
}

impl Form {
    /// The form of `holdings`, laid in that order from the first item:
    /// each one's start set where it lies.
    pub(crate) fn of(tables: Tables, mut holdings: Vec<Holding>) -> Form {
        let count: usize = holdings.iter().map(|h| h.body.fixed.len()).sum();
        let mut of_item = Vec::with_capacity(count);
        for (n, holding) in holdings.iter_mut().enumerate() {
            holding.start = of_item.len() as u32;
            of_item.extend(std::iter::repeat_n(n as u32, holding.body.fixed.len()));
        }
        Form {
            tables,
            holdings,
            of_item: of_item.into_boxed_slice(),
        }
    }

    /// The form of `holdings` whose starts are set and of `of_item`, the
    /// holding each item lies in, made by the read that laid them
    /// ([`Form::of`]'s column, made once: `transients.md`, L9).
    pub(crate) fn laid(tables: Tables, holdings: Vec<Holding>, of_item: Box<[u32]>) -> Form {
        debug_assert!(holdings.iter().enumerate().all(|(n, h)| {
            h.body.fixed.is_empty() || of_item.get(h.start as usize) == Some(&(n as u32))
        }));
        Form {
            tables,
            holdings,
            of_item,
        }
    }

    /// How many items it holds.
    #[inline]
    pub(crate) fn len(&self) -> usize {
        self.of_item.len()
    }

    /// What it holds by bytes, each table and column by name, from their
    /// lengths (the corpus layout's decision 9): each segment's tables
    /// summed by table, the bodies' fixed rows and runs, the placements'
    /// price columns and the rest of them, and the holdings with the
    /// column of where each item lies. A body or a placement two corpora
    /// share is counted in each.
    pub(crate) fn bytes(&self) -> Vec<(&'static str, usize)> {
        let mut bytes: Vec<(&'static str, usize)> = Vec::new();
        for seg in &self.tables.segments {
            for (name, n) in seg.bytes() {
                match bytes.iter_mut().find(|(have, _)| *have == name) {
                    Some((_, sum)) => *sum += n,
                    None => bytes.push((name, n)),
                }
            }
        }
        let (mut fixed, mut run, mut apart, mut prices, mut placements) = (0, 0, 0, 0, 0);
        for holding in &self.holdings {
            let (f, r, a) = holding.body.bytes();
            let (p, rest) = holding.placement.bytes();
            (fixed, run, apart) = (fixed + f, run + r, apart + a);
            (prices, placements) = (prices + p, placements + rest);
        }
        bytes.extend([
            ("bodies, fixed rows", fixed),
            ("bodies, runs", run),
            ("bodies, what their location and some items say", apart),
            ("placements, price columns", prices),
            ("placements, the rest", placements),
            (
                "holdings and where each item lies",
                std::mem::size_of_val(&*self.holdings) + std::mem::size_of_val(&*self.of_item),
            ),
        ]);
        bytes
    }

    /// The holding the item at `at` lies in, and its row there.
    #[inline]
    pub(crate) fn at(&self, at: usize) -> (&Holding, u32) {
        let holding = &self.holdings[self.of_item[at] as usize];
        (holding, at as u32 - holding.start)
    }
}

// ---- making a segment -----------------------------------------------------------------------

/// The bytes a table being made grows by: a chunk at a time, each made
/// once at its size, so no table is grown by a doubling whose freed
/// blocks the system allocator keeps (`audits/corpus-layout-2026-12/
/// reports/alloc.md`).
const CHUNK: usize = 1 << 18;

/// A table being made, a chunk at a time ([`CHUNK`]).
#[derive(Debug)]
struct Grow<T> {
    chunks: Vec<Vec<T>>,
    len: usize,
}

impl<T> Default for Grow<T> {
    fn default() -> Grow<T> {
        Grow {
            chunks: Vec::new(),
            len: 0,
        }
    }
}

impl<T> Grow<T> {
    const EACH: usize = if std::mem::size_of::<T>() == 0 {
        CHUNK
    } else if std::mem::size_of::<T>() >= CHUNK {
        1
    } else {
        CHUNK / std::mem::size_of::<T>()
    };

    fn push(&mut self, value: T) {
        match self.chunks.last_mut() {
            Some(chunk) if chunk.len() < Self::EACH => chunk.push(value),
            _ => {
                let mut chunk = Vec::with_capacity(Self::EACH);
                chunk.push(value);
                self.chunks.push(chunk);
            }
        }
        self.len += 1;
    }

    #[inline]
    fn get(&self, at: usize) -> &T {
        &self.chunks[at / Self::EACH][at % Self::EACH]
    }

    /// The table whole, made once at its size.
    fn freeze(self) -> Box<[T]> {
        let mut whole = Vec::with_capacity(self.len);
        for chunk in self.chunks {
            whole.extend(chunk);
        }
        whole.into_boxed_slice()
    }
}

/// Runs being made, each within one chunk ([`CHUNK`]), and where each
/// lies: strings of one role, or the small lists.
#[derive(Debug, Default)]
struct Runs<T> {
    chunks: Vec<Vec<T>>,
    /// Each run's chunk, start and length.
    at: Grow<(u32, u32, u32)>,
    total: usize,
}

impl<T: Clone> Runs<T> {
    fn push(&mut self, run: &[T]) {
        let each = (CHUNK / std::mem::size_of::<T>().max(1)).max(run.len());
        let room = self
            .chunks
            .last()
            .is_some_and(|chunk| chunk.capacity() - chunk.len() >= run.len());
        if !room {
            self.chunks.push(Vec::with_capacity(each));
        }
        let c = self.chunks.len() - 1;
        let chunk = &mut self.chunks[c];
        let start = chunk.len();
        chunk.extend_from_slice(run);
        self.at.push((c as u32, start as u32, run.len() as u32));
        self.total += run.len();
    }

    #[inline]
    fn get(&self, at: usize) -> &[T] {
        let (c, start, len) = *self.at.get(at);
        &self.chunks[c as usize][start as usize..(start + len) as usize]
    }

    fn len(&self) -> usize {
        self.at.len
    }

    /// The runs whole, one after another, and where each ends.
    fn freeze(self) -> (Vec<T>, Box<[u32]>) {
        let mut whole = Vec::with_capacity(self.total);
        let mut ends = Vec::with_capacity(self.at.len);
        for at in 0..self.at.len {
            let (c, start, len) = *self.at.get(at);
            whole.extend_from_slice(
                &self.chunks[c as usize][start as usize..(start + len) as usize],
            );
            ends.push(whole.len() as u32);
        }
        (whole, ends.into_boxed_slice())
    }
}

/// A segment being made: its tables, growing.
#[derive(Debug, Default)]
struct Building {
    strings: [Runs<u8>; ROLES],
    lines: Grow<LineRec>,
    rows: Grow<RowRec>,
    numbers: Grow<Option<f64>>,
    properties: Grow<PropRec>,
    pieces: Grow<PieceRec>,
    lists: Runs<u32>,
    sockets: Grow<SocketRec>,
    classes: Grow<Classed>,
    categories: Grow<Category>,
    unreads: Grow<Unread>,
}

impl Building {
    fn counts(&self) -> Starts {
        let n = |len: usize| len as u32;
        Starts {
            strings: std::array::from_fn(|role| n(self.strings[role].len())),
            lines: n(self.lines.len),
            properties: n(self.properties.len),
            lists: n(self.lists.len()),
            sockets: n(self.sockets.len),
            classes: n(self.classes.len),
            categories: n(self.categories.len),
            unreads: n(self.unreads.len),
        }
    }

    fn freeze(self, starts: Starts) -> Segment {
        let strings = self.strings.map(|runs| {
            let (text, ends) = runs.freeze();
            Strings {
                // each run was a whole `str`, so they are one
                text: String::from_utf8(text).unwrap_or_default().into_boxed_str(),
                ends,
            }
        });
        let (words, ends) = self.lists.freeze();
        Segment {
            starts,
            strings,
            lines: self.lines.freeze(),
            rows: self.rows.freeze(),
            numbers: self.numbers.freeze(),
            properties: self.properties.freeze(),
            pieces: self.pieces.freeze(),
            lists: Lists {
                words: words.into_boxed_slice(),
                ends,
            },
            sockets: self.sockets.freeze(),
            classes: self.classes.freeze(),
            categories: self.categories.freeze(),
            unreads: self.unreads.freeze(),
        }
    }
}

/// Every value a body may name, by its number: a corpus's tables, or a
/// making's, carried and new. What a kept block is written from
/// (`block.rs`).
#[cfg_attr(
    not(test),
    allow(
        dead_code,
        reason = "read by a block's tests until a load reads blocks"
    )
)]
pub(crate) trait Values {
    /// The segment a number of the kind `start` reads lies in, and its
    /// place there.
    fn value(&self, at: u32, start: &dyn Fn(&Starts) -> u32) -> (&dyn Local, usize);
}

impl Values for Tables {
    fn value(&self, at: u32, start: &dyn Fn(&Starts) -> u32) -> (&dyn Local, usize) {
        let (seg, at) = self.find(at, start);
        (seg, at)
    }
}

impl Values for Making {
    fn value(&self, at: u32, start: &dyn Fn(&Starts) -> u32) -> (&dyn Local, usize) {
        self.local(at, start)
    }
}

/// A segment's own tables, frozen or being made: what an index compares a
/// value with.
pub(crate) trait Local {
    #[cfg_attr(
        not(test),
        allow(
            dead_code,
            reason = "read by a block's tests until a load reads blocks"
        )
    )]
    fn string(&self, role: usize, at: usize) -> &str;
    /// A string's bytes, as [`Local::string`] reads them.
    fn string_bytes(&self, role: usize, at: usize) -> &[u8];
    fn line(&self, at: usize) -> &LineRec;
    fn row(&self, at: usize) -> &RowRec;
    fn number(&self, at: usize) -> Option<f64>;
    fn property(&self, at: usize) -> &PropRec;
    fn piece(&self, at: usize) -> &PieceRec;
    fn list(&self, at: usize) -> &[u32];
    fn socket(&self, at: usize) -> &SocketRec;
    fn class(&self, at: usize) -> &Classed;
    fn category(&self, at: usize) -> &Category;
    fn unread(&self, at: usize) -> &Unread;
}

impl Local for Segment {
    fn string(&self, role: usize, at: usize) -> &str {
        self.strings[role].get(at)
    }
    fn string_bytes(&self, role: usize, at: usize) -> &[u8] {
        self.strings[role].get(at).as_bytes()
    }
    fn line(&self, at: usize) -> &LineRec {
        &self.lines[at]
    }
    fn row(&self, at: usize) -> &RowRec {
        &self.rows[at]
    }
    fn number(&self, at: usize) -> Option<f64> {
        self.numbers[at]
    }
    fn property(&self, at: usize) -> &PropRec {
        &self.properties[at]
    }
    fn piece(&self, at: usize) -> &PieceRec {
        &self.pieces[at]
    }
    fn list(&self, at: usize) -> &[u32] {
        self.lists.get(at)
    }
    fn socket(&self, at: usize) -> &SocketRec {
        &self.sockets[at]
    }
    fn class(&self, at: usize) -> &Classed {
        &self.classes[at]
    }
    fn category(&self, at: usize) -> &Category {
        &self.categories[at]
    }
    fn unread(&self, at: usize) -> &Unread {
        &self.unreads[at]
    }
}

impl Local for Building {
    fn string(&self, role: usize, at: usize) -> &str {
        // each run was a whole `str`
        std::str::from_utf8(self.strings[role].get(at)).unwrap_or_default()
    }
    fn string_bytes(&self, role: usize, at: usize) -> &[u8] {
        self.strings[role].get(at)
    }
    fn line(&self, at: usize) -> &LineRec {
        self.lines.get(at)
    }
    fn row(&self, at: usize) -> &RowRec {
        self.rows.get(at)
    }
    fn number(&self, at: usize) -> Option<f64> {
        *self.numbers.get(at)
    }
    fn property(&self, at: usize) -> &PropRec {
        self.properties.get(at)
    }
    fn piece(&self, at: usize) -> &PieceRec {
        self.pieces.get(at)
    }
    fn list(&self, at: usize) -> &[u32] {
        self.lists.get(at)
    }
    fn socket(&self, at: usize) -> &SocketRec {
        self.sockets.get(at)
    }
    fn class(&self, at: usize) -> &Classed {
        self.classes.get(at)
    }
    fn category(&self, at: usize) -> &Category {
        self.categories.get(at)
    }
    fn unread(&self, at: usize) -> &Unread {
        self.unreads.get(at)
    }
}

/// A number as three words: whether it is, then its bits' halves, so
/// that two are one only where they are bit for bit.
fn number_words(n: Option<f64>, out: &mut Vec<u32>) {
    let bits = n.map_or(0, f64::to_bits);
    out.extend([u32::from(n.is_some()), bits as u32, (bits >> 32) as u32]);
}

/// A line's words: the one form an index hashes and compares, of a line
/// made or held alike.
fn line_words(local: &dyn Local, rec: &LineRec, out: &mut Vec<u32>) {
    out.extend([
        word(rec.source),
        word(rec.template),
        word(rec.text),
        word_of(rec.flags),
        word_of(rec.flags_unknown),
        u32::from(rec.flags_unread),
        rec.numbers.len,
    ]);
    for at in rec.numbers.range() {
        number_words(local.number(at), out);
    }
    out.push(rec.rows.len);
    for at in rec.rows.range() {
        let row = local.row(at);
        out.extend([
            word(row.template),
            row.first.map_or(0, |f| f + 1),
            row.numbers.len,
        ]);
        for n in row.numbers.range() {
            number_words(local.number(n), out);
        }
    }
}

/// A property's words, as [`line_words`] is a line's.
fn property_words(local: &dyn Local, rec: &PropRec, out: &mut Vec<u32>) {
    out.extend([
        word(rec.array),
        word(rec.name),
        word_of(rec.values),
        word(rec.text),
        u32::from(rec.divided),
        rec.pieces.len,
    ]);
    for at in rec.pieces.range() {
        let piece = local.piece(at);
        out.extend([word(piece.text), piece.value.map_or(0, |v| v + 1)]);
    }
}

/// Words being read back, as [`line_words`] or [`property_words`] wrote
/// them: a word past their end reads as none.
struct Words<'w> {
    words: &'w [u32],
    at: usize,
}

impl Words<'_> {
    fn next(&mut self) -> u32 {
        let word = self.words.get(self.at).copied().unwrap_or_default();
        self.at += 1;
        word
    }

    fn next_n<const N: usize>(&mut self) -> [u32; N] {
        std::array::from_fn(|_| self.next())
    }
}

/// The hash of words or bytes, its bits mixed so that every one of them
/// may pick a shard and a bucket.
fn hash_of(value: impl Hash) -> u64 {
    let x = Fx::default().hash_one(value);
    (x ^ (x >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9) ^ (x >> 32)
}

/// A hasher that passes on the hash it is given ([`hash_of`]'s).
#[derive(Default)]
struct Passed(u64);

impl Hasher for Passed {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = self.0.rotate_left(8) ^ u64::from(*b);
        }
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = n;
    }
}

/// How many maps an index's numbers are spread over, by their hash: each
/// stays small, so none grows by a doubling of large blocks ([`CHUNK`]).
const SHARDS: usize = 64;

/// What finds a value's number by its hash (decision 3): the numbers by
/// hash, a map to each shard, and beside them the numbers whose hash an
/// earlier value's already stood at. Made for a load and dropped with
/// it: no ask reads it.
#[derive(Debug)]
struct Index {
    shards: Vec<HashMap<u64, u32, BuildHasherDefault<Passed>>>,
    collided: Vec<(u64, u32)>,
}

impl Default for Index {
    fn default() -> Index {
        Index {
            shards: (0..SHARDS).map(|_| HashMap::default()).collect(),
            collided: Vec::new(),
        }
    }
}

impl Index {
    fn find(&self, hash: u64, mut is: impl FnMut(u32) -> bool) -> Option<u32> {
        let shard = &self.shards[(hash >> 58) as usize % SHARDS];
        shard.get(&hash).copied().filter(|&n| is(n)).or_else(|| {
            self.collided
                .iter()
                .find(|(h, n)| *h == hash && is(*n))
                .map(|(_, n)| *n)
        })
    }

    fn insert(&mut self, hash: u64, n: u32) {
        let shard = &mut self.shards[(hash >> 58) as usize % SHARDS];
        match shard.entry(hash) {
            std::collections::hash_map::Entry::Vacant(at) => {
                at.insert(n);
            }
            std::collections::hash_map::Entry::Occupied(_) => self.collided.push((hash, n)),
        }
    }
}

/// An index for each table of a segment.
#[derive(Debug, Default)]
struct Indexes {
    strings: [Index; ROLES],
    lines: Index,
    properties: Index,
    lists: Index,
    sockets: Index,
    classes: Index,
    categories: Index,
    unreads: Index,
}

/// A load's making of the normal form (the module doc): the segments it
/// carries, frozen, the one it adds, growing, and the index of every
/// value of both. A body is made over all of them; once the load is
/// done, the new segment is frozen and the index dropped.
#[derive(Debug)]
pub(crate) struct Making {
    earlier: Vec<Arc<Segment>>,
    starts: Starts,
    new: Building,
    index: Indexes,
    /// Two lists of words lent to each value's making, so that none
    /// makes its own.
    words: Vec<u32>,
    held: Vec<u32>,
    whole: usize,
    /// Whether the index holds the carried segments' values yet: made at
    /// the first value a load asks of it, so a load that makes no body
    /// makes no index.
    indexed: bool,
    /// What a kept block's local numbers are among these tables, lent to
    /// each block made a body (`block.rs`).
    #[cfg_attr(
        not(test),
        allow(
            dead_code,
            reason = "read by a block's tests until a load reads blocks"
        )
    )]
    maps: block::Maps,
}

impl Making {
    /// A making over `tables`, carried: its index made anew from their
    /// segments. None carried is a whole load.
    pub(crate) fn over(tables: &Tables) -> Making {
        let starts = tables
            .segments
            .last()
            .map_or(Starts::default(), |seg| seg.starts.after(seg.counts()));
        Making {
            earlier: tables.segments.clone(),
            starts,
            new: Building::default(),
            index: Indexes::default(),
            words: Vec::new(),
            held: Vec::new(),
            whole: tables.whole,
            indexed: false,
            maps: block::Maps::default(),
        }
    }

    /// The carried segments' values entered in the index, once.
    fn index(&mut self) {
        if self.indexed {
            return;
        }
        self.indexed = true;
        let earlier = std::mem::take(&mut self.earlier);
        for seg in &earlier {
            self.index_segment(seg);
        }
        self.earlier = earlier;
    }

    /// Every value of a carried segment entered in the index.
    fn index_segment(&mut self, seg: &Segment) {
        let starts = seg.starts;
        let mut words = std::mem::take(&mut self.words);
        for role in 0..ROLES {
            for at in 0..seg.strings[role].len() {
                let hash = hash_of(seg.strings[role].get(at));
                self.index.strings[role].insert(hash, starts.strings[role] + at as u32);
            }
        }
        for at in 0..seg.lines.len() {
            words.clear();
            line_words(seg, &seg.lines[at], &mut words);
            self.index
                .lines
                .insert(hash_of(&words), starts.lines + at as u32);
        }
        for at in 0..seg.properties.len() {
            words.clear();
            property_words(seg, &seg.properties[at], &mut words);
            self.index
                .properties
                .insert(hash_of(&words), starts.properties + at as u32);
        }
        for at in 0..seg.lists.len() {
            self.index
                .lists
                .insert(hash_of(seg.lists.get(at)), starts.lists + at as u32);
        }
        // a socket is hashed as itself, as a new one is looked up
        for at in 0..seg.sockets.len() {
            self.index
                .sockets
                .insert(hash_of(seg.sockets[at]), starts.sockets + at as u32);
        }
        for at in 0..seg.classes.len() {
            self.index
                .classes
                .insert(hash_of(&seg.classes[at]), starts.classes + at as u32);
        }
        for at in 0..seg.categories.len() {
            self.index
                .categories
                .insert(hash_of(&seg.categories[at]), starts.categories + at as u32);
        }
        for at in 0..seg.unreads.len() {
            self.index
                .unreads
                .insert(hash_of(&seg.unreads[at]), starts.unreads + at as u32);
        }
        self.words = words;
    }

    /// The segment a number of the kind `start` reads lies in, carried or
    /// new, and its place there.
    fn local(&self, at: u32, start: impl Fn(&Starts) -> u32) -> (&dyn Local, usize) {
        if at >= start(&self.starts) {
            return (&self.new, (at - start(&self.starts)) as usize);
        }
        let s = self.earlier.partition_point(|seg| start(&seg.starts) <= at) - 1;
        let seg = &self.earlier[s];
        (&**seg, (at - start(&seg.starts)) as usize)
    }

    fn string_at(&self, role: usize, at: u32) -> &[u8] {
        let (local, at) = self.local(at, |s| s.strings[role]);
        local.string_bytes(role, at)
    }

    /// The number of `text` in the table of the role `R`, entered where
    /// it is not.
    pub(crate) fn string<const R: usize>(&mut self, text: &str) -> Str<R> {
        Str::of(self.string_hashed(R, text.as_bytes(), hash_of(text)))
    }

    /// The number of the text `bytes` hashes to `hash` in the table of
    /// `role`, entered where it is not: what [`Making::string`] does once
    /// it has hashed a text, and a kept block's string, whose hash is
    /// trusted (`block.rs`), does as it stands. `bytes` are UTF-8.
    fn string_hashed(&mut self, role: usize, bytes: &[u8], hash: u64) -> u32 {
        if let Some(n) = self.index.strings[role].find(hash, |n| self.string_at(role, n) == bytes) {
            return n;
        }
        let n = self.starts.strings[role] + self.new.strings[role].len() as u32;
        self.new.strings[role].push(bytes);
        self.index.strings[role].insert(hash, n);
        n
    }

    fn opt<const R: usize>(&mut self, text: Option<&str>) -> Option<Str<R>> {
        text.map(|text| self.string(text))
    }

    /// The number of the list `words`, entered where it is not.
    fn list(&mut self, words: &[u32]) -> ListN {
        let hash = hash_of(words);
        let found = self.index.lists.find(hash, |n| {
            let (local, at) = self.local(n, |s| s.lists);
            local.list(at) == words
        });
        if let Some(n) = found {
            return ListN::of(n);
        }
        let n = self.starts.lists + self.new.lists.len() as u32;
        self.new.lists.push(words);
        self.index.lists.insert(hash, n);
        ListN::of(n)
    }

    /// A list of strings of the role `R`, none where there are none.
    fn strings<'s, const R: usize>(
        &mut self,
        texts: impl IntoIterator<Item = &'s str>,
    ) -> Option<ListN> {
        let words: Vec<u32> = texts
            .into_iter()
            .map(|text| word(self.string::<R>(text)))
            .collect();
        (!words.is_empty()).then(|| self.list(&words))
    }

    /// The number of the line, entered where it is not.
    fn line(&mut self, line: &Line) -> LineN {
        let source = self.string::<WORD>(&line.source);
        let template = self.string::<TEMPLATE>(&line.template);
        let text = self.string::<SHOWN>(&line.text);
        let flags = self.strings::<WORD>(line.flags.iter().map(String::as_str));
        let flags_unknown = self.strings::<WORD>(line.flags_unknown.iter().map(String::as_str));
        let rows: Vec<Str<TEMPLATE>> = line
            .rows
            .iter()
            .map(|row| self.string::<TEMPLATE>(&row.template))
            .collect();
        let mut words = std::mem::take(&mut self.words);
        words.clear();
        words.extend([
            word(source),
            word(template),
            word(text),
            word_of(flags),
            word_of(flags_unknown),
            u32::from(line.flags_unread),
            line.numbers.len() as u32,
        ]);
        for n in &line.numbers {
            number_words(*n, &mut words);
        }
        words.push(line.rows.len() as u32);
        for (row, template) in line.rows.iter().zip(&rows) {
            words.extend([
                word(*template),
                row.first.map_or(0, |f| f as u32 + 1),
                row.numbers.len() as u32,
            ]);
            for n in &row.numbers {
                number_words(*n, &mut words);
            }
        }
        let n = self.line_of_words(&words);
        self.words = words;
        n
    }

    /// The number of the line whose words ([`line_words`]) are `words`,
    /// entered where it is not: a line made from deriving's struct and
    /// one a kept block holds are found and made by this alone.
    fn line_of_words(&mut self, words: &[u32]) -> LineN {
        let hash = hash_of(words);
        let mut held = std::mem::take(&mut self.held);
        let found = self.index.lines.find(hash, |n| {
            let (local, at) = self.local(n, |s| s.lines);
            held.clear();
            line_words(local, local.line(at), &mut held);
            held == words
        });
        self.held = held;
        if let Some(n) = found {
            return LineN::of(n);
        }
        // the words read back: each was made by `line_words`' rule
        let mut read = Words { words, at: 0 };
        let [source, template, text, flags, flags_unknown, flags_unread] = read.next_n();
        let numbers = self.numbers_read(&mut read);
        let rows = read.next();
        let first_row = self.new.rows.len;
        for _ in 0..rows {
            let [template, first] = read.next_n();
            let numbers = self.numbers_read(&mut read);
            self.new.rows.push(RowRec {
                template: Str::of(template.saturating_sub(1)),
                numbers,
                first: first.checked_sub(1),
            });
        }
        let n = self.starts.lines + self.new.lines.len as u32;
        self.new.lines.push(LineRec {
            source: Str::of(source.saturating_sub(1)),
            template: Str::of(template.saturating_sub(1)),
            text: Str::of(text.saturating_sub(1)),
            flags: number(flags),
            flags_unknown: number(flags_unknown),
            flags_unread: flags_unread != 0,
            numbers,
            rows: Span {
                start: first_row as u32,
                len: rows,
            },
        });
        self.index.lines.insert(hash, n);
        LineN::of(n)
    }

    /// The numbers [`number_words`] wrote at `read`, their count first,
    /// put among the new segment's.
    fn numbers_read(&mut self, read: &mut Words<'_>) -> Span {
        let start = self.new.numbers.len as u32;
        let len = read.next();
        for _ in 0..len {
            let [is, low, high] = read.next_n();
            let bits = u64::from(low) | u64::from(high) << 32;
            self.new
                .numbers
                .push((is != 0).then(|| f64::from_bits(bits)));
        }
        Span { start, len }
    }

    /// The number of the property, entered where it is not.
    fn property(&mut self, property: &Property) -> PropN {
        let array = self.string::<WORD>(&property.array);
        let name = self.string::<SHOWN>(&property.name);
        let values = self.strings::<SHOWN>(property.values.iter().map(String::as_str));
        let text = self.string::<SHOWN>(&property.text);
        let pieces: Vec<PieceRec> = property
            .pieces
            .iter()
            .map(|piece| PieceRec {
                text: self.string::<SHOWN>(&piece.text),
                value: piece.value.map(|v| v as u32),
            })
            .collect();
        let mut words = std::mem::take(&mut self.words);
        words.clear();
        words.extend([
            word(array),
            word(name),
            word_of(values),
            word(text),
            u32::from(property.divided),
            pieces.len() as u32,
        ]);
        for piece in &pieces {
            words.extend([word(piece.text), piece.value.map_or(0, |v| v + 1)]);
        }
        let n = self.property_of_words(&words);
        self.words = words;
        n
    }

    /// The number of the property whose words ([`property_words`]) are
    /// `words`, entered where it is not, as [`Making::line_of_words`].
    fn property_of_words(&mut self, words: &[u32]) -> PropN {
        let hash = hash_of(words);
        let mut held = std::mem::take(&mut self.held);
        let found = self.index.properties.find(hash, |n| {
            let (local, at) = self.local(n, |s| s.properties);
            held.clear();
            property_words(local, local.property(at), &mut held);
            held == words
        });
        self.held = held;
        if let Some(n) = found {
            return PropN::of(n);
        }
        let mut read = Words { words, at: 0 };
        let [array, name, values, text, divided, len] = read.next_n();
        let start = self.new.pieces.len as u32;
        for _ in 0..len {
            let [text, value] = read.next_n();
            self.new.pieces.push(PieceRec {
                text: Str::of(text.saturating_sub(1)),
                value: value.checked_sub(1),
            });
        }
        let n = self.starts.properties + self.new.properties.len as u32;
        self.new.properties.push(PropRec {
            array: Str::of(array.saturating_sub(1)),
            name: Str::of(name.saturating_sub(1)),
            values: number(values),
            text: Str::of(text.saturating_sub(1)),
            pieces: Span { start, len },
            divided: divided != 0,
        });
        self.index.properties.insert(hash, n);
        PropN::of(n)
    }

    /// The number of the socket, entered where it is not.
    fn socket(&mut self, socket: &Socket) -> SocketN {
        let rec = SocketRec {
            group: socket.group,
            colour: self.opt::<WORD>(socket.colour.as_deref()),
            colour_unread: socket.colour_unread,
            kind: self.opt::<WORD>(socket.kind.as_deref()),
        };
        self.socket_rec(rec)
    }

    /// The number of a socket whose strings are numbered, entered where
    /// it is not.
    fn socket_rec(&mut self, rec: SocketRec) -> SocketN {
        let hash = hash_of(rec);
        let found = self.index.sockets.find(hash, |n| {
            let (local, at) = self.local(n, |s| s.sockets);
            *local.socket(at) == rec
        });
        if let Some(n) = found {
            return SocketN::of(n);
        }
        let n = self.starts.sockets + self.new.sockets.len as u32;
        self.new.sockets.push(rec);
        self.index.sockets.insert(hash, n);
        SocketN::of(n)
    }

    /// The number of a class, entered where it is not. A class, a
    /// category and an unread reason hold no number, so `==` compares
    /// them exactly.
    fn class(&mut self, class: &Classed) -> ClassN {
        self.class_hashed(class, hash_of(class))
    }

    /// [`Making::class`] of a value whose hash is `hash`: a kept block's,
    /// which is trusted (`block.rs`).
    fn class_hashed(&mut self, class: &Classed, hash: u64) -> ClassN {
        let found = self.index.classes.find(hash, |n| {
            let (local, at) = self.local(n, |s| s.classes);
            local.class(at) == class
        });
        if let Some(n) = found {
            return ClassN::of(n);
        }
        let n = self.starts.classes + self.new.classes.len as u32;
        self.new.classes.push(class.clone());
        self.index.classes.insert(hash, n);
        ClassN::of(n)
    }

    /// The number of a category, as [`Making::class`].
    fn category(&mut self, category: &Category) -> CategoryN {
        self.category_hashed(category, hash_of(category))
    }

    /// [`Making::category`] of a value whose hash is `hash`: a kept block's,
    /// which is trusted (`block.rs`).
    fn category_hashed(&mut self, category: &Category, hash: u64) -> CategoryN {
        let found = self.index.categories.find(hash, |n| {
            let (local, at) = self.local(n, |s| s.categories);
            local.category(at) == category
        });
        if let Some(n) = found {
            return CategoryN::of(n);
        }
        let n = self.starts.categories + self.new.categories.len as u32;
        self.new.categories.push(category.clone());
        self.index.categories.insert(hash, n);
        CategoryN::of(n)
    }

    /// The number of an unread reason, as [`Making::class`].
    fn unread(&mut self, unread: &Unread) -> UnreadN {
        self.unread_hashed(unread, hash_of(unread))
    }

    /// [`Making::unread`] of a value whose hash is `hash`: a kept block's,
    /// which is trusted (`block.rs`).
    fn unread_hashed(&mut self, unread: &Unread, hash: u64) -> UnreadN {
        let found = self.index.unreads.find(hash, |n| {
            let (local, at) = self.local(n, |s| s.unreads);
            local.unread(at) == unread
        });
        if let Some(n) = found {
            return UnreadN::of(n);
        }
        let n = self.starts.unreads + self.new.unreads.len as u32;
        self.new.unreads.push(unread.clone());
        self.index.unreads.insert(hash, n);
        UnreadN::of(n)
    }

    /// A location's items as a body (the module doc), each made once at
    /// its size; what they hold that no segment does is entered in the
    /// new one. `items` lie as the location's items do; none where there
    /// are none.
    pub(crate) fn body(&mut self, items: &[Kept]) -> Option<Body> {
        self.body_named(items, true)
    }

    /// [`Making::body`], what each socketed item is socketed in found
    /// among the body's own items where `within` says so, and left to the
    /// whole corpus where it does not.
    pub(crate) fn body_named(&mut self, items: &[Kept], within: bool) -> Option<Body> {
        let first = &items.first()?.item.facts;
        self.index();
        let at = At {
            realm: self.string(&first.realm),
            league: self.opt(first.league.as_deref()),
            kind: self.string(&first.location_kind),
            id: self.string(&first.location_id),
        };
        let run_len: usize = items
            .iter()
            .map(|k| k.item.lines.len() + k.item.properties.len() + k.item.requirements.len())
            .sum();
        let mut run: Vec<NonZeroU32> = Vec::with_capacity(run_len);
        let mut fixed: Vec<Fixed> = Vec::with_capacity(items.len());
        let removed = items
            .iter()
            .filter(|k| k.item.facts.removed_at.is_some())
            .count();
        let mut removed: Vec<(u32, i64)> = Vec::with_capacity(removed);
        let mut leagues: Vec<(u32, Option<Str<WORD>>)> = Vec::new();
        let mut words: Vec<Option<Str<WORD>>> = Vec::new();
        let mut rare: Vec<(u32, Rare)> = Vec::new();
        for (row, kept) in items.iter().enumerate() {
            let facts = &kept.item.facts;
            let (made, made_rare) = self.fixed(kept, &mut run, &mut words);
            fixed.push(made);
            if made_rare != Rare::NONE {
                rare.push((row as u32, made_rare));
            }
            if let Some(left) = facts.removed_at {
                removed.push((row as u32, left));
            }
            let league = self.opt(facts.league.as_deref());
            if league != at.league {
                leagues.push((row as u32, league));
            }
        }
        // what each socketed item is socketed in, among the body's own:
        // the last of that id, as a location's names are read
        if within && items.iter().any(|k| k.item.facts.socketed_in.is_some()) {
            let mut by_id: HashMap<&str, u32> = HashMap::with_capacity(items.len());
            for (at, kept) in items.iter().enumerate() {
                by_id.insert(&kept.item.facts.id, at as u32);
            }
            for (row, rare) in &mut rare {
                rare.holder = items[*row as usize]
                    .item
                    .facts
                    .socketed_in
                    .as_deref()
                    .and_then(|holder| by_id.get(holder).copied())
                    .map(Holder::of);
            }
        }
        Some(Body {
            at,
            fixed: fixed.into_boxed_slice(),
            run: run.into_boxed_slice(),
            removed: removed.into_boxed_slice(),
            leagues: leagues.into_boxed_slice(),
            words: words.into_boxed_slice(),
            rare: rare.into_boxed_slice(),
        })
    }

    /// One item's fixed row and what few items have, its lines and
    /// properties put on `run` and its words on its body's `words`.
    fn fixed(
        &mut self,
        kept: &Kept,
        run: &mut Vec<NonZeroU32>,
        words: &mut Vec<Option<Str<WORD>>>,
    ) -> (Fixed, Rare) {
        let Kept {
            item,
            class,
            category,
            note,
            note_unread,
        } = kept;
        // the realm, the league, the location and when it left are the
        // body's ([`At`], [`Body::removed`])
        let Facts {
            id,
            container,
            socketed_in,
            first_seen,
            first_seen_age,
            last_seen,
            last_seen_age,
            removed_at_age,
            ..
        } = &item.facts;
        let packed = match Packed::hex(id) {
            Some(bytes) => Packed { bytes, text: false },
            None => {
                let mut bytes = [0u8; 32];
                bytes[..4].copy_from_slice(&self.string::<ID>(id).at().to_le_bytes());
                Packed { bytes, text: true }
            }
        };
        let ages = [first_seen_age, last_seen_age, removed_at_age];
        let ages = ages.iter().any(|age| age.is_some()).then(|| {
            let words = ages.map(|age| word_of(self.opt::<TEXT>(age.as_deref())));
            self.list(&words)
        });
        let small = six(item);
        let narrow = |n: Option<i64>| match n {
            None => Some(Small::NONE),
            Some(n) => i32::try_from(n).ok().filter(|n| *n != Small::NONE),
        };
        let small = match small.map(narrow) {
            [
                Some(a),
                Some(Small::NONE),
                Some(c),
                Some(Small::NONE),
                Some(e),
                Some(f),
            ] => Small::Narrow([a, c, e, f]),
            _ => {
                let mut words = Vec::with_capacity(18);
                for n in small {
                    let bits = n.map_or(0, |n| n as u64);
                    words.extend([u32::from(n.is_some()), bits as u32, (bits >> 32) as u32]);
                }
                Small::Wide(self.list(&words))
            }
        };
        let texts: Vec<u32> = item
            .texts
            .iter()
            .flat_map(|(key, value)| [(WORD, key), (TEXT, value)])
            .map(|(role, text)| match role {
                WORD => word(self.string::<WORD>(text)),
                _ => word(self.string::<TEXT>(text)),
            })
            .collect();
        let texts = (!texts.is_empty()).then(|| self.list(&texts));
        let sockets = item.sockets.as_ref().map(|sockets| {
            let words: Vec<u32> = sockets.iter().map(|s| word(self.socket(s))).collect();
            self.list(&words)
        });
        let unread: Vec<u32> = item.unread.iter().map(|u| word(self.unread(u))).collect();
        let unread = (!unread.is_empty()).then(|| self.list(&unread));
        let at = run.len() as u32;
        for line in &item.lines {
            run.push(self.line(line).0);
        }
        for property in &item.properties {
            run.push(self.property(property).0);
        }
        for requirement in &item.requirements {
            run.push(self.property(requirement).0);
        }
        // a word by its place among the body's, a time in 32 bits; the
        // seven spilled where any is not
        let spelled: [Option<Str<WORD>>; 3] = [
            self.opt(container.as_deref()),
            self.opt(item.rarity.as_deref()),
            self.opt(item.frame.as_deref()),
        ];
        let placed = spelled.map(|word| {
            match words.iter().position(|w| *w == word) {
                Some(at) => u8::try_from(at).ok().filter(|at| *at != SPILLED_WORD),
                None if words.len() < usize::from(SPILLED_WORD) => {
                    words.push(word);
                    u8::try_from(words.len() - 1).ok()
                }
                None => None,
            }
            .unwrap_or(SPILLED_WORD)
        });
        let time = |t: i64| {
            u32::try_from(t)
                .ok()
                .filter(|t| *t != SPILLED)
                .unwrap_or(SPILLED)
        };
        let (first, last) = (time(*first_seen), time(*last_seen));
        let spilled =
            (placed.contains(&SPILLED_WORD) || first == SPILLED || last == SPILLED).then(|| {
                let [a, b, c] = spelled.map(word_of);
                let (f, l) = (*first_seen as u64, *last_seen as u64);
                self.list(&[
                    a,
                    b,
                    c,
                    f as u32,
                    (f >> 32) as u32,
                    l as u32,
                    (l >> 32) as u32,
                ])
            });
        let mut fixed = Fixed {
            id: packed,
            container: placed[0],
            first_seen: first,
            last_seen: last,
            name: self.opt(item.name.as_deref()),
            typeline: self.opt(item.typeline.as_deref()),
            base: self.opt(item.base.as_deref()),
            rarity: placed[1],
            frame: placed[2],
            item_level: self.opt(item.item_level.as_deref()),
            requires: self.opt(item.requires.as_deref()),
            monster_level: self.opt(item.monster_level.as_deref()),
            descr: self.opt(item.descr.as_deref()),
            icon: self.opt(item.icon.as_deref()),
            small,
            flags: self.strings::<WORD>(item.flags.iter().map(String::as_str)),
            texts,
            class: self.class(class),
            category: self.category(category),
            run: at,
            lines: item.lines.len() as u32,
            properties: item.properties.len() as u32,
            requirements: item.requirements.len() as u32,
        };
        let rare = Rare {
            socketed_in: self.opt(socketed_in.as_deref()),
            holder: None,
            note: self.opt(item.note.as_deref()),
            raw_note: self.opt(note.as_deref()),
            note_unread: *note_unread,
            ages,
            sockets,
            unread,
            spilled,
        };
        if rare != Rare::NONE {
            fixed.container |= HAS_RARE;
        }
        (fixed, rare)
    }

    /// The tables a corpus made by this holds: the segments carried and
    /// the new one, frozen, where it holds anything; and none where a
    /// table would hold more values than a number can name, which no
    /// load near this machine's memory reaches.
    pub(crate) fn tables(self) -> Option<Tables> {
        let Making {
            mut earlier,
            starts,
            new,
            whole,
            ..
        } = self;
        let counts = new.counts();
        let after = starts.after(counts);
        let most = u64::from(u32::MAX - 1);
        let fits = |n: u32, plus: u32| u64::from(n) + u64::from(plus) < most;
        let all_fit = (0..ROLES).all(|r| fits(starts.strings[r], counts.strings[r]))
            && fits(starts.lines, counts.lines)
            && fits(starts.properties, counts.properties)
            && fits(starts.lists, counts.lists)
            && fits(starts.sockets, counts.sockets)
            && fits(starts.classes, counts.classes)
            && fits(starts.categories, counts.categories)
            && fits(starts.unreads, counts.unreads)
            && new.strings.iter().all(|s| (s.total as u64) < most)
            && (new.lists.total as u64) < most;
        if !all_fit {
            return None;
        }
        if after != starts {
            earlier.push(Arc::new(new.freeze(starts)));
        }
        let mut tables = Tables {
            segments: earlier,
            whole,
        };
        // a whole load is the lineage's measure from here on
        if tables.whole == 0 {
            tables.whole = tables.bytes();
        }
        Some(tables)
    }
}

// ---- reading a body back ---------------------------------------------------------------------

/// The item at `row` of a body, as deriving gave it: the document a row
/// is printed from, made where it is asked for.
pub(crate) fn item(tables: &Tables, body: &Body, row: u32) -> Item {
    let (fixed, run) = (&body.fixed[row as usize], &*body.run);
    let rare = body.rare(row);
    let (first_seen, last_seen) = body.seen(tables, row);
    let text = |s: Option<Str<TEXT>>| tables.opt(s).map(str::to_string);
    let ages: [Option<String>; 3] = match rare.ages {
        None => [None, None, None],
        Some(list) => {
            let words = tables.list(list);
            std::array::from_fn(|at| text(number(words[at])))
        }
    };
    let [first_seen_age, last_seen_age, removed_at_age] = ages;
    let [ilvl, stack, reqlevel, unidentified_tier, x, y] = fixed.six(tables);
    let owned = |s: Option<&str>| s.map(str::to_string);
    let texts = tables
        .list_or_none(fixed.texts)
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[key, value]| {
            let key = number::<Str<WORD>>(*key).map_or("", |s| tables.str(s));
            let value = number::<Str<TEXT>>(*value).map_or("", |s| tables.str(s));
            (key.to_string(), value.to_string())
        })
        .collect();
    let lines = run[fixed.lines_at()]
        .iter()
        .map(|n| line(tables, LineN(*n)))
        .collect();
    let property = |n: &NonZeroU32| property(tables, PropN(*n));
    Item {
        facts: Facts {
            id: fixed.id.read(tables).to_string(),
            realm: tables.str(body.at.realm).to_string(),
            league: owned(tables.opt(body.league(row))),
            location_kind: tables.str(body.at.kind).to_string(),
            location_id: tables.str(body.at.id).to_string(),
            container: owned(tables.opt(body.container(tables, row))),
            socketed_in: owned(tables.opt(rare.socketed_in)),
            first_seen,
            first_seen_age,
            last_seen,
            last_seen_age,
            removed_at: body.removed_at(row),
            removed_at_age,
        },
        name: owned(tables.opt(fixed.name)),
        typeline: owned(tables.opt(fixed.typeline)),
        base: owned(tables.opt(fixed.base)),
        rarity: owned(tables.opt(body.rarity(tables, row))),
        frame: owned(tables.opt(body.frame(tables, row))),
        ilvl,
        item_level: owned(tables.opt(fixed.item_level)),
        stack,
        reqlevel,
        note: text(rare.note),
        descr: text(fixed.descr),
        texts,
        monster_level: owned(tables.opt(fixed.monster_level)),
        unidentified_tier,
        icon: text(fixed.icon),
        flags: tables
            .strs::<WORD>(fixed.flags)
            .map(str::to_string)
            .collect(),
        properties: run[fixed.properties_at()].iter().map(property).collect(),
        requirements: run[fixed.requirements_at()].iter().map(property).collect(),
        requires: owned(tables.opt(fixed.requires)),
        lines,
        sockets: rare.sockets.map(|list| {
            tables
                .list(list)
                .iter()
                .filter_map(|&w| number::<SocketN>(w))
                .map(|n| {
                    let rec = tables.socket(n);
                    Socket {
                        group: rec.group,
                        colour: owned(tables.opt(rec.colour)),
                        colour_unread: rec.colour_unread,
                        kind: owned(tables.opt(rec.kind)),
                    }
                })
                .collect()
        }),
        cell: match (x, y) {
            (Some(x), Some(y)) => Some(Cell { x, y }),
            _ => None,
        },
        unread: unread(tables, rare).cloned().collect(),
    }
}

/// An item's unread reasons, as its body holds them.
pub(crate) fn unread<'a>(
    tables: &'a Tables,
    rare: &Rare,
) -> impl Iterator<Item = &'a Unread> + Clone + 'a {
    tables
        .list_or_none(rare.unread)
        .iter()
        .filter_map(move |&w| number::<UnreadN>(w).map(|n| tables.unread(n)))
}

/// The line a number names, whole.
pub(crate) fn line(tables: &Tables, n: LineN) -> Line {
    let (seg, rec) = tables.line(n);
    Line {
        source: tables.str(rec.source).to_string(),
        flags: tables.strs::<WORD>(rec.flags).map(str::to_string).collect(),
        flags_unread: rec.flags_unread,
        flags_unknown: tables
            .strs::<WORD>(rec.flags_unknown)
            .map(str::to_string)
            .collect(),
        template: tables.str(rec.template).to_string(),
        numbers: seg.numbers(rec.numbers).to_vec(),
        text: tables.str(rec.text).to_string(),
        rows: seg
            .rows(rec.rows)
            .iter()
            .map(|row| Row {
                template: tables.str(row.template).to_string(),
                numbers: seg.numbers(row.numbers).to_vec(),
                first: row.first.map(|f| f as usize),
            })
            .collect(),
    }
}

/// The property a number names, whole.
pub(crate) fn property(tables: &Tables, n: PropN) -> Property {
    let (seg, rec) = tables.property(n);
    Property {
        array: tables.str(rec.array).to_string(),
        name: tables.str(rec.name).to_string(),
        values: tables
            .strs::<SHOWN>(rec.values)
            .map(str::to_string)
            .collect(),
        text: tables.str(rec.text).to_string(),
        pieces: seg
            .pieces(rec.pieces)
            .iter()
            .map(|piece| Piece {
                text: tables.str(piece.text).to_string(),
                value: piece.value.map(|v| v as usize),
            })
            .collect(),
        divided: rec.divided,
    }
}

impl LineN {
    /// The number a run's word holds.
    #[inline]
    pub(crate) fn from_run(word: NonZeroU32) -> LineN {
        LineN(word)
    }
}

impl PropN {
    /// The number a run's word holds.
    #[inline]
    pub(crate) fn from_run(word: NonZeroU32) -> PropN {
        PropN(word)
    }
}

/// A number a list's word holds.
pub(crate) fn listed<N: Number>(word: u32) -> Option<N> {
    number(word)
}

/// What a body holds of an item, as the kept file holds it: the item as
/// deriving gave it, with its class, category and raw note.
pub(crate) fn kept(tables: &Tables, body: &Body, row: u32) -> Kept {
    let (fixed, rare) = (&body.fixed[row as usize], body.rare(row));
    Kept {
        item: item(tables, body, row),
        class: tables.class(fixed.class).clone(),
        category: tables.category(fixed.category).clone(),
        note: tables.opt(rare.raw_note).map(str::to_string),
        note_unread: rare.note_unread,
    }
}

#[cfg(test)]
mod tests {
    use std::mem::size_of;

    use super::{Kept, Making, Placement, Starts, TEXT, Tables};
    use crate::category::Category;
    use crate::class::Classed;
    use crate::derive::{Facts, Part, Unread, derive};
    use crate::price::{Column, Joined, Priced, Sited};

    /// An item of every kind of value a segment holds: strings of each
    /// role, lines over rows, properties with pieces and values,
    /// requirements, sockets, flags, an unread reason, a class holding
    /// strings and one, and a category; its description `descr`.
    fn kept(id: &str, descr: &str) -> Kept {
        let facts = Facts {
            id: id.to_string(),
            realm: "pc".to_string(),
            league: Some("Standard".to_string()),
            location_kind: "stash".to_string(),
            location_id: "t".to_string(),
            container: Some("Stash1".to_string()),
            socketed_in: None,
            first_seen: 0,
            first_seen_age: None,
            last_seen: 0,
            last_seen_age: None,
            removed_at: None,
            removed_at_age: None,
        };
        let body = serde_json::json!({
            "name": "Grim Bane", "typeLine": "Rusted Sword", "baseType": "Rusted Sword",
            "rarity": "Rare", "frameType": 2, "ilvl": 70, "identified": true,
            "descrText": descr, "icon": "https://example/icon.png", "x": 0, "y": 0,
            "properties": [{ "name": "Physical Damage", "values": [["6-14", 1]],
                             "displayMode": 0 }],
            "requirements": [{ "name": "Level", "values": [["40", 0]], "displayMode": 0 }],
            "explicitMods": ["+12 to Strength", "Adds 3 to 7 Physical Damage\n10% increased Attack Speed"],
            "implicitMods": ["40% increased Global Accuracy Rating"],
            "sockets": [{ "group": 0, "attr": "S", "sColour": "R" },
                        { "group": 0, "attr": "D", "sColour": "G" }],
        });
        let mut item = derive(facts, &body.to_string());
        item.unread.push(Unread {
            part: Part::Field("x".to_string()),
            problem: "a test's".to_string(),
            line: None,
            name: Some("a name".to_string()),
            socket: None,
        });
        Kept {
            item,
            class: Classed::Among {
                candidates: vec!["One Hand Swords".to_string(), "Thrusting".to_string()],
                why: Unread {
                    part: Part::Field("baseType".to_string()),
                    problem: "several".to_string(),
                    line: None,
                    name: None,
                    socket: None,
                },
            },
            category: crate::category::Category::none(),
            note: Some("~price 1 chaos".to_string()),
            note_unread: false,
        }
    }

    /// What making a body of `items` over `tables` adds to them, each
    /// table counted, and the tables it leaves.
    fn added(tables: &Tables, items: &[Kept]) -> (Tables, Starts) {
        let mut making = Making::over(tables);
        assert!(making.body(items).is_some());
        let after = making.tables().expect("the tables number what they hold");
        let added = match after.segments.len() > tables.segments.len() {
            true => after
                .segments
                .last()
                .map(|seg| seg.counts())
                .unwrap_or_default(),
            false => Starts::default(),
        };
        (after, added)
    }

    /// Advancing after a tab changes adds to the tables only what is new,
    /// in every table: the same body made again over the tables that hold
    /// it adds nothing, and a body that differs in one item's description
    /// adds that text and the list of the item's texts that holds it. So a value carried in a segment is found by
    /// the index the way a new one is looked up, table by table.
    #[test]
    fn a_body_made_again_over_its_tables_adds_only_what_is_new() {
        let items = [kept("a", "one"), kept("b", "one")];
        let (tables, first) = added(&Tables::default(), &items);
        assert!(
            first.strings.iter().all(|n| *n > 0)
                && [
                    first.lines,
                    first.properties,
                    first.lists,
                    first.sockets,
                    first.classes,
                    first.categories,
                    first.unreads,
                ]
                .iter()
                .all(|n| *n > 0),
            "every table holds a value, so each is held to it: {first:?}"
        );
        let (tables, again) = added(&tables, &items);
        assert_eq!(again, Starts::default(), "the same body added values");
        let (_, changed) = added(&tables, &[kept("a", "one"), kept("b", "two")]);
        let mut one_text = Starts::default();
        one_text.strings[TEXT] = 1;
        one_text.lists = 1;
        assert_eq!(changed, one_text, "a body changed in one text");
    }

    /// What the fixed row holds narrowed reads back as it was given where
    /// it does not fit the narrow: a time past 32 bits, a body of more
    /// containers, rarities and frames than a byte places, a stack and a
    /// tier, and the fields few items have, on some items and not others
    /// (`roadmap/briefs/layout-4t.md`, decision 5).
    #[test]
    fn a_body_reads_back_what_its_fixed_row_does_not_hold_itself() {
        let items: Vec<Kept> = (0..300)
            .map(|n| {
                let mut kept = kept(&format!("i{n}"), "one");
                kept.item.facts.container = Some(format!("box {n}"));
                kept.item.facts.first_seen = if n % 2 == 0 { 7 } else { 1 << 40 };
                kept.item.facts.last_seen = if n % 3 == 0 { -1 } else { 9 };
                if n % 5 == 0 {
                    kept.item.stack = Some(n);
                    kept.item.unidentified_tier = Some(3);
                }
                if n % 7 != 0 {
                    kept.item.sockets = None;
                    kept.item.unread.clear();
                    kept.note = None;
                }
                kept
            })
            .collect();
        let mut making = Making::over(&Tables::default());
        let body = making.body(&items).expect("a body of items");
        let tables = making.tables().expect("the tables number what they hold");
        assert!(body.words.len() < 128 && body.rare.len() < items.len());
        for (row, given) in items.iter().enumerate() {
            assert_eq!(
                super::kept(&tables, &body, row as u32),
                *given,
                "item {row}"
            );
        }
        assert!(
            size_of::<super::Fixed>() <= 128,
            "{}",
            size_of::<super::Fixed>()
        );
    }

    /// The bytes a table and a placement say count what each value owns
    /// beside its own size, once a stored value (the corpus layout's
    /// decision 9): a class's candidates and reason, an unread reason's
    /// field, problem and name, a price's words, and the name an item
    /// socketed elsewhere takes.
    #[test]
    fn the_bytes_count_what_each_value_owns() {
        let (tables, _) = added(&Tables::default(), &[kept("a", "one")]);
        let seg = &tables.segments[0];
        assert_eq!((seg.classes.len(), seg.categories.len()), (1, 1));
        assert_eq!(seg.unreads.len(), 1, "{:?}", seg.unreads);
        let named = |name: &str| {
            seg.bytes()
                .into_iter()
                .find(|(n, _)| *n == name)
                .map(|(_, n)| n)
        };
        let string = size_of::<String>();
        let class = size_of::<Classed>()
            + 2 * string
            + "One Hand Swords".len()
            + "Thrusting".len()
            + "baseType".len()
            + "several".len();
        let unread = size_of::<Unread>() + "x".len() + "a test's".len() + "a name".len();
        assert_eq!(
            named("classes, categories and unread"),
            Some(class + size_of::<Category>() + unread)
        );

        let joined = || Joined {
            price: Priced::None {
                kind: "none".to_string(),
                why: "a note".to_string(),
            },
            public: None,
            site: Sited::Search,
        };
        let elsewhere: Box<[(u32, Option<String>)]> =
            Box::new([(0, Some("Holder".to_string())), (1, None)]);
        let placement = Placement::of(elsewhere, Column::of([joined(), joined()].into_iter()));
        let (_, rest) = placement.bytes();
        assert_eq!(
            rest,
            size_of::<Placement>()
                + size_of::<Joined>()
                + "none".len()
                + "a note".len()
                + 2 * size_of::<(u32, Option<String>)>()
                + "Holder".len()
        );
    }
}
