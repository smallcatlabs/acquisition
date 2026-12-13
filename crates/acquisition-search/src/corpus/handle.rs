//! The handles an item is read through (the corpus layout's decision 6,
//! `roadmap/briefs/corpus-layout-design.md`): nothing that matches,
//! totals, counts or orders names how the corpus holds an item, so what
//! it holds may change and no term, total, count or order with it.
//!
//! - A [`BodyRef`] is an item as its body says it: what a load derives,
//!   classes and keeps, and all a load has. [`BodyRef::of`] is the
//!   crate's own.
//! - An [`ItemRef`] is an item in a corpus, made by the corpus alone
//!   ([`Corpus::held`](super::Corpus::held), and by position): its body,
//!   and what the corpus adds of it at each load, its place, class,
//!   category, price and what the site shows.
//! - A [`LineRef`] is one displayed occurrence of a line, and a
//!   [`PropRef`] one element of a property-shaped array.
//!
//! Each is `Copy`, its fields this module's, and gives text as `&str`,
//! numbers, flags, ids, and handles or iterators of them: never a
//! reference to an item, a line, a property, a row, a socket or a list of
//! them, which the next layout holds as numbers and has none of to lend.
//! What the corpus adds that it keeps whole (a class, a category, a
//! price, what the site shows, an unread reason, a place) is lent as it
//! is held. Over today's layout a handle is a reference, and an accessor
//! a field read the compiler inlines: none allocates, and none is called
//! through a `dyn`.
//!
//! One door gives a whole document, the printing's: [`BodyRef::document`]
//! (and [`ItemRef::document`]), the item as `show`, a row, the panel and
//! the window print it. Over today's layout it lends the item held, and
//! its type says it may be made. Nothing that matches, totals, counts or
//! orders calls it.

use std::borrow::Cow;

use super::{Held, Place};
use crate::category::Category;
use crate::class::Classed;
use crate::derive::{Item, Line, Numbers, Property, Shown, Slot, Socket, Unread};
use crate::price::{Priced, Sited};

/// An item as its body says it (the module doc).
#[derive(Debug, Clone, Copy)]
pub struct BodyRef<'a> {
    item: &'a Item,
}

/// An item in a corpus (the module doc). Two are equal where the items
/// they stand for are, whatever corpus holds each: what a reference
/// corpus is compared by.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemRef<'a> {
    held: &'a Held,
}

/// One displayed occurrence of a line (the module doc).
#[derive(Debug, Clone, Copy)]
pub struct LineRef<'a> {
    line: &'a Line,
}

/// One element of a property-shaped array, as displayed (the module doc).
#[derive(Debug, Clone, Copy)]
pub struct PropRef<'a> {
    property: &'a Property,
}

/// One socket of an item, as read: GGG's group, its colour, whether the
/// colour is unread, and a poe2 socket's type (`derive::Socket`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SocketRead<'a> {
    pub group: Option<i64>,
    pub colour: Option<&'a str>,
    pub colour_unread: bool,
    pub kind: Option<&'a str>,
}

/// An item's socket collection, in the body's order
/// ([`BodyRef::sockets`]).
#[derive(Debug, Clone, Copy)]
pub struct Sockets<'a> {
    sockets: &'a [Socket],
}

/// Where a displayed string sits on its item ([`BodyRef::displayed`]):
/// [`Shown`] over the handles.
#[derive(Debug, Clone, Copy)]
pub enum Where<'a> {
    Name,
    Typeline,
    Base,
    Property(PropRef<'a>),
    ItemLevel,
    Requires,
    Line(LineRef<'a>),
}

impl<'a> BodyRef<'a> {
    /// The body of `item`: what a load reads, and the printing's door
    /// back to a whole document.
    #[inline]
    pub(crate) fn of(item: &'a Item) -> BodyRef<'a> {
        BodyRef { item }
    }

    /// The item as a document, as `show`, a row, the panel and the window
    /// print it: the printing's door, and no other reader's.
    #[inline]
    pub fn document(self) -> Cow<'a, Item> {
        Cow::Borrowed(self.item)
    }

    #[inline]
    pub fn id(self) -> &'a str {
        &self.item.facts.id
    }

    #[inline]
    pub fn realm(self) -> &'a str {
        &self.item.facts.realm
    }

    #[inline]
    pub fn removed_at(self) -> Option<i64> {
        self.item.facts.removed_at
    }

    #[inline]
    pub fn name(self) -> Option<&'a str> {
        self.item.name.as_deref()
    }

    #[inline]
    pub fn typeline(self) -> Option<&'a str> {
        self.item.typeline.as_deref()
    }

    #[inline]
    pub fn base(self) -> Option<&'a str> {
        self.item.base.as_deref()
    }

    #[inline]
    pub fn rarity(self) -> Option<&'a str> {
        self.item.rarity.as_deref()
    }

    #[inline]
    pub fn frame(self) -> Option<&'a str> {
        self.item.frame.as_deref()
    }

    #[inline]
    pub fn note(self) -> Option<&'a str> {
        self.item.note.as_deref()
    }

    #[inline]
    pub fn descr(self) -> Option<&'a str> {
        self.item.descr.as_deref()
    }

    #[inline]
    pub fn icon(self) -> Option<&'a str> {
        self.item.icon.as_deref()
    }

    #[inline]
    pub fn ilvl(self) -> Option<i64> {
        self.item.ilvl
    }

    #[inline]
    pub fn stack(self) -> Option<i64> {
        self.item.stack
    }

    #[inline]
    pub fn reqlevel(self) -> Option<i64> {
        self.item.reqlevel
    }

    /// Every yes the body says, as GGG spells them, sorted.
    #[inline]
    pub fn flags(
        self,
    ) -> impl ExactSizeIterator<Item = &'a str> + DoubleEndedIterator + Clone + 'a {
        self.item.flags.iter().map(String::as_str)
    }

    /// The displayed properties, in order.
    #[inline]
    pub fn properties(
        self,
    ) -> impl ExactSizeIterator<Item = PropRef<'a>> + DoubleEndedIterator + Clone + 'a {
        self.item.properties.iter().map(PropRef::of)
    }

    /// Each requirement on its own, in order.
    #[inline]
    pub fn requirements(
        self,
    ) -> impl ExactSizeIterator<Item = PropRef<'a>> + DoubleEndedIterator + Clone + 'a {
        self.item.requirements.iter().map(PropRef::of)
    }

    /// The properties the deriver keeps for `array`: the requirements, or
    /// the displayed properties, of every other array among them.
    #[inline]
    pub fn properties_in(
        self,
        array: &str,
    ) -> impl ExactSizeIterator<Item = PropRef<'a>> + DoubleEndedIterator + Clone + 'a {
        let held = if array == "requirements" {
            &self.item.requirements
        } else {
            &self.item.properties
        };
        held.iter().map(PropRef::of)
    }

    /// The displayed occurrences of lines, in order.
    #[inline]
    pub fn lines(
        self,
    ) -> impl ExactSizeIterator<Item = LineRef<'a>> + DoubleEndedIterator + Clone + 'a {
        self.item.lines.iter().map(LineRef::of)
    }

    /// The occurrence at `at` in [`BodyRef::lines`].
    #[inline]
    pub fn line(self, at: usize) -> Option<LineRef<'a>> {
        self.item.lines.get(at).map(LineRef::of)
    }

    /// Whether the body carries a socket collection (`[]` among them).
    #[inline]
    pub fn has_sockets(self) -> bool {
        self.item.sockets.is_some()
    }

    /// The socket collection, in the body's order; none where the body
    /// carries no `sockets`.
    #[inline]
    pub fn sockets(self) -> Option<Sockets<'a>> {
        self.item
            .sockets
            .as_deref()
            .map(|sockets| Sockets { sockets })
    }

    /// What the deriver met and could not read of the body.
    #[inline]
    pub fn unread(self) -> impl Iterator<Item = &'a Unread> + Clone + 'a {
        self.item.unread.iter()
    }

    /// Every displayed string a phrase is tested against, row by row
    /// ([`Item::displayed`], which is this over the document).
    pub fn displayed(self) -> impl Iterator<Item = (Where<'a>, &'a str)> + 'a {
        let item = self.item;
        let header = [
            (Where::Name, item.name.as_deref()),
            (Where::Typeline, item.typeline.as_deref()),
            (Where::Base, item.base.as_deref()),
        ]
        .into_iter()
        .filter_map(|(shown, text)| text.map(|text| (shown, text)));
        let properties = self.properties().flat_map(|p| {
            p.text()
                .split('\n')
                .map(move |row| (Where::Property(p), row))
        });
        let item_level = item
            .item_level
            .as_deref()
            .map(|row| (Where::ItemLevel, row));
        let requires = item.requires.as_deref().map(|row| (Where::Requires, row));
        let lines = self
            .lines()
            .flat_map(|l| l.shown_rows().map(move |row| (Where::Line(l), row)));
        header
            .chain(properties)
            .chain(item_level)
            .chain(requires)
            .chain(lines)
    }
}

impl<'a> Sockets<'a> {
    #[inline]
    pub fn len(self) -> usize {
        self.sockets.len()
    }

    #[inline]
    pub fn is_empty(self) -> bool {
        self.sockets.is_empty()
    }

    /// The socket at `at`.
    #[inline]
    pub fn get(self, at: usize) -> Option<SocketRead<'a>> {
        self.sockets.get(at).map(SocketRead::of)
    }

    /// Each socket, in order.
    #[inline]
    pub fn iter(self) -> impl ExactSizeIterator<Item = SocketRead<'a>> + Clone + 'a {
        self.sockets.iter().map(SocketRead::of)
    }
}

impl<'a> SocketRead<'a> {
    #[inline]
    fn of(socket: &'a Socket) -> SocketRead<'a> {
        SocketRead {
            group: socket.group,
            colour: socket.colour.as_deref(),
            colour_unread: socket.colour_unread,
            kind: socket.kind.as_deref(),
        }
    }
}

impl<'a> Where<'a> {
    /// The place as the document's [`Shown`] names it: what
    /// [`Item::displayed`] gives over the document.
    pub(crate) fn shown(self) -> Shown<'a> {
        match self {
            Where::Name => Shown::Name,
            Where::Typeline => Shown::Typeline,
            Where::Base => Shown::Base,
            Where::Property(p) => Shown::Property(p.property),
            Where::ItemLevel => Shown::ItemLevel,
            Where::Requires => Shown::Requires,
            Where::Line(l) => Shown::Line(l.line),
        }
    }
}

impl<'a> ItemRef<'a> {
    /// The handle of a held item: the corpus's alone.
    #[inline]
    pub(crate) fn of(held: &'a Held) -> ItemRef<'a> {
        ItemRef { held }
    }

    /// What the body says.
    #[inline]
    pub fn body(self) -> BodyRef<'a> {
        BodyRef::of(&self.held.item)
    }

    /// The item as a document ([`BodyRef::document`]): with what its place
    /// adds to its unread, as the corpus holds it.
    #[inline]
    pub fn document(self) -> Cow<'a, Item> {
        self.body().document()
    }

    #[inline]
    pub fn id(self) -> &'a str {
        self.body().id()
    }

    /// What is unread of the item: its body's, and the reason its place
    /// adds (`corpus::tab_type_unread`).
    #[inline]
    pub fn unread(self) -> impl Iterator<Item = &'a Unread> + Clone + 'a {
        self.held.item.unread.iter()
    }

    #[inline]
    pub fn place(self) -> &'a Place {
        &self.held.place
    }

    #[inline]
    pub fn class(self) -> &'a Classed {
        &self.held.class
    }

    #[inline]
    pub fn category(self) -> &'a Category {
        &self.held.category
    }

    #[inline]
    pub fn price(self) -> &'a Priced {
        &self.held.price
    }

    #[inline]
    pub fn site(self) -> &'a Sited {
        &self.held.site
    }

    /// What is kept of the item (`kept.rs`).
    #[inline]
    pub(crate) fn kept(self) -> crate::kept::Kept {
        self.held.kept()
    }

    /// Whether this is the very item `other` is, of one corpus.
    #[inline]
    pub fn is(self, other: ItemRef<'_>) -> bool {
        std::ptr::eq(self.held, other.held)
    }
}

impl<'a> LineRef<'a> {
    #[inline]
    pub(crate) fn of(line: &'a Line) -> LineRef<'a> {
        LineRef { line }
    }

    /// The source array, without its `Mods`.
    #[inline]
    pub fn source(self) -> &'a str {
        &self.line.source
    }

    /// The flags the body sets on the line.
    #[inline]
    pub fn flags(self) -> impl ExactSizeIterator<Item = &'a str> + Clone + 'a {
        self.line.flags.iter().map(String::as_str)
    }

    /// The line's `flags` is no object.
    #[inline]
    pub fn flags_unread(self) -> bool {
        self.line.flags_unread
    }

    /// The flags whose value was no boolean.
    #[inline]
    pub fn flags_unknown(self) -> impl ExactSizeIterator<Item = &'a str> + Clone + 'a {
        self.line.flags_unknown.iter().map(String::as_str)
    }

    #[inline]
    pub fn template(self) -> &'a str {
        &self.line.template
    }

    /// As shown, with its numbers; a mod over several rows holds `\n`.
    #[inline]
    pub fn text(self) -> &'a str {
        &self.line.text
    }

    /// The displayed rows ([`Line::shown_rows`]).
    #[inline]
    pub fn shown_rows(self) -> impl Iterator<Item = &'a str> + 'a {
        self.line.shown_rows()
    }

    /// Every template that names this occurrence exactly ([`Line::names`]).
    #[inline]
    pub fn names(self) -> impl Iterator<Item = &'a str> + 'a {
        self.line.names()
    }

    /// The mod's numbers whole ([`Line::whole`]).
    #[inline]
    pub fn whole(self) -> Numbers<'a> {
        self.line.whole()
    }

    /// The number a slot word names of the mod whole ([`Line::slot`]).
    #[inline]
    pub fn slot(self, word: &str) -> Slot {
        self.line.slot(word)
    }

    /// Whether the mod is displayed over several rows.
    #[inline]
    pub fn has_rows(self) -> bool {
        !self.line.rows.is_empty()
    }

    /// The numbers of each row of a mod displayed over several, in order.
    #[inline]
    pub fn rows(self) -> impl ExactSizeIterator<Item = Numbers<'a>> + Clone + 'a {
        self.line.rows.iter().map(|row| row.read())
    }

    /// The row at `at` of [`LineRef::rows`].
    #[inline]
    pub fn row(self, at: usize) -> Option<Numbers<'a>> {
        self.line.rows.get(at).map(|row| row.read())
    }

    /// Whether this is the very occurrence `other` is.
    #[inline]
    pub fn is(self, other: LineRef<'_>) -> bool {
        std::ptr::eq(self.line, other.line)
    }

    /// The occurrence as a document: the printing's door.
    #[inline]
    pub fn document(self) -> Cow<'a, Line> {
        Cow::Borrowed(self.line)
    }
}

impl<'a> PropRef<'a> {
    #[inline]
    pub(crate) fn of(property: &'a Property) -> PropRef<'a> {
        PropRef { property }
    }

    /// The body's key: `properties`, `additionalProperties`, …
    #[inline]
    pub fn array(self) -> &'a str {
        &self.property.array
    }

    #[inline]
    pub fn name(self) -> &'a str {
        &self.property.name
    }

    /// The values, in order.
    #[inline]
    pub fn values(self) -> impl ExactSizeIterator<Item = &'a str> + Clone + 'a {
        self.property.values.iter().map(String::as_str)
    }

    /// The value at `at`.
    #[inline]
    pub fn value(self, at: usize) -> Option<&'a str> {
        self.property.values.get(at).map(String::as_str)
    }

    /// The string the player sees.
    #[inline]
    pub fn text(self) -> &'a str {
        &self.property.text
    }

    /// Whether this is the very element `other` is.
    #[inline]
    pub fn is(self, other: PropRef<'_>) -> bool {
        std::ptr::eq(self.property, other.property)
    }

    /// The element as a document: the printing's door.
    #[inline]
    pub fn document(self) -> Cow<'a, Property> {
        Cow::Borrowed(self.property)
    }
}
