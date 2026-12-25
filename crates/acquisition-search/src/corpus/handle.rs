//! The handles an item is read through (the corpus layout's
//! decision 6): nothing that matches, totals, counts or orders names how the
//! corpus holds an item, so what it holds may change and no term,
//! total, count or order with it.
//!
//! - A [`BodyRef`] is an item as its body says it: what a load derives,
//!   classes and keeps, and all a load has.
//! - An [`ItemRef`] is an item in a corpus, made by the corpus alone
//!   ([`Corpus::held`](super::Corpus::held) and
//!   [`Corpus::items`](super::Corpus::items)), or by a [`Lone`] item: its
//!   body, and what the corpus adds of it at each load, its place, class,
//!   category, price and what the site shows.
//! - A [`PlaceRef`] is where an item sits, read from its body and its
//!   placement; [`PlaceRef::made`] makes the [`Place`] a row prints.
//! - A [`LineRef`] is one displayed occurrence of a line, and a
//!   [`PropRef`] one element of a property-shaped array.
//!
//! Each is `Copy`, its fields this module's, and gives text as `&str`,
//! numbers, flags, ids ([`Id`]), and handles or iterators of them: never
//! a reference to an item, a line, a property, a row, a socket or a list
//! of them, which the normal form (`form.rs`) holds as numbers and has
//! none of to lend. What the corpus adds that it keeps whole (a class, a
//! category, a price, what the site shows, an unread reason) is lent from
//! the table that holds it. None allocates, and none is called through a
//! `dyn`.
//!
//! One door gives a whole document, the printing's: [`BodyRef::document`]
//! (and [`ItemRef::document`]), the item as `show`, a row, the panel and
//! the window print it, made from the normal form where it is asked for.
//! Nothing that matches, totals, counts or orders calls it.

use std::borrow::Cow;
use std::num::NonZeroU32;
use std::sync::Arc;

use super::form::{self, Fixed, Form, Holding, LineN, LineRec, PropN, PropRec, Segment, Tables};
use super::{Held, Named, Place, TabRef, Table};
use crate::category::Category;
use crate::class::Classed;
use crate::derive::{Cell, Item, Numbers, Socket, Unread};
use crate::kept::Kept;
use crate::price::{Asked, Column, Joined, Priced, Sited, TabPublic};

pub use super::form::{Id, IdText};

/// An item as its body says it (the module doc).
#[derive(Debug, Clone, Copy)]
pub struct BodyRef<'a> {
    tables: &'a Tables,
    body: &'a form::Body,
    fixed: &'a Fixed,
    row: u32,
    /// The reason its place adds to its unread.
    tab: Option<&'a Unread>,
}

/// An item in a corpus (the module doc). Two are equal where the items
/// they stand for are, whatever corpus holds each.
#[derive(Debug, Clone, Copy)]
pub struct ItemRef<'a> {
    tables: &'a Tables,
    /// The location table, which says its place.
    table: &'a Table,
    holding: &'a Holding,
    row: u32,
}

/// Where an item sits (the module doc).
#[derive(Debug, Clone, Copy)]
pub struct PlaceRef<'a> {
    item: ItemRef<'a>,
}

/// One displayed occurrence of a line (the module doc).
#[derive(Debug, Clone, Copy)]
pub struct LineRef<'a> {
    tables: &'a Tables,
    seg: &'a Segment,
    rec: &'a LineRec,
    /// Where the body holds it: the occurrence.
    slot: &'a NonZeroU32,
}

/// One element of a property-shaped array, as displayed (the module doc).
#[derive(Debug, Clone, Copy)]
pub struct PropRef<'a> {
    tables: &'a Tables,
    rec: &'a PropRec,
    /// Where the body holds it: the element.
    slot: &'a NonZeroU32,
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
    of: SocketsOf<'a>,
}

/// Where a socket collection is read from: a body's list of socket
/// numbers, or a document's sockets, which a printing reads.
#[derive(Debug, Clone, Copy)]
enum SocketsOf<'a> {
    Form { tables: &'a Tables, list: &'a [u32] },
    Plain(&'a [Socket]),
}

/// Where a displayed string sits on its item ([`BodyRef::displayed`]).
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

/// A displayed string whole, where it sits, and what names it among the
/// corpus's strings ([`BodyRef::shown`]).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Shown<'a> {
    pub(crate) at: Where<'a>,
    pub(crate) text: &'a str,
    /// Its role, whether it is tested row by row, and its number in the
    /// role: one for every item that displays the string so.
    pub(crate) key: u64,
}

impl<'a> Shown<'a> {
    fn key(role: usize, split: bool, n: u32) -> u64 {
        u64::from(n) | (role as u64) << 32 | u64::from(split) << 40
    }

    /// The rows a phrase is tested against: each of a property's or a
    /// line's, the rest whole.
    pub(crate) fn rows(self) -> impl Iterator<Item = &'a str> + 'a {
        let split = self.key >> 40 == 1;
        self.text.split(move |c| split && c == '\n')
    }
}

impl<'a> BodyRef<'a> {
    /// The body of the item at `row` of `body`, nothing of its placement
    /// read: what a load asks of its own bodies before it places them.
    #[inline]
    pub(super) fn bare(tables: &'a Tables, body: &'a form::Body, row: u32) -> BodyRef<'a> {
        BodyRef {
            tables,
            body,
            fixed: &body.fixed[row as usize],
            row,
            tab: None,
        }
    }

    #[inline]
    fn of(tables: &'a Tables, table: &'a Table, holding: &'a Holding, row: u32) -> BodyRef<'a> {
        BodyRef {
            tables,
            body: &holding.body,
            fixed: &holding.body.fixed[row as usize],
            row,
            tab: table.unread(holding.location as usize),
        }
    }

    /// The item as a document, as `show`, a row, the panel and the window
    /// print it: the printing's door, and no other reader's. Made from
    /// the normal form, with what its place adds to its unread.
    pub fn document(self) -> Cow<'a, Item> {
        let mut item = form::item(self.tables, self.body, self.row);
        item.unread.extend(self.tab.cloned());
        Cow::Owned(item)
    }

    /// What is kept of it (`kept.rs`): its document without what its
    /// place adds, its class, its category and its raw note.
    pub(crate) fn kept(self) -> Kept {
        form::kept(self.tables, self.body, self.row)
    }

    #[inline]
    pub fn id(self) -> Id<'a> {
        self.fixed.id.read(self.tables)
    }

    #[inline]
    pub fn realm(self) -> &'a str {
        self.tables.str(self.body.at.realm)
    }

    #[inline]
    pub fn name(self) -> Option<&'a str> {
        self.tables.opt(self.fixed.name)
    }

    #[inline]
    pub fn typeline(self) -> Option<&'a str> {
        self.tables.opt(self.fixed.typeline)
    }

    #[inline]
    pub fn base(self) -> Option<&'a str> {
        self.tables.opt(self.fixed.base)
    }

    /// Its name and type line as one number, and its base as one: equal
    /// where the texts are, since a table holds each text once; none
    /// where it has neither. What an order groups items by before it
    /// reads any text (`answer::ranked`).
    pub(crate) fn header_key(self, base: bool) -> Option<u64> {
        use super::form::Number as _;
        let n = |s: Option<form::Str<{ form::HEADER }>>| s.map_or(0, |s| u64::from(s.at()) + 1);
        let key = match base {
            true => n(self.fixed.base),
            false => n(self.fixed.name) << 32 | n(self.fixed.typeline),
        };
        (key != 0).then_some(key)
    }

    #[inline]
    pub fn rarity(self) -> Option<&'a str> {
        self.tables.opt(self.body.rarity(self.tables, self.row))
    }

    #[inline]
    pub fn frame(self) -> Option<&'a str> {
        self.tables.opt(self.body.frame(self.tables, self.row))
    }

    #[inline]
    pub fn note(self) -> Option<&'a str> {
        self.tables.opt(self.body.rare(self.row).note)
    }

    #[inline]
    pub fn ilvl(self) -> Option<i64> {
        self.small(0)
    }

    #[inline]
    pub fn stack(self) -> Option<i64> {
        self.small(1)
    }

    #[inline]
    pub fn reqlevel(self) -> Option<i64> {
        self.small(2)
    }

    #[inline]
    fn small(self, at: usize) -> Option<i64> {
        match self.fixed.small {
            form::Small::Narrow(narrow) => form::Small::NARROW[at]
                .map(|at| narrow[at])
                .filter(|n| *n != form::Small::NONE)
                .map(i64::from),
            form::Small::Wide(_) => self.fixed.six(self.tables)[at],
        }
    }

    /// Where its place gives it a cell, from its own facts alone
    /// ([`cell_of`](super::cell_of)).
    pub(crate) fn cell(self) -> Option<Cell> {
        let cell = match (self.small(4), self.small(5)) {
            (Some(x), Some(y)) => Some(Cell { x, y }),
            _ => None,
        };
        super::cell_at(
            cell,
            self.is_socketed(),
            self.tables.str(self.body.at.kind),
            self.tables.opt(self.body.container(self.tables, self.row)),
        )
    }

    /// Every yes the body says, as GGG spells them, sorted.
    #[inline]
    pub fn flags(
        self,
    ) -> impl ExactSizeIterator<Item = &'a str> + DoubleEndedIterator + Clone + 'a {
        self.tables.strs::<{ form::WORD }>(self.fixed.flags)
    }

    /// The displayed properties, in order.
    #[inline]
    pub fn properties(
        self,
    ) -> impl ExactSizeIterator<Item = PropRef<'a>> + DoubleEndedIterator + Clone + 'a {
        let tables = self.tables;
        self.body.run[self.fixed.properties_at()]
            .iter()
            .map(move |slot| PropRef::of(tables, slot))
    }

    /// The properties the deriver keeps for `array`: the requirements, or
    /// the displayed properties, of every other array among them.
    #[inline]
    pub fn properties_in(
        self,
        array: &str,
    ) -> impl ExactSizeIterator<Item = PropRef<'a>> + DoubleEndedIterator + Clone + 'a {
        let tables = self.tables;
        let at = if array == "requirements" {
            self.fixed.requirements_at()
        } else {
            self.fixed.properties_at()
        };
        self.body.run[at]
            .iter()
            .map(move |slot| PropRef::of(tables, slot))
    }

    /// The displayed occurrences of lines, in order.
    #[inline]
    pub fn lines(
        self,
    ) -> impl ExactSizeIterator<Item = LineRef<'a>> + DoubleEndedIterator + Clone + 'a {
        let tables = self.tables;
        self.body.run[self.fixed.lines_at()]
            .iter()
            .map(move |slot| LineRef::of(tables, slot))
    }

    /// Whether the body carries a socket collection (`[]` among them).
    #[inline]
    pub fn has_sockets(self) -> bool {
        self.body.rare(self.row).sockets.is_some()
    }

    /// The socket collection, in the body's order; none where the body
    /// carries no `sockets`.
    #[inline]
    pub fn sockets(self) -> Option<Sockets<'a>> {
        self.body.rare(self.row).sockets.map(|list| Sockets {
            of: SocketsOf::Form {
                tables: self.tables,
                list: self.tables.list(list),
            },
        })
    }

    /// What the deriver met and could not read of the body, and the
    /// reason its place adds (`corpus::tab_type_unread`).
    #[inline]
    pub fn unread(self) -> impl Iterator<Item = &'a Unread> + Clone + 'a {
        form::unread(self.tables, self.body.rare(self.row)).chain(self.tab)
    }

    /// Every displayed string a phrase is tested against, row by row
    /// ([`Item::displayed`] is this over the document).
    pub fn displayed(self) -> impl Iterator<Item = (Where<'a>, &'a str)> + 'a {
        self.shown()
            .flat_map(|shown| shown.rows().map(move |row| (shown.at, row)))
    }

    /// Every displayed string whole, each a string of the corpus's tables
    /// by its number: a header's, each property's text, the item level and
    /// the requirements, each line's text. A property's and a line's are
    /// tested row by row, and the rest whole ([`Shown::rows`]).
    pub(crate) fn shown(self) -> impl Iterator<Item = Shown<'a>> + 'a {
        use form::Number as _;
        let tables = self.tables;
        let header = [
            (Where::Name, self.fixed.name),
            (Where::Typeline, self.fixed.typeline),
            (Where::Base, self.fixed.base),
        ]
        .into_iter()
        .filter_map(move |(at, n)| {
            n.map(|n| Shown {
                at,
                text: tables.str(n),
                key: Shown::key(form::HEADER, false, n.at()),
            })
        });
        let whole = move |at: Where<'a>, n: Option<form::Str<{ form::SHOWN }>>| {
            n.map(|n| Shown {
                at,
                text: tables.str(n),
                key: Shown::key(form::SHOWN, false, n.at()),
            })
        };
        let properties = self.properties().map(|p| Shown {
            at: Where::Property(p),
            text: p.text(),
            key: Shown::key(form::SHOWN, true, p.rec.text.at()),
        });
        let item_level = whole(Where::ItemLevel, self.fixed.item_level);
        let requires = whole(Where::Requires, self.fixed.requires);
        let lines = self.lines().map(|l| Shown {
            at: Where::Line(l),
            text: l.text(),
            key: Shown::key(form::SHOWN, true, l.rec.text.at()),
        });
        header
            .chain(properties)
            .chain(item_level)
            .chain(requires)
            .chain(lines)
    }

    /// The name an item socketed in this one names it by: its name and
    /// its type line, or whichever it has.
    pub(super) fn holder_name(self) -> Option<String> {
        super::holder_named(self.name(), self.typeline())
    }

    /// Whether it is socketed in an item.
    #[inline]
    pub(crate) fn is_socketed(self) -> bool {
        self.body.rare(self.row).socketed_in.is_some()
    }

    /// Whether it is removed.
    #[inline]
    pub(crate) fn removed(self) -> bool {
        self.body.removed_at(self.row).is_some()
    }
}

impl<'a> Sockets<'a> {
    /// A document's sockets, as a printing reads them.
    pub(crate) fn plain(sockets: &'a [Socket]) -> Sockets<'a> {
        Sockets {
            of: SocketsOf::Plain(sockets),
        }
    }

    #[inline]
    pub fn len(self) -> usize {
        match self.of {
            SocketsOf::Form { list, .. } => list.len(),
            SocketsOf::Plain(sockets) => sockets.len(),
        }
    }

    #[inline]
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// The socket at `at`.
    #[inline]
    pub fn get(self, at: usize) -> Option<SocketRead<'a>> {
        match self.of {
            SocketsOf::Form { tables, list } => list
                .get(at)
                .and_then(|&w| form::listed(w))
                .map(|n| SocketRead::of(tables, n)),
            SocketsOf::Plain(sockets) => sockets.get(at).map(SocketRead::plain),
        }
    }

    /// Each socket, in order.
    #[inline]
    pub fn iter(self) -> impl ExactSizeIterator<Item = SocketRead<'a>> + Clone + 'a {
        (0..self.len()).map(move |at| {
            self.get(at).unwrap_or(SocketRead {
                group: None,
                colour: None,
                colour_unread: false,
                kind: None,
            })
        })
    }
}

impl<'a> SocketRead<'a> {
    #[inline]
    fn plain(socket: &'a Socket) -> SocketRead<'a> {
        SocketRead {
            group: socket.group,
            colour: socket.colour.as_deref(),
            colour_unread: socket.colour_unread,
            kind: socket.kind.as_deref(),
        }
    }

    #[inline]
    fn of(tables: &'a Tables, n: form::SocketN) -> SocketRead<'a> {
        let socket = tables.socket(n);
        SocketRead {
            group: socket.group,
            colour: tables.opt(socket.colour),
            colour_unread: socket.colour_unread,
            kind: tables.opt(socket.kind),
        }
    }
}

impl<'a> ItemRef<'a> {
    /// The item at `at` of a corpus's form: the corpus's alone.
    #[inline]
    pub(super) fn at(form: &'a Form, table: &'a Table, at: usize) -> ItemRef<'a> {
        let (holding, row) = form.at(at);
        ItemRef {
            tables: &form.tables,
            table,
            holding,
            row,
        }
    }

    #[inline]
    fn fixed(self) -> &'a Fixed {
        &self.holding.body.fixed[self.row as usize]
    }

    #[inline]
    fn rare(self) -> &'a form::Rare {
        self.holding.body.rare(self.row)
    }

    #[inline]
    fn joined(self) -> &'a Joined {
        self.holding.placement.joined(self.row)
    }

    /// What the body says.
    #[inline]
    pub fn body(self) -> BodyRef<'a> {
        BodyRef::of(self.tables, self.table, self.holding, self.row)
    }

    /// The item as a document ([`BodyRef::document`]): with what its place
    /// adds to its unread.
    #[inline]
    pub fn document(self) -> Cow<'a, Item> {
        self.body().document()
    }

    #[inline]
    pub fn id(self) -> Id<'a> {
        self.body().id()
    }

    /// What is unread of the item: its body's, and the reason its place
    /// adds (`corpus::tab_type_unread`).
    #[inline]
    pub fn unread(self) -> impl Iterator<Item = &'a Unread> + Clone + 'a {
        self.body().unread()
    }

    #[inline]
    pub fn place(self) -> PlaceRef<'a> {
        PlaceRef { item: self }
    }

    #[inline]
    pub fn class(self) -> &'a Classed {
        self.tables.class(self.fixed().class)
    }

    #[inline]
    pub fn category(self) -> &'a Category {
        self.tables.category(self.fixed().category)
    }

    #[inline]
    pub fn price(self) -> &'a Priced {
        &self.joined().price
    }

    #[inline]
    pub fn site(self) -> &'a Sited {
        &self.joined().site
    }

    /// The body's raw note, which the listing state prices from.
    #[inline]
    pub(crate) fn raw_note(self) -> Option<&'a str> {
        self.tables.opt(self.rare().raw_note)
    }

    /// The body carries a `note` that is no string.
    #[inline]
    pub(crate) fn note_unread(self) -> bool {
        self.rare().note_unread
    }

    /// The item as the price's join asks it (`price::Asked`).
    #[inline]
    pub(crate) fn asked(self) -> Asked<'a> {
        asked(self.tables, &self.holding.body, self.row)
    }

    /// What is kept of the item (`kept.rs`).
    #[inline]
    pub(crate) fn kept(self) -> Kept {
        self.body().kept()
    }

    /// Whether this is the very item `other` is: the same row of one
    /// body, with one placement, as one corpus holds it and the next
    /// carries it where nothing of it moved.
    #[inline]
    pub fn is(self, other: ItemRef<'_>) -> bool {
        std::ptr::eq(&*self.holding.body, &*other.holding.body)
            && std::ptr::eq(&*self.holding.placement, &*other.holding.placement)
            && self.row == other.row
    }

    /// The item read back as a held item: its document, its place made,
    /// and what the corpus holds beside them. What a corpus is compared
    /// by (`Corpus::unlike`), and nothing that answers.
    pub(crate) fn held(self) -> Held {
        let joined = self.joined();
        Held {
            item: self.document().into_owned(),
            place: self.place().made(),
            class: self.class().clone(),
            category: self.category().clone(),
            price: joined.price.clone(),
            site: joined.site.clone(),
            note: self.raw_note().map(str::to_string),
            note_unread: self.note_unread(),
        }
    }
}

/// Two are equal where each reads back as the other says
/// (`Held::same`), whatever corpus holds each.
impl PartialEq for ItemRef<'_> {
    fn eq(&self, other: &ItemRef<'_>) -> bool {
        self.held().same(&other.held())
    }
}

impl<'a> PlaceRef<'a> {
    /// Its location's number in the location table.
    #[inline]
    fn location(self) -> usize {
        self.item.holding.location as usize
    }

    #[inline]
    pub fn realm(self) -> &'a str {
        self.item.tables.str(self.item.holding.body.at.realm)
    }

    /// Its location's number and its league's as one number: equal where
    /// every text a place order reads is, since the tab a page is of, the
    /// name and the id are its location's and a table holds each league
    /// once. The league is the item's own, so a removed character item,
    /// in the league it was last seen in, is told apart from its
    /// character's live ones. What a place order groups items by before
    /// it reads any text (`answer::ranked`).
    pub(crate) fn order_key(self) -> u64 {
        use super::form::Number as _;
        let league = self
            .item
            .holding
            .body
            .league(self.item.row)
            .map_or(0, |s| u64::from(s.at()) + 1);
        (self.location() as u64) << 32 | league
    }

    #[inline]
    pub fn league(self) -> Option<&'a str> {
        self.item
            .tables
            .opt(self.item.holding.body.league(self.item.row))
    }

    /// `stash` or `character`.
    #[inline]
    pub fn kind(self) -> &'a str {
        self.item.tables.str(self.item.holding.body.at.kind)
    }

    #[inline]
    pub fn id(self) -> &'a str {
        self.item.tables.str(self.item.holding.body.at.id)
    }

    /// The location's name as GGG gives it ([`Place::name`]).
    #[inline]
    pub fn name(self) -> Option<&'a str> {
        self.item.table.name(self.location())
    }

    /// GGG's `type` of the tab ([`Place::tab_type`]).
    #[inline]
    pub fn tab_type(self) -> Option<&'a str> {
        self.item.table.tab_type(self.location())
    }

    /// A substash's tab.
    #[inline]
    pub fn parent(self) -> Option<TabRef<'a>> {
        self.item.table.parent(self.location())
    }

    #[inline]
    pub fn container(self) -> Option<&'a str> {
        self.item.tables.opt(
            self.item
                .holding
                .body
                .container(self.item.tables, self.item.row),
        )
    }

    /// The id of the item this one is socketed in.
    #[inline]
    pub fn socketed_in(self) -> Option<&'a str> {
        self.item.tables.opt(self.item.rare().socketed_in)
    }

    /// The name of the item this one is socketed in, as the corpus found
    /// it: none where it is socketed in none, or found none.
    pub fn holder_name(self) -> Option<String> {
        let rare = self.item.rare();
        rare.socketed_in?;
        if let Some(holder) = rare.holder {
            let holder = BodyRef::of(
                self.item.tables,
                self.item.table,
                self.item.holding,
                holder.row(),
            );
            return (!holder.is_socketed())
                .then(|| holder.holder_name())
                .flatten();
        }
        self.item
            .holding
            .placement
            .elsewhere(self.item.row)
            .flatten()
            .map(str::to_string)
    }

    /// Where in a tab or a character's inventory the item sits
    /// ([`Place::cell`]).
    #[inline]
    pub fn cell(self) -> Option<Cell> {
        self.item.body().cell()
    }

    /// When the location was last fetched ([`Place::fetched_at`]).
    #[inline]
    pub fn fetched_at(self) -> Option<i64> {
        self.item.table.fetched_at(self.location())
    }

    /// Whether the tab is public ([`Place::public`]).
    #[inline]
    pub fn public(self) -> Option<bool> {
        self.item.joined().public.flag()
    }

    /// Whether the tab is public as the join found it, every state apart:
    /// what the field `tab.public` is evaluated by.
    #[inline]
    pub(crate) fn tab_public(self) -> TabPublic {
        self.item.joined().public
    }

    /// Whether the tab's name carries the remove-only mark
    /// ([`Place::remove_only`]).
    #[inline]
    pub fn remove_only(self) -> Option<bool> {
        self.item.table.remove_only(self.location())
    }

    /// The place as a row prints it.
    pub fn made(self) -> Place {
        Place {
            realm: self.realm().to_string(),
            league: self.league().map(str::to_string),
            kind: self.kind().to_string(),
            id: self.id().to_string(),
            name: self.name().map(str::to_string),
            tab_type: self.tab_type().map(str::to_string),
            parent: self.parent().map(|tab| Named {
                id: tab.id.to_string(),
                name: tab.name.map(str::to_string),
            }),
            container: self.container().map(str::to_string),
            socketed_in: self.socketed_in().map(|id| Named {
                id: id.to_string(),
                name: self.holder_name(),
            }),
            cell: self.cell(),
            fetched_at: self.fetched_at(),
            fetched_at_age: None,
            public: self.public(),
            remove_only: self.remove_only(),
        }
    }
}

impl<'a> LineRef<'a> {
    #[inline]
    fn of(tables: &'a Tables, slot: &'a NonZeroU32) -> LineRef<'a> {
        let (seg, rec) = tables.line(LineN::from_run(*slot));
        LineRef {
            tables,
            seg,
            rec,
            slot,
        }
    }

    /// The source array, without its `Mods`.
    #[inline]
    pub fn source(self) -> &'a str {
        self.tables.str(self.rec.source)
    }

    /// The flags the body sets on the line.
    #[inline]
    pub fn flags(self) -> impl ExactSizeIterator<Item = &'a str> + Clone + 'a {
        self.tables.strs::<{ form::WORD }>(self.rec.flags)
    }

    /// The line's `flags` is no object.
    #[inline]
    pub fn flags_unread(self) -> bool {
        self.rec.flags_unread
    }

    /// The flags whose value was no boolean.
    #[inline]
    pub fn flags_unknown(self) -> impl ExactSizeIterator<Item = &'a str> + Clone + 'a {
        self.tables.strs::<{ form::WORD }>(self.rec.flags_unknown)
    }

    #[inline]
    pub fn template(self) -> &'a str {
        self.tables.str(self.rec.template)
    }

    /// As shown, with its numbers; a mod over several rows holds `\n`.
    #[inline]
    pub fn text(self) -> &'a str {
        self.tables.str(self.rec.text)
    }

    /// The displayed rows: a phrase tests each on its own.
    #[inline]
    pub fn shown_rows(self) -> impl Iterator<Item = &'a str> + 'a {
        self.text().split('\n')
    }

    /// Every template that names this occurrence exactly (C90, the
    /// templates that name a line): its whole text's, and each row's of a
    /// mod displayed over several.
    #[inline]
    pub fn names(self) -> impl Iterator<Item = &'a str> + 'a {
        let tables = self.tables;
        std::iter::once(self.template()).chain(
            self.seg
                .rows(self.rec.rows)
                .iter()
                .map(move |row| tables.str(row.template)),
        )
    }

    /// The mod's numbers whole, as a slot word names them where the mod
    /// is named whole.
    #[inline]
    pub fn whole(self) -> Numbers<'a> {
        Numbers::of(self.template(), self.seg.numbers(self.rec.numbers), Some(0))
    }

    /// Whether the mod is displayed over several rows.
    #[inline]
    pub fn has_rows(self) -> bool {
        self.rec.rows.len != 0
    }

    /// The numbers of each row of a mod displayed over several, in order.
    #[inline]
    pub fn rows(self) -> impl ExactSizeIterator<Item = Numbers<'a>> + Clone + 'a {
        let (tables, seg) = (self.tables, self.seg);
        seg.rows(self.rec.rows).iter().map(move |row| {
            Numbers::of(
                tables.str(row.template),
                seg.numbers(row.numbers),
                row.first.map(|f| f as usize),
            )
        })
    }

    /// The row at `at` of [`LineRef::rows`].
    #[inline]
    pub fn row(self, at: usize) -> Option<Numbers<'a>> {
        self.rows().nth(at)
    }

    /// Whether this is the very occurrence `other` is.
    #[inline]
    pub fn is(self, other: LineRef<'_>) -> bool {
        std::ptr::eq(self.slot, other.slot)
    }

    /// The line's number among its corpus's lines: one for every
    /// occurrence of one line, whatever item has it. What an ask finds
    /// what it makes of a line by (`readings.rs`).
    #[inline]
    pub(crate) fn number(self) -> u32 {
        use super::form::Number as _;
        LineN::from_run(*self.slot).at()
    }
}

impl<'a> PropRef<'a> {
    #[inline]
    fn of(tables: &'a Tables, slot: &'a NonZeroU32) -> PropRef<'a> {
        let (_, rec) = tables.property(PropN::from_run(*slot));
        PropRef { tables, rec, slot }
    }

    /// The body's key: `properties`, `additionalProperties`, …
    #[inline]
    pub fn array(self) -> &'a str {
        self.tables.str(self.rec.array)
    }

    #[inline]
    pub fn name(self) -> &'a str {
        self.tables.str(self.rec.name)
    }

    /// The values, in order.
    #[inline]
    pub fn values(self) -> impl ExactSizeIterator<Item = &'a str> + Clone + 'a {
        self.tables.strs::<{ form::SHOWN }>(self.rec.values)
    }

    /// The value at `at`.
    #[inline]
    pub fn value(self, at: usize) -> Option<&'a str> {
        self.values().nth(at)
    }

    /// The string the player sees.
    #[inline]
    pub fn text(self) -> &'a str {
        self.tables.str(self.rec.text)
    }

    /// Whether this is the very element `other` is.
    #[inline]
    pub fn is(self, other: PropRef<'_>) -> bool {
        std::ptr::eq(self.slot, other.slot)
    }
}

/// One item held as a corpus holds each of its items, outside any
/// corpus: `show`'s item, and a test's. Its own tables, body, placement
/// and location table, read through the one set of handles.
#[derive(Debug)]
pub(crate) struct Lone {
    form: Form,
    table: Table,
}

impl Lone {
    /// The item `kept` lies as at the location `location` of `table`,
    /// with `joined` its price.
    pub(crate) fn of(kept: Kept, table: Table, location: usize, joined: Joined) -> Lone {
        let mut making = form::Making::over(&Tables::default());
        let body = making.body(std::slice::from_ref(&kept));
        let tables = making.tables().unwrap_or_default();
        let placement = form::Placement::of(Box::new([]), Column::of(std::iter::once(joined)));
        let holdings = body
            .map(|body| Holding {
                body: Arc::new(body),
                placement: Arc::new(placement),
                start: 0,
                location: location as u32,
            })
            .into_iter()
            .collect();
        Lone {
            form: Form::of(tables, holdings),
            table,
        }
    }

    /// The item.
    pub(crate) fn item(&self) -> ItemRef<'_> {
        ItemRef::at(&self.form, &self.table, 0)
    }

    /// The item priced at `joined`, its body as it was.
    pub(crate) fn priced(self, joined: Joined) -> Lone {
        let Form {
            tables,
            mut holdings,
            ..
        } = self.form;
        for holding in &mut holdings {
            holding.placement = Arc::new(form::Placement::of(
                Box::new([]),
                Column::of(std::iter::once(joined.clone())),
            ));
        }
        Lone {
            form: Form::of(tables, holdings),
            table: self.table,
        }
    }
}

/// The id of the item the item at `row` of `body` is socketed in.
pub(super) fn socketed_in<'a>(
    tables: &'a Tables,
    body: &'a form::Body,
    row: u32,
) -> Option<&'a str> {
    tables.opt(body.rare(row).socketed_in)
}

/// The league the item at `row` of `body` sits in.
pub(super) fn league<'a>(tables: &'a Tables, body: &'a form::Body, row: u32) -> Option<&'a str> {
    tables.opt(body.league(row))
}

/// The item at `row` of `body` as the price's join asks it
/// (`price::Asked`).
pub(super) fn asked<'a>(tables: &'a Tables, body: &'a form::Body, row: u32) -> Asked<'a> {
    let item = BodyRef::bare(tables, body, row);
    let (fixed, rare) = (item.fixed, body.rare(row));
    Asked {
        id: item.id().text(),
        removed: item.removed(),
        socketed: rare.socketed_in.is_some(),
        note: tables.opt(rare.raw_note),
        note_unread: rare.note_unread,
        stack: crate::price::stack_of(item.unread(), item.stack(), tables.class(fixed.class)),
    }
}
