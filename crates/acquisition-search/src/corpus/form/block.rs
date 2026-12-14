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
//!   local number past its table, a word of no table, a tag or a yes or
//!   no outside its values, a list of another kind than its reader's or
//!   shorter than its kind's, a text that is not UTF-8, a row out of
//!   order, a row that spills a word or a time and carries none of it or
//!   carries some and spills none, bytes left over. What decodes is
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
use std::collections::HashMap;
use std::num::NonZeroU32;

use super::{
    At, Body, CategoryN, ClassN, Fixed, HAS_RARE, HEADER, Holder, ID, LineN, ListN, Making, Number,
    Packed, PropN, ROLES, Rare, SHOWN, SPILLED, SPILLED_WORD, Small, SocketRec, Str, TEMPLATE,
    TEXT, Values, WORD, hash_of, line_words, number, property_words, word, word_of,
};
use crate::category::Category;
use crate::class::Classed;
use crate::corpus::Fx;
use crate::derive::Unread;
use crate::kept::{Keep, Reader, Writer};

#[cfg(test)]
mod tests;

/// What a list's words name, written before them: a reader of a list
/// takes it only where its kind is the one it reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub(crate) enum ListKind {
    /// Strings of [`WORD`]: a body's or a line's flags.
    Words = 0,
    /// Strings of [`SHOWN`]: a property's values.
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
    /// The six small numbers of [`Small::Wide`]: eighteen words as they
    /// are.
    Wide = 7,
}

impl ListKind {
    const ALL: [ListKind; 8] = [
        ListKind::Words,
        ListKind::Shown,
        ListKind::Texts,
        ListKind::Ages,
        ListKind::Sockets,
        ListKind::Unreads,
        ListKind::Spilled,
        ListKind::Wide,
    ];

    fn of(byte: u8) -> Option<ListKind> {
        ListKind::ALL.get(usize::from(byte)).copied()
    }

    /// What the word at `at` of a list of this kind names.
    fn elem(self, at: usize) -> Elem {
        match self {
            ListKind::Words => Elem::Str(WORD),
            ListKind::Shown => Elem::Str(SHOWN),
            ListKind::Texts if at.is_multiple_of(2) => Elem::Str(WORD),
            ListKind::Texts | ListKind::Ages => Elem::Str(TEXT),
            ListKind::Sockets => Elem::Socket,
            ListKind::Unreads => Elem::Unread,
            ListKind::Spilled if at < 3 => Elem::Str(WORD),
            ListKind::Wide if at.is_multiple_of(3) => Elem::Bool,
            ListKind::Spilled | ListKind::Wide => Elem::Raw,
        }
    }

    /// How many words a list of this kind holds, where its reader reads
    /// a number of them: none where it reads as many as there are.
    fn len(self) -> Option<usize> {
        match self {
            ListKind::Ages => Some(3),
            ListKind::Spilled => Some(7),
            ListKind::Wide => Some(18),
            _ => None,
        }
    }
}

/// What one word of a list names, every one of them none where it is 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Elem {
    /// A string of the role.
    Str(usize),
    Socket,
    Unread,
    /// Yes or no: whether a number is.
    Bool,
    /// A word as it is.
    Raw,
}

/// What one word of a line's or a property's words names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Slot {
    /// A string of the role, which there must be.
    Str(usize),
    /// A list of the kind, or none.
    List(ListKind),
    /// Yes or no.
    Bool,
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

impl Texts {
    fn len(&self) -> usize {
        self.ends.len()
    }

    fn push(&mut self, hash: u64, text: &[u8]) {
        self.hashes.push(hash);
        self.text.extend_from_slice(text);
        self.ends.push(self.text.len() as u32);
    }

    fn clear(&mut self) {
        self.hashes.clear();
        self.ends.clear();
        self.text.clear();
    }
}

/// Runs of words, one after another, with where each ends: a block's
/// lists, lines or properties.
#[derive(Debug, Default)]
pub(crate) struct Runs {
    pub(crate) words: Vec<u32>,
    pub(crate) ends: Vec<u32>,
}

impl Runs {
    fn len(&self) -> usize {
        self.ends.len()
    }

    fn get(&self, at: usize) -> &[u32] {
        let start = at.checked_sub(1).map_or(0, |before| self.ends[before]) as usize;
        &self.words[start..self.ends[at] as usize]
    }

    fn push(&mut self, run: &[u32]) {
        self.words.extend_from_slice(run);
        self.ends.push(self.words.len() as u32);
    }

    fn clear(&mut self) {
        self.words.clear();
        self.ends.clear();
    }
}

/// A block as it decodes (the module doc): its tables and its body, every
/// number local, every one checked; and as it is written, gathered from
/// a body. Filled again by each block a worker decodes, so a load asks
/// the allocator for its buffers once.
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
    /// Each item's fixed row, its place in the run counted from the rows
    /// before it.
    pub(crate) fixed: Vec<Fixed>,
    pub(crate) run: Vec<u32>,
    pub(crate) removed: Vec<(u32, i64)>,
    pub(crate) leagues: Vec<(u32, Option<Str<WORD>>)>,
    pub(crate) rare: Vec<(u32, Rare)>,
    /// Words lent to a line's or a property's check.
    scratch: Vec<u32>,
}

impl Block {
    fn clear(&mut self) {
        self.strings.iter_mut().for_each(Texts::clear);
        self.unreads.clear();
        self.classes.clear();
        self.categories.clear();
        self.sockets.clear();
        self.lists.clear();
        self.kinds.clear();
        self.lines.clear();
        self.properties.clear();
        self.at = None;
        self.words.clear();
        self.fixed.clear();
        self.run.clear();
        self.removed.clear();
        self.leagues.clear();
        self.rare.clear();
    }
}

// ---- the words of a line and of a property ---------------------------------------------------

/// Words being walked: each handed to `each` with what it names, and the
/// word `each` gives put on `out`. A walk stops at the first word `each`
/// refuses, and at a word past the end.
struct Walk<'w, F> {
    words: &'w [u32],
    at: usize,
    out: &'w mut Vec<u32>,
    each: F,
}

impl<F: FnMut(Slot, u32) -> Option<u32>> Walk<'_, F> {
    fn take(&mut self, slot: Slot) -> Option<u32> {
        let word = *self.words.get(self.at)?;
        self.at += 1;
        self.out.push((self.each)(slot, word)?);
        Some(word)
    }

    /// A count of what follows, each of it `each` words at least, which
    /// the words left must hold.
    fn count(&mut self, each: usize) -> Option<u32> {
        let count = self.take(Slot::Raw)?;
        ((count as usize).checked_mul(each)? <= self.words.len() - self.at).then_some(count)
    }

    /// Numbers as [`number_words`](super::number_words) writes them,
    /// their count first.
    fn numbers(&mut self) -> Option<()> {
        for _ in 0..self.count(3)? {
            self.take(Slot::Bool)?;
            self.take(Slot::Raw)?;
            self.take(Slot::Raw)?;
        }
        Some(())
    }

    fn done(&self) -> Option<()> {
        (self.at == self.words.len()).then_some(())
    }
}

/// A line's words ([`line_words`]) walked: none where they are no line's.
fn line_slots(
    words: &[u32],
    out: &mut Vec<u32>,
    each: &mut dyn FnMut(Slot, u32) -> Option<u32>,
) -> Option<()> {
    let mut walk = Walk {
        words,
        at: 0,
        out,
        each,
    };
    walk.take(Slot::Str(WORD))?;
    walk.take(Slot::Str(TEMPLATE))?;
    walk.take(Slot::Str(SHOWN))?;
    walk.take(Slot::List(ListKind::Words))?;
    walk.take(Slot::List(ListKind::Words))?;
    walk.take(Slot::Bool)?;
    walk.numbers()?;
    for _ in 0..walk.count(3)? {
        walk.take(Slot::Str(TEMPLATE))?;
        walk.take(Slot::Raw)?;
        walk.numbers()?;
    }
    walk.done()
}

/// A property's words ([`property_words`]) walked: none where they are
/// no property's.
fn property_slots(
    words: &[u32],
    out: &mut Vec<u32>,
    each: &mut dyn FnMut(Slot, u32) -> Option<u32>,
) -> Option<()> {
    let mut walk = Walk {
        words,
        at: 0,
        out,
        each,
    };
    walk.take(Slot::Str(WORD))?;
    walk.take(Slot::Str(SHOWN))?;
    walk.take(Slot::List(ListKind::Shown))?;
    walk.take(Slot::Str(SHOWN))?;
    walk.take(Slot::Bool)?;
    for _ in 0..walk.count(2)? {
        walk.take(Slot::Str(SHOWN))?;
        walk.take(Slot::Raw)?;
    }
    walk.done()
}

// ---- writing --------------------------------------------------------------------------------

/// The block of `body`, its values read from `values`, the tables or the
/// making it was made over: a location of no items where there is none.
pub(crate) fn encode(values: &dyn Values, body: Option<&Body>) -> Vec<u8> {
    let mut block = Block::default();
    if let Some(body) = body {
        Gather {
            values,
            block: &mut block,
            seen: Seen::default(),
        }
        .body(body);
    }
    block.write()
}

/// The local number each value has been given, by its number among
/// `values`.
#[derive(Default)]
struct Seen {
    strings: [HashMap<u32, u32, Fx>; ROLES],
    unreads: HashMap<u32, u32, Fx>,
    classes: HashMap<u32, u32, Fx>,
    categories: HashMap<u32, u32, Fx>,
    sockets: HashMap<u32, u32, Fx>,
    lists: HashMap<(ListKind, u32), u32, Fx>,
    lines: HashMap<u32, u32, Fx>,
    properties: HashMap<u32, u32, Fx>,
}

/// A body's values gathered into a block: each given its local number
/// the first time the body names it, after what it names.
struct Gather<'v, 'b> {
    values: &'v dyn Values,
    block: &'b mut Block,
    seen: Seen,
}

impl Gather<'_, '_> {
    /// The local word of the string `n` (a word, none where 0) of `role`.
    fn string(&mut self, role: usize, n: u32) -> u32 {
        let Some(at) = n.checked_sub(1) else {
            return 0;
        };
        if let Some(&local) = self.seen.strings[role].get(&at) {
            return local;
        }
        let (local, place) = self.values.value(at, &|s| s.strings[role]);
        let text = local.string(role, place);
        let texts = &mut self.block.strings[role];
        texts.push(hash_of(text), text.as_bytes());
        let made = texts.len() as u32;
        self.seen.strings[role].insert(at, made);
        made
    }

    fn str<const R: usize>(&mut self, s: Str<R>) -> Str<R> {
        Str::of(self.string(R, word(s)) - 1)
    }

    fn opt<const R: usize>(&mut self, s: Option<Str<R>>) -> Option<Str<R>> {
        number(self.string(R, word_of(s)))
    }

    /// The local word of the list `n` (a word, none where 0) read as
    /// `kind`.
    fn list(&mut self, kind: ListKind, n: u32) -> u32 {
        let Some(at) = n.checked_sub(1) else {
            return 0;
        };
        if let Some(&local) = self.seen.lists.get(&(kind, at)) {
            return local;
        }
        let values = self.values;
        let (local, place) = values.value(at, &|s| s.lists);
        let held = local.list(place);
        let mut words = Vec::with_capacity(held.len());
        for (at, &w) in held.iter().enumerate() {
            words.push(match kind.elem(at) {
                Elem::Str(role) => self.string(role, w),
                Elem::Socket => self.socket(w),
                Elem::Unread => self.unread(w),
                Elem::Bool | Elem::Raw => w,
            });
        }
        self.block.lists.push(&words);
        self.block.kinds.push(kind);
        let made = self.block.lists.len() as u32;
        self.seen.lists.insert((kind, at), made);
        made
    }

    fn list_of(&mut self, kind: ListKind, n: Option<ListN>) -> Option<ListN> {
        number(self.list(kind, word_of(n)))
    }

    fn socket(&mut self, n: u32) -> u32 {
        let Some(at) = n.checked_sub(1) else {
            return 0;
        };
        if let Some(&local) = self.seen.sockets.get(&at) {
            return local;
        }
        let (local, place) = self.values.value(at, &|s| s.sockets);
        let rec = *local.socket(place);
        let rec = SocketRec {
            colour: self.opt(rec.colour),
            kind: self.opt(rec.kind),
            ..rec
        };
        self.block.sockets.push(rec);
        let made = self.block.sockets.len() as u32;
        self.seen.sockets.insert(at, made);
        made
    }

    fn unread(&mut self, n: u32) -> u32 {
        let Some(at) = n.checked_sub(1) else {
            return 0;
        };
        if let Some(&local) = self.seen.unreads.get(&at) {
            return local;
        }
        let (local, place) = self.values.value(at, &|s| s.unreads);
        let unread = local.unread(place);
        self.block.unreads.push((hash_of(unread), unread.clone()));
        let made = self.block.unreads.len() as u32;
        self.seen.unreads.insert(at, made);
        made
    }

    fn class(&mut self, n: ClassN) -> ClassN {
        let at = n.at();
        if let Some(&local) = self.seen.classes.get(&at) {
            return ClassN::of(local - 1);
        }
        let (local, place) = self.values.value(at, &|s| s.classes);
        let class = local.class(place);
        self.block.classes.push((hash_of(class), class.clone()));
        let made = self.block.classes.len() as u32;
        self.seen.classes.insert(at, made);
        ClassN::of(made - 1)
    }

    fn category(&mut self, n: CategoryN) -> CategoryN {
        let at = n.at();
        if let Some(&local) = self.seen.categories.get(&at) {
            return CategoryN::of(local - 1);
        }
        let (local, place) = self.values.value(at, &|s| s.categories);
        let category = local.category(place);
        self.block
            .categories
            .push((hash_of(category), category.clone()));
        let made = self.block.categories.len() as u32;
        self.seen.categories.insert(at, made);
        CategoryN::of(made - 1)
    }

    /// The local word of a line or a property, by `run`'s word.
    fn line(&mut self, n: NonZeroU32) -> u32 {
        let at = LineN::from_run(n).at();
        if let Some(&local) = self.seen.lines.get(&at) {
            return local;
        }
        let values = self.values;
        let (local, place) = values.value(at, &|s| s.lines);
        let mut held = Vec::new();
        line_words(local, local.line(place), &mut held);
        let mut words = Vec::with_capacity(held.len());
        let walked = line_slots(&held, &mut words, &mut |slot, w| {
            Some(match slot {
                Slot::Str(role) => self.string(role, w),
                Slot::List(kind) => self.list(kind, w),
                Slot::Bool | Slot::Raw => w,
            })
        });
        debug_assert!(walked.is_some(), "a line's own words walk whole");
        self.block.lines.push(&words);
        let made = self.block.lines.len() as u32;
        self.seen.lines.insert(at, made);
        made
    }

    fn property(&mut self, n: NonZeroU32) -> u32 {
        let at = PropN::from_run(n).at();
        if let Some(&local) = self.seen.properties.get(&at) {
            return local;
        }
        let values = self.values;
        let (local, place) = values.value(at, &|s| s.properties);
        let mut held = Vec::new();
        property_words(local, local.property(place), &mut held);
        let mut words = Vec::with_capacity(held.len());
        let walked = property_slots(&held, &mut words, &mut |slot, w| {
            Some(match slot {
                Slot::Str(role) => self.string(role, w),
                Slot::List(kind) => self.list(kind, w),
                Slot::Bool | Slot::Raw => w,
            })
        });
        debug_assert!(walked.is_some(), "a property's own words walk whole");
        self.block.properties.push(&words);
        let made = self.block.properties.len() as u32;
        self.seen.properties.insert(at, made);
        made
    }

    fn body(mut self, body: &Body) {
        let at = At {
            realm: self.str(body.at.realm),
            league: self.opt(body.at.league),
            kind: self.str(body.at.kind),
            id: self.str(body.at.id),
        };
        let mut words = Vec::with_capacity(body.words.len());
        for w in &body.words {
            words.push(self.opt(*w));
        }
        let mut fixed = Vec::with_capacity(body.fixed.len());
        let mut run = Vec::with_capacity(body.run.len());
        for f in &body.fixed {
            let id = if f.id.text {
                let [a, b, c, d, ..] = f.id.bytes;
                let held = Str::<ID>::of(u32::from_le_bytes([a, b, c, d]));
                let mut bytes = [0u8; 32];
                bytes[..4].copy_from_slice(&self.str(held).at().to_le_bytes());
                Packed { bytes, text: true }
            } else {
                f.id
            };
            let small = match f.small {
                Small::Narrow(narrow) => Small::Narrow(narrow),
                Small::Wide(list) => {
                    Small::Wide(ListN::of(self.list(ListKind::Wide, word(list)) - 1))
                }
            };
            fixed.push(Fixed {
                id,
                name: self.opt(f.name),
                typeline: self.opt(f.typeline),
                base: self.opt(f.base),
                item_level: self.opt(f.item_level),
                requires: self.opt(f.requires),
                monster_level: self.opt(f.monster_level),
                descr: self.opt(f.descr),
                icon: self.opt(f.icon),
                small,
                flags: self.list_of(ListKind::Words, f.flags),
                texts: self.list_of(ListKind::Texts, f.texts),
                class: self.class(f.class),
                category: self.category(f.category),
                run: run.len() as u32,
                ..*f
            });
            for n in &body.run[f.lines_at()] {
                run.push(self.line(*n));
            }
            for n in &body.run[f.properties_at().start..f.requirements_at().end] {
                run.push(self.property(*n));
            }
        }
        let mut leagues = Vec::with_capacity(body.leagues.len());
        for (row, league) in &body.leagues {
            leagues.push((*row, self.opt(*league)));
        }
        let mut rare = Vec::with_capacity(body.rare.len());
        for (row, r) in &body.rare {
            rare.push((
                *row,
                Rare {
                    socketed_in: self.opt(r.socketed_in),
                    note: self.opt(r.note),
                    raw_note: self.opt(r.raw_note),
                    ages: self.list_of(ListKind::Ages, r.ages),
                    sockets: self.list_of(ListKind::Sockets, r.sockets),
                    unread: self.list_of(ListKind::Unreads, r.unread),
                    spilled: self.list_of(ListKind::Spilled, r.spilled),
                    ..*r
                },
            ));
        }
        let block = self.block;
        block.at = Some(at);
        block.words = words;
        block.fixed = fixed;
        block.run = run;
        block.removed = body.removed.to_vec();
        block.leagues = leagues;
        block.rare = rare;
    }
}

/// A hash as its eight bytes.
fn hash(w: &mut Writer, hash: u64) {
    w.fixed(&hash.to_le_bytes());
}

impl Block {
    /// The block's bytes (the module doc).
    pub(crate) fn write(&self) -> Vec<u8> {
        let mut w = Writer::new();
        let Some(at) = self.at else {
            w.byte(0);
            return w.into_bytes();
        };
        w.byte(1);
        for texts in &self.strings {
            w.unsigned(texts.len() as u64);
            texts.hashes.iter().for_each(|h| hash(&mut w, *h));
            let mut start = 0;
            for &end in &texts.ends {
                w.unsigned(u64::from(end - start));
                start = end;
            }
            w.fixed(&texts.text);
        }
        fn values<T: Keep>(w: &mut Writer, values: &[(u64, T)]) {
            w.unsigned(values.len() as u64);
            for (h, value) in values {
                hash(w, *h);
                value.keep(w);
            }
        }
        values(&mut w, &self.unreads);
        values(&mut w, &self.classes);
        values(&mut w, &self.categories);
        w.unsigned(self.sockets.len() as u64);
        for socket in &self.sockets {
            socket.group.keep(&mut w);
            w.unsigned(u64::from(word_of(socket.colour)));
            socket.colour_unread.keep(&mut w);
            w.unsigned(u64::from(word_of(socket.kind)));
        }
        w.unsigned(self.lists.len() as u64);
        for (at, kind) in self.kinds.iter().enumerate() {
            w.byte(*kind as u8);
            runs(&mut w, self.lists.get(at));
        }
        for table in [&self.lines, &self.properties] {
            w.unsigned(table.len() as u64);
            for at in 0..table.len() {
                runs(&mut w, table.get(at));
            }
        }
        let words =
            |w: &mut Writer, words: &[u32]| words.iter().for_each(|n| w.unsigned(u64::from(*n)));
        words(
            &mut w,
            &[
                word(at.realm),
                word_of(at.league),
                word(at.kind),
                word(at.id),
            ],
        );
        w.unsigned(self.words.len() as u64);
        self.words
            .iter()
            .for_each(|n| w.unsigned(u64::from(word_of(*n))));
        w.unsigned(self.fixed.len() as u64);
        for f in &self.fixed {
            if f.id.text {
                w.byte(1);
                let [a, b, c, d, ..] = f.id.bytes;
                w.unsigned(u64::from(u32::from_le_bytes([a, b, c, d])) + 1);
            } else {
                w.byte(0);
                w.fixed(&f.id.bytes);
            }
            for byte in [f.container, f.rarity, f.frame] {
                w.byte(byte);
            }
            w.unsigned(u64::from(f.first_seen));
            w.unsigned(u64::from(f.last_seen));
            words(
                &mut w,
                &[
                    word_of(f.name),
                    word_of(f.typeline),
                    word_of(f.base),
                    word_of(f.item_level),
                    word_of(f.requires),
                    word_of(f.monster_level),
                    word_of(f.descr),
                    word_of(f.icon),
                ],
            );
            match f.small {
                Small::Narrow(narrow) => {
                    w.byte(0);
                    narrow.iter().for_each(|n| i64::from(*n).keep(&mut w));
                }
                Small::Wide(list) => {
                    w.byte(1);
                    w.unsigned(u64::from(word(list)));
                }
            }
            words(
                &mut w,
                &[
                    word_of(f.flags),
                    word_of(f.texts),
                    word(f.class),
                    word(f.category),
                    f.lines,
                    f.properties,
                    f.requirements,
                ],
            );
        }
        words(&mut w, &self.run);
        w.unsigned(self.removed.len() as u64);
        for (row, left) in &self.removed {
            w.unsigned(u64::from(*row));
            left.keep(&mut w);
        }
        w.unsigned(self.leagues.len() as u64);
        for (row, league) in &self.leagues {
            words(&mut w, &[*row, word_of(*league)]);
        }
        w.unsigned(self.rare.len() as u64);
        for (row, r) in &self.rare {
            words(
                &mut w,
                &[
                    *row,
                    word_of(r.socketed_in),
                    r.holder.map_or(0, |h| h.row() + 1),
                    word_of(r.note),
                    word_of(r.raw_note),
                    u32::from(r.note_unread),
                    word_of(r.ages),
                    word_of(r.sockets),
                    word_of(r.unread),
                    word_of(r.spilled),
                ],
            );
        }
        w.into_bytes()
    }
}

/// A run of words behind its count.
fn runs(w: &mut Writer, run: &[u32]) {
    w.unsigned(run.len() as u64);
    run.iter().for_each(|n| w.unsigned(u64::from(*n)));
}

// ---- reading --------------------------------------------------------------------------------

/// A string of the role `R` a block's `strings` hold by the word `w`, or
/// none where it is 0: none at all where it names no string they hold.
fn string_or_none<const R: usize>(strings: &[usize; ROLES], w: u32) -> Option<Option<Str<R>>> {
    (w as usize <= strings[R]).then(|| number(w))
}

/// A word: an unsigned integer that fits 32 bits.
fn read_word(r: &mut Reader<'_>) -> Option<u32> {
    u32::try_from(r.unsigned()?).ok()
}

fn read_hash(r: &mut Reader<'_>) -> Option<u64> {
    Some(u64::from_le_bytes(r.fixed(8)?.try_into().ok()?))
}

/// `block` filled from `bytes`, every number checked against the table
/// it names (the module doc): `None`, a miss, at the first fault, and
/// what was filled is then no block.
pub(crate) fn decode(bytes: &[u8], block: &mut Block) -> Option<()> {
    block.clear();
    let mut r = Reader::new(bytes);
    match r.byte()? {
        0 => return r.is_spent().then_some(()),
        1 => {}
        _ => return None,
    }
    for texts in &mut block.strings {
        let count = r.count()?;
        let hashes = r.fixed(count.checked_mul(8)?)?;
        texts.hashes.extend(
            hashes
                .as_chunks::<8>()
                .0
                .iter()
                .map(|h| u64::from_le_bytes(*h)),
        );
        let mut end = 0usize;
        for _ in 0..count {
            end = end.checked_add(r.count()?)?;
            texts.ends.push(u32::try_from(end).ok()?);
        }
        let text = std::str::from_utf8(r.fixed(end)?).ok()?;
        if !texts
            .ends
            .iter()
            .all(|end| text.is_char_boundary(*end as usize))
        {
            return None;
        }
        texts.text.extend_from_slice(text.as_bytes());
    }
    fn values<T: Keep>(r: &mut Reader<'_>, into: &mut Vec<(u64, T)>) -> Option<()> {
        for _ in 0..r.count()? {
            let h = read_hash(r)?;
            into.push((h, T::kept(r)?));
        }
        Some(())
    }
    values(&mut r, &mut block.unreads)?;
    values(&mut r, &mut block.classes)?;
    values(&mut r, &mut block.categories)?;
    let strings: [usize; ROLES] = std::array::from_fn(|role| block.strings[role].len());
    // a word of a table that may be none, and one that must be some
    let may = |len: usize, w: u32| (w as usize <= len).then_some(w);
    let must = |len: usize, w: u32| (w != 0 && w as usize <= len).then_some(w);
    for _ in 0..r.count()? {
        let group = Option::<i64>::kept(&mut r)?;
        let colour = may(strings[WORD], read_word(&mut r)?)?;
        let colour_unread = bool::kept(&mut r)?;
        let kind = may(strings[WORD], read_word(&mut r)?)?;
        block.sockets.push(SocketRec {
            group,
            colour: number(colour),
            colour_unread,
            kind: number(kind),
        });
    }
    let (sockets, unreads) = (block.sockets.len(), block.unreads.len());
    for _ in 0..r.count()? {
        let kind = ListKind::of(r.byte()?)?;
        let len = r.count()?;
        if kind.len().is_some_and(|wants| wants != len) {
            return None;
        }
        for at in 0..len {
            let w = read_word(&mut r)?;
            let len = match kind.elem(at) {
                Elem::Str(role) => strings[role],
                Elem::Socket => sockets,
                Elem::Unread => unreads,
                Elem::Bool => 1,
                Elem::Raw => usize::MAX,
            };
            block.lists.words.push(may(len, w)?);
        }
        block
            .lists
            .ends
            .push(u32::try_from(block.lists.words.len()).ok()?);
        block.kinds.push(kind);
    }
    let kinds = &block.kinds;
    let list =
        |kind: ListKind, w: u32| (w == 0 || kinds.get(w as usize - 1) == Some(&kind)).then_some(w);
    let mut check = |slot: Slot, w: u32| match slot {
        Slot::Str(role) => must(strings[role], w),
        Slot::List(kind) => list(kind, w),
        Slot::Bool => (w <= 1).then_some(w),
        Slot::Raw => Some(w),
    };
    type Slots = fn(&[u32], &mut Vec<u32>, &mut dyn FnMut(Slot, u32) -> Option<u32>) -> Option<()>;
    for (table, slots) in [
        (&mut block.lines, line_slots as Slots),
        (&mut block.properties, property_slots),
    ] {
        for _ in 0..r.count()? {
            let start = table.words.len();
            for _ in 0..r.count()? {
                table.words.push(read_word(&mut r)?);
            }
            block.scratch.clear();
            slots(&table.words[start..], &mut block.scratch, &mut check)?;
            table.ends.push(u32::try_from(table.words.len()).ok()?);
        }
    }
    let lines = block.lines.len();
    let properties = block.properties.len();
    let str_of = |role: usize, w: u32| must(strings[role], w).map(|w| w - 1);
    let at = At {
        realm: Str::of(str_of(WORD, read_word(&mut r)?)?),
        league: string_or_none::<WORD>(&strings, read_word(&mut r)?)?,
        kind: Str::of(str_of(WORD, read_word(&mut r)?)?),
        id: Str::of(str_of(ID, read_word(&mut r)?)?),
    };
    let placed = r.count()?;
    if placed > usize::from(SPILLED_WORD) {
        return None;
    }
    for _ in 0..placed {
        block
            .words
            .push(string_or_none::<WORD>(&strings, read_word(&mut r)?)?);
    }
    let items = r.count()?;
    if items == 0 {
        return None;
    }
    let place = |byte: u8| (byte == SPILLED_WORD || usize::from(byte) < placed).then_some(byte);
    let listed = |kind: ListKind, w: u32| list(kind, w).map(number::<ListN>);
    let mut run = 0u32;
    for _ in 0..items {
        let id = match r.byte()? {
            0 => Packed {
                bytes: r.fixed(32)?.try_into().ok()?,
                text: false,
            },
            1 => {
                let mut bytes = [0u8; 32];
                bytes[..4].copy_from_slice(&str_of(ID, read_word(&mut r)?)?.to_le_bytes());
                Packed { bytes, text: true }
            }
            _ => return None,
        };
        let container = r.byte()?;
        place(container & !HAS_RARE)?;
        let rarity = place(r.byte()?)?;
        let frame = place(r.byte()?)?;
        let first_seen = read_word(&mut r)?;
        let last_seen = read_word(&mut r)?;
        let name = string_or_none::<HEADER>(&strings, read_word(&mut r)?)?;
        let typeline = string_or_none::<HEADER>(&strings, read_word(&mut r)?)?;
        let base = string_or_none::<HEADER>(&strings, read_word(&mut r)?)?;
        let item_level = string_or_none::<SHOWN>(&strings, read_word(&mut r)?)?;
        let requires = string_or_none::<SHOWN>(&strings, read_word(&mut r)?)?;
        let monster_level = string_or_none::<SHOWN>(&strings, read_word(&mut r)?)?;
        let descr = string_or_none::<TEXT>(&strings, read_word(&mut r)?)?;
        let icon = string_or_none::<TEXT>(&strings, read_word(&mut r)?)?;
        let small = match r.byte()? {
            0 => {
                let mut narrow = [0i32; 4];
                for n in &mut narrow {
                    *n = i32::try_from(i64::kept(&mut r)?).ok()?;
                }
                Small::Narrow(narrow)
            }
            1 => Small::Wide(listed(ListKind::Wide, read_word(&mut r)?)??),
            _ => return None,
        };
        let flags = listed(ListKind::Words, read_word(&mut r)?)?;
        let texts = listed(ListKind::Texts, read_word(&mut r)?)?;
        let class = ClassN::of(must(block.classes.len(), read_word(&mut r)?)? - 1);
        let category = CategoryN::of(must(block.categories.len(), read_word(&mut r)?)? - 1);
        let [lines_of, properties_of, requirements] =
            [(); 3].map(|()| r.count().and_then(|n| u32::try_from(n).ok()));
        let (lines_of, properties_of, requirements) = (lines_of?, properties_of?, requirements?);
        block.fixed.push(Fixed {
            id,
            container,
            first_seen,
            last_seen,
            name,
            typeline,
            base,
            rarity,
            frame,
            item_level,
            requires,
            monster_level,
            descr,
            icon,
            small,
            flags,
            texts,
            class,
            category,
            run,
            lines: lines_of,
            properties: properties_of,
            requirements,
        });
        run = run
            .checked_add(lines_of)?
            .checked_add(properties_of)?
            .checked_add(requirements)?;
    }
    if run as usize > r.rest() {
        return None;
    }
    for f in &block.fixed {
        for _ in f.lines_at() {
            block.run.push(must(lines, read_word(&mut r)?)?);
        }
        for _ in f.properties_at().start..f.requirements_at().end {
            block.run.push(must(properties, read_word(&mut r)?)?);
        }
    }
    // rows in order, each of an item the block holds
    let rows = |r: &mut Reader<'_>, last: &mut Option<u32>| {
        let row = read_word(r)?;
        let after = last.is_none_or(|last| row > last);
        *last = Some(row);
        (after && (row as usize) < items).then_some(row)
    };
    let mut last = None;
    for _ in 0..r.count()? {
        let row = rows(&mut r, &mut last)?;
        block.removed.push((row, i64::kept(&mut r)?));
    }
    let mut last = None;
    for _ in 0..r.count()? {
        let row = rows(&mut r, &mut last)?;
        block
            .leagues
            .push((row, string_or_none::<WORD>(&strings, read_word(&mut r)?)?));
    }
    let mut last = None;
    for _ in 0..r.count()? {
        let row = rows(&mut r, &mut last)?;
        let socketed_in = string_or_none::<ID>(&strings, read_word(&mut r)?)?;
        let holder = match read_word(&mut r)? {
            0 => None,
            n => Some(Holder::of(may(items, n)? - 1)),
        };
        let note = string_or_none::<TEXT>(&strings, read_word(&mut r)?)?;
        let raw_note = string_or_none::<TEXT>(&strings, read_word(&mut r)?)?;
        let note_unread = match read_word(&mut r)? {
            0 => false,
            1 => true,
            _ => return None,
        };
        let ages = listed(ListKind::Ages, read_word(&mut r)?)?;
        let sockets = listed(ListKind::Sockets, read_word(&mut r)?)?;
        let unread = listed(ListKind::Unreads, read_word(&mut r)?)?;
        let spilled = listed(ListKind::Spilled, read_word(&mut r)?)?;
        block.rare.push((
            row,
            Rare {
                socketed_in,
                holder,
                note,
                raw_note,
                note_unread,
                ages,
                sockets,
                unread,
                spilled,
            },
        ));
    }
    // an item has what few items have where its row says it does, and
    // the words and times it spills where, and only where, its row spills
    // one
    let mut rare = block.rare.iter().peekable();
    for (row, f) in block.fixed.iter().enumerate() {
        let has = rare.next_if(|(at, _)| *at == row as u32).map(|(_, r)| r);
        if has.is_some() != (f.container & HAS_RARE != 0) {
            return None;
        }
        let spills = [f.container & !HAS_RARE, f.rarity, f.frame].contains(&SPILLED_WORD)
            || f.first_seen == SPILLED
            || f.last_seen == SPILLED;
        if spills != has.is_some_and(|r| r.spilled.is_some()) {
            return None;
        }
    }
    block.at = Some(at);
    r.is_spent().then_some(())
}

// ---- a block made a body --------------------------------------------------------------------

/// What each of a block's local numbers is among a making's tables, by
/// kind: each value's place there.
#[derive(Debug, Default)]
pub(crate) struct Maps {
    strings: [Vec<u32>; ROLES],
    unreads: Vec<u32>,
    classes: Vec<u32>,
    categories: Vec<u32>,
    sockets: Vec<u32>,
    lists: Vec<u32>,
    lines: Vec<u32>,
    properties: Vec<u32>,
    /// The words of the value being made.
    words: Vec<u32>,
}

impl Maps {
    fn clear(&mut self) {
        self.strings.iter_mut().for_each(Vec::clear);
        for map in [
            &mut self.unreads,
            &mut self.classes,
            &mut self.categories,
            &mut self.sockets,
            &mut self.lists,
            &mut self.lines,
            &mut self.properties,
            &mut self.words,
        ] {
            map.clear();
        }
    }
}

/// A local word made the making's: none stays none.
fn mapped(map: &[u32], w: u32) -> u32 {
    w.checked_sub(1).map_or(0, |at| map[at as usize] + 1)
}

/// A local number made the making's.
fn of<N: Number>(map: &[u32], n: N) -> N {
    N::of(map[n.at() as usize])
}

fn opt<N: Number>(map: &[u32], n: Option<N>) -> Option<N> {
    n.map(|n| of(map, n))
}

impl Making {
    /// The body a decoded block holds, made over this making's tables:
    /// each value it names found by its hash or its words, or entered,
    /// and its rows copied with their numbers made this making's. None
    /// where the location holds no items.
    pub(crate) fn body_of(&mut self, block: &Block) -> Option<Body> {
        let at = block.at?;
        self.index();
        let mut maps = std::mem::take(&mut self.maps);
        maps.clear();
        for (role, texts) in block.strings.iter().enumerate() {
            let mut start = 0;
            for (&end, &hash) in texts.ends.iter().zip(&texts.hashes) {
                let text = &texts.text[start..end as usize];
                maps.strings[role].push(self.string_hashed(role, text, hash));
                start = end as usize;
            }
        }
        for (hash, unread) in &block.unreads {
            maps.unreads.push(self.unread_hashed(unread, *hash).at());
        }
        for (hash, class) in &block.classes {
            maps.classes.push(self.class_hashed(class, *hash).at());
        }
        for (hash, category) in &block.categories {
            maps.categories
                .push(self.category_hashed(category, *hash).at());
        }
        for rec in &block.sockets {
            let rec = SocketRec {
                colour: opt(&maps.strings[WORD], rec.colour),
                kind: opt(&maps.strings[WORD], rec.kind),
                ..*rec
            };
            maps.sockets.push(self.socket_rec(rec).at());
        }
        for (at, kind) in block.kinds.iter().enumerate() {
            maps.words.clear();
            for (place, &w) in block.lists.get(at).iter().enumerate() {
                maps.words.push(match kind.elem(place) {
                    Elem::Str(role) => mapped(&maps.strings[role], w),
                    Elem::Socket => mapped(&maps.sockets, w),
                    Elem::Unread => mapped(&maps.unreads, w),
                    Elem::Bool | Elem::Raw => w,
                });
            }
            maps.lists.push(self.list(&maps.words).at());
        }
        for at in 0..block.lines.len() {
            maps.words.clear();
            line_slots(block.lines.get(at), &mut maps.words, &mut |slot, w| {
                Some(match slot {
                    Slot::Str(role) => mapped(&maps.strings[role], w),
                    Slot::List(_) => mapped(&maps.lists, w),
                    Slot::Bool | Slot::Raw => w,
                })
            });
            maps.lines.push(self.line_of_words(&maps.words).at());
        }
        for at in 0..block.properties.len() {
            maps.words.clear();
            property_slots(block.properties.get(at), &mut maps.words, &mut |slot, w| {
                Some(match slot {
                    Slot::Str(role) => mapped(&maps.strings[role], w),
                    Slot::List(_) => mapped(&maps.lists, w),
                    Slot::Bool | Slot::Raw => w,
                })
            });
            maps.properties
                .push(self.property_of_words(&maps.words).at());
        }
        let m = &maps;
        let words = |role: usize| &m.strings[role];
        let at = At {
            realm: of(words(WORD), at.realm),
            league: opt(words(WORD), at.league),
            kind: of(words(WORD), at.kind),
            id: of(words(ID), at.id),
        };
        let mut fixed = Vec::with_capacity(block.fixed.len());
        let mut run = Vec::with_capacity(block.run.len());
        for f in &block.fixed {
            let id = if f.id.text {
                let [a, b, c, d, ..] = f.id.bytes;
                let mut bytes = [0u8; 32];
                bytes[..4].copy_from_slice(
                    &words(ID)[u32::from_le_bytes([a, b, c, d]) as usize].to_le_bytes(),
                );
                Packed { bytes, text: true }
            } else {
                f.id
            };
            fixed.push(Fixed {
                id,
                name: opt(words(HEADER), f.name),
                typeline: opt(words(HEADER), f.typeline),
                base: opt(words(HEADER), f.base),
                item_level: opt(words(SHOWN), f.item_level),
                requires: opt(words(SHOWN), f.requires),
                monster_level: opt(words(SHOWN), f.monster_level),
                descr: opt(words(TEXT), f.descr),
                icon: opt(words(TEXT), f.icon),
                small: match f.small {
                    Small::Narrow(narrow) => Small::Narrow(narrow),
                    Small::Wide(list) => Small::Wide(of(&m.lists, list)),
                },
                flags: opt(&m.lists, f.flags),
                texts: opt(&m.lists, f.texts),
                class: of(&m.classes, f.class),
                category: of(&m.categories, f.category),
                ..*f
            });
            let (lines, rest) = (
                f.lines_at(),
                f.properties_at().start..f.requirements_at().end,
            );
            for &w in &block.run[lines] {
                run.push(LineN::of(m.lines[w as usize - 1]).0);
            }
            for &w in &block.run[rest] {
                run.push(PropN::of(m.properties[w as usize - 1]).0);
            }
        }
        let mut placed = Vec::with_capacity(block.words.len());
        placed.extend(block.words.iter().map(|w| opt(words(WORD), *w)));
        let mut leagues = Vec::with_capacity(block.leagues.len());
        leagues.extend(
            block
                .leagues
                .iter()
                .map(|(row, league)| (*row, opt(words(WORD), *league))),
        );
        let mut rare = Vec::with_capacity(block.rare.len());
        rare.extend(block.rare.iter().map(|(row, r)| {
            (
                *row,
                Rare {
                    socketed_in: opt(words(ID), r.socketed_in),
                    note: opt(words(TEXT), r.note),
                    raw_note: opt(words(TEXT), r.raw_note),
                    ages: opt(&m.lists, r.ages),
                    sockets: opt(&m.lists, r.sockets),
                    unread: opt(&m.lists, r.unread),
                    spilled: opt(&m.lists, r.spilled),
                    ..*r
                },
            )
        }));
        let body = Body {
            at,
            fixed: fixed.into_boxed_slice(),
            run: run.into_boxed_slice(),
            removed: block.removed.clone().into_boxed_slice(),
            leagues: leagues.into_boxed_slice(),
            words: placed.into_boxed_slice(),
            rare: rare.into_boxed_slice(),
        };
        self.maps = maps;
        Some(body)
    }
}
