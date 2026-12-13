//! What a held corpus costs and where its bytes go
//! (`roadmap/briefs/corpus-bytes.md`): one process does one thing over a
//! world, opened as `ask-split.rs` opens it (the mock account, its facts
//! read-only, its intent through the read-only door or empty in memory
//! where nothing is at its path), and prints JSON lines.
//! `audits/corpus-memory-2026-12/measure.py` drives it and reads the
//! process from outside; it allocates through the system's allocator and
//! counts nothing of its own (C213, one program declares an allocator).
//! Never in the gate; run alone on the machine (C185, a measurement runs
//! alone).
//!
//! ```sh
//! corpus-bytes <mode> <store-dir> [--hold] [--decode N] [--workers N] [--ask NAME|all]
//!              [--scopes N,N,…] [--runs N] [--loads N] [--landings N] [--responses FILE]
//!              [--answering]
//! ```
//!
//! Every mode prints a line `{"checkpoint": …, "pid": …}` where it
//! passes one, and under `--hold` then waits for a line on stdin (or its
//! end) before it goes on: the store and the intent open, the corpus
//! held, its index of ids made, each ask answered, each reload. The
//! modes:
//!
//! - `open`: the store and the intent opened, and the exit.
//! - `load`: then the pc corpus loaded, live, the kept file's decode on
//!   `--decode` workers where it is given; whether the load derived or
//!   read what was kept is its line's `locations_derived`. Every mode
//!   that loads so passes three checkpoints before its own work: `load`,
//!   the corpus held, and `ids`, after one `Corpus::held` of its first
//!   item, which makes the corpus's index of ids where the load did not
//!   (a live load makes it only where an item is socketed in another
//!   location's item; the line's `ms`, the call's time, says which), so
//!   the index is the difference of the two readings; then `shown`,
//!   after one `Corpus::shown` of that item, which adds what showing a
//!   first item makes beside the index. Then a line `gone`: the ids a live read leaves out, as the
//!   store's rows give them (`CorpusHeader::gone`), by kind, with their
//!   bytes, which the corpus keeps in its map of what left.
//! - `ask`: then the ask `--ask` names (default `empty`; `all` is the
//!   nine in turn), each once, on `--workers` workers through
//!   `answer::answer_on` where it is given and by the crate's own rule
//!   where not.
//! - `walk`: then the walk (below): bytes by field, by group and by kind.
//! - `vocab`: the vocabulary of each group and field, and of each group
//!   against the items seen in a shuffle seeded at 7, at 1, 2, 5, 10 and
//!   20 thousand and the population's end, a checkpoint past it left out:
//!   counts and bytes alone, never a text.
//! - `savings`: what a layout would save, computed from the walk and the
//!   vocabulary, never built, beside the kept form's bytes an item.
//! - `warm`: a holder (`Holder::corpus`) loads, then each of the nine
//!   asks `--runs` times (default 11) after one untimed, then `priced`
//!   so again over a scope that names places (C204): `scoped`, every
//!   location that holds an item, whose matches are the unscoped ask's,
//!   and `one`, the corpus's first item's location; then the holder's
//!   check over the corpus it holds, as `keystroke-cost.rs` times it:
//!   each one's median and range in milliseconds.
//! - `sweep`: over scopes of the first tabs in the corpus's order that
//!   hold each count of `--scopes` (default 4000,8000,22000,44000,113000,
//!   1000000; a count past the corpus is left out, and the corpus whole
//!   is always one), each ask on 1, 2, 4, 8 and every core through
//!   `answer::answer_on`, `--runs` times after one untimed: its median
//!   and range. A tab is taken whole, so a scope's line carries the
//!   count asked (`asked`) and the items its places hold as the answer
//!   counts them (`items`).
//! - `reload`: a holder loads `--loads` times (default 40), membership
//!   `live` and `all` by turns, a checkpoint after each.
//! - `landing`: writes. A holder loads, then the first tab of the
//!   responses file `--responses` names is recorded again `--landings`
//!   times (default 200), short of its last item and whole by turns, as
//!   `landed-tab.rs` records it, each landing checked and a checkpoint
//!   after it. A landing is checked by the ids the body's item tree
//!   carries, each item and each gem socketed in it as the store's ingest
//!   lifts them: the corpus holds exactly those in the tab and, beside
//!   them, what it held outside the tab at the first load. The first
//!   tab is the file's first `stash` line with an item, at the
//!   coordinate its `params` name (pc Standard where it names none, as
//!   `responses-world` reads it). Under `--answering`, an
//!   ask (`empty`) answers over the corpus held before each landing, again
//!   and again, from before the tab is recorded until after the
//!   checkpoint, which so reads the next corpus made with an ask still
//!   answering over the last (the design's decision 11). The world is
//!   left holding what it held.
//!
//! The first eight asks are `tools/ask-times.py`'s (`ASKS`), each written
//! here as the request `acq --json search --realm pc --limit 10` sends
//! for its words: `empty`, `line`, `total`, `facts`, `pattern`,
//! `counted`, `priced`, `sorted`. The ninth, `named`, is every item
//! ordered by name (`--sort name`): the one order over every match the
//! eight do not hold, kept out of `ask-times.py` so its block of eight
//! stays comparable.
//!
//! # The walk
//!
//! Each string's and each vector's capacity, each box's and each `Arc`'s
//! allocation at its type's size, over every field of every `Held` the
//! corpus hands out (`Corpus::items`) and what it owns; and each
//! allocation's size rounded up as macOS's classic malloc rounded it (to
//! 16 bytes up to 1008, to 512 up to 127 KiB, to a 16 KiB page above): a
//! model of the rounding's share, not the allocator's own classes, which
//! a newer macOS draws otherwise, so the residual is read against the
//! bytes asked and against the model both. It runs after the
//! checkpoints, so it is in none. What it cannot reach from outside the
//! crate, and so leaves to the residual against the zones' bytes, besides
//! the corpus's own maps and `made`: a `Category`'s colour reason and the
//! capacity of its list (counted at its length); and the raw note a
//! `Held` keeps beside its item, counted at `Item.note`'s length (the
//! body's note, normalised as a displayed string is). A `BTreeMap`'s
//! nodes are counted as one leaf of eleven entries for each eleven, which
//! is what a map of up to eleven entries holds. A kind is the item's
//! frame crossed with its tab's type (`character` for a character's
//! item). The walk prints counts and bytes, never an id, a name, a note
//! or any other text of an item: it runs over real items.
//!
//! Decision 2's table, which the code reads from this doc at its start
//! and holds every field it walks to (a field with no row is refused):
//! the one definition of each field's group. A field written `.x[]` is
//! the texts or values a vector holds, beside the vector's own buffer
//! under `.x`; a buffer of structs or of strings' headers is `inline`,
//! a buffer of numbers or of the static words a list points at is its
//! values' group. The groups: `closed`, closed words; `game`, names the
//! game fixes; `own`, text an item alone has; `restates`, text that
//! restates fields; `values`, numbers and a property's values;
//! `unqueried`, texts no query reads; `location`, what a location has and
//! each item repeats; `inline`, the structs' inline bytes and the buffers
//! that hold them.
//!
//! | Field | Group |
//! | --- | --- |
//! | `Corpus.items` | `inline` |
//! | `Arc<Held>` | `inline` |
//! | `Held.note` | `own` |
//! | `Facts.id` | `own` |
//! | `Facts.realm` | `location` |
//! | `Facts.league` | `location` |
//! | `Facts.location_kind` | `location` |
//! | `Facts.location_id` | `location` |
//! | `Facts.container` | `location` |
//! | `Facts.socketed_in` | `location` |
//! | `Facts.first_seen_age` | `restates` |
//! | `Facts.last_seen_age` | `restates` |
//! | `Facts.removed_at_age` | `restates` |
//! | `Item.name (unique)` | `game` |
//! | `Item.name (other)` | `own` |
//! | `Item.typeline` | `game` |
//! | `Item.base` | `game` |
//! | `Item.rarity` | `closed` |
//! | `Item.frame` | `closed` |
//! | `Item.item_level` | `restates` |
//! | `Item.note` | `own` |
//! | `Item.descr` | `unqueried` |
//! | `Item.texts` | `inline` |
//! | `Item.texts[] key` | `closed` |
//! | `Item.texts[] value` | `unqueried` |
//! | `Item.monster_level` | `restates` |
//! | `Item.icon` | `game` |
//! | `Item.flags` | `inline` |
//! | `Item.flags[]` | `closed` |
//! | `Item.properties` | `inline` |
//! | `Item.requirements` | `inline` |
//! | `Item.requires` | `restates` |
//! | `Item.lines` | `inline` |
//! | `Item.sockets` | `inline` |
//! | `Item.unread` | `inline` |
//! | `Property.array` | `closed` |
//! | `Property.name` | `game` |
//! | `Property.values` | `inline` |
//! | `Property.values[]` | `values` |
//! | `Property.text` | `restates` |
//! | `Property.pieces` | `inline` |
//! | `Piece.text` | `restates` |
//! | `Line.source` | `closed` |
//! | `Line.flags` | `inline` |
//! | `Line.flags[]` | `closed` |
//! | `Line.flags_unknown` | `inline` |
//! | `Line.flags_unknown[]` | `closed` |
//! | `Line.template` | `game` |
//! | `Line.numbers` | `values` |
//! | `Line.text` | `restates` |
//! | `Line.rows` | `inline` |
//! | `Row.template` | `game` |
//! | `Row.numbers` | `values` |
//! | `Socket.colour` | `closed` |
//! | `Socket.kind` | `closed` |
//! | `Unread.part` | `closed` |
//! | `Unread.problem` | `restates` |
//! | `Unread.name` | `game` |
//! | `Place.realm` | `location` |
//! | `Place.league` | `location` |
//! | `Place.kind` | `location` |
//! | `Place.id` | `location` |
//! | `Place.name` | `location` |
//! | `Place.tab_type` | `location` |
//! | `Place.parent.id` | `location` |
//! | `Place.parent.name` | `location` |
//! | `Place.container` | `location` |
//! | `Place.socketed_in.id` | `location` |
//! | `Place.socketed_in.name` | `location` |
//! | `Place.fetched_at_age` | `location` |
//! | `Classed.names` | `inline` |
//! | `Classed.names[]` | `game` |
//! | `Classed.otherwise` | `inline` |
//! | `Category.listed` | `closed` |
//! | `Priced.price` | `inline` |
//! | `PriceOf.amount` | `values` |
//! | `PriceOf.lot` | `values` |
//! | `PriceOf.kind` | `closed` |
//! | `PriceOf.currency` | `closed` |
//! | `PriceOf.text` | `restates` |
//! | `PriceOf.from` | `restates` |
//! | `PriceOf.why` | `restates` |
//! | `Priced.none.kind` | `closed` |
//! | `Priced.none.why` | `restates` |
//!
//! A unique's name is a name the game fixes and any other item's name is
//! its own (a rare's composed name), by the item's rarity. A reason
//! (`Unread.problem`) is a sentence the deriver writes from what it met,
//! so it restates. A price's `from` names the item or the tab it came
//! from, which the item's facts and place hold.
//!
//! # What a layout would save
//!
//! Computed, never built, from one ledger of the walk's own visit: each
//! owned string with its own allocation, each other allocation, each
//! static word. The ledger is refused unless each group's bytes in it are
//! the walk's for that group, no field is both a string and another
//! allocation, and its strings and other allocations add up to the walk's
//! whole (its `reconciled` line). Each saving's line carries its
//! baseline: the allocations of the very strings it replaces and their
//! 24-byte headers, how many, and what replaces them. Interned: each
//! group's owned strings, and one pool of every one, against their
//! distinct texts once and four bytes an occurrence; the static words a
//! category points at are interned already and are none of it. Restating
//! text dropped: the group's strings, beside the share of lines whose
//! `text` is exactly its template with its numbers put back in order (a
//! whole number written without a point). A location's fields once a
//! location: each location field of a location that every item there
//! holds alike is kept once, and any other stays with each item, so the
//! estimate loses nothing; and a pointer an item. A closed word as a
//! byte: its strings and the category's pointers to static words, against
//! a byte each. Beside them the kept form's bytes an item (`kept::encode`
//! of `Kept::of` each item).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{BufRead, Write};
use std::mem::size_of;
use std::sync::Arc;
use std::time::Instant;

use acquisition_search::answer::{Membership, answer_on};
use acquisition_search::corpus::{Held, Named, Place, Split};
use acquisition_search::derive::{Facts, Item, Line, Part, Piece, Property, Row, Socket, Unread};
use acquisition_search::kept::{self, Kept};
use acquisition_search::price::Sited;
use acquisition_search::{Category, Classed, Corpus, Holder, PriceOf, Priced, Realm, Request};
use acquisition_store::{
    Annotations, Endpoint, FactsWriter, Index, RealmScope, Store, annotations_path,
};
use serde_json::{Value, json};

type Failed = Box<dyn std::error::Error>;

/// This file, whose doc holds decision 2's table.
const SOURCE: &str = include_str!("corpus-bytes.rs");

const SEED: u64 = 7;
const SEEN: [usize; 5] = [1_000, 2_000, 5_000, 10_000, 20_000];
const LIFE: &str = "\"# to maximum Life\"";

// ---- the groups and the table -------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Group {
    Closed,
    Game,
    Own,
    Restates,
    Values,
    Unqueried,
    Location,
    Inline,
}

impl Group {
    const ALL: [Group; 8] = [
        Group::Closed,
        Group::Game,
        Group::Own,
        Group::Restates,
        Group::Values,
        Group::Unqueried,
        Group::Location,
        Group::Inline,
    ];

    fn word(self) -> &'static str {
        match self {
            Group::Closed => "closed",
            Group::Game => "game",
            Group::Own => "own",
            Group::Restates => "restates",
            Group::Values => "values",
            Group::Unqueried => "unqueried",
            Group::Location => "location",
            Group::Inline => "inline",
        }
    }
}

/// Decision 2's table as this file's doc states it, in its order.
fn table() -> Result<Vec<(&'static str, Group)>, Failed> {
    let mut rows = Vec::new();
    for line in SOURCE.lines() {
        let Some(row) = line.strip_prefix("//! | `") else {
            continue;
        };
        let (field, rest) = row
            .split_once("` | `")
            .ok_or("a table row without two cells")?;
        let word = rest
            .strip_suffix("` |")
            .ok_or("a table row without its group")?;
        let group = Group::ALL
            .into_iter()
            .find(|g| g.word() == word)
            .ok_or_else(|| format!("the table's row {field} names no group: {word}"))?;
        if rows.iter().any(|(f, _)| *f == field) {
            return Err(format!("the table names {field} twice").into());
        }
        rows.push((field, group));
    }
    if rows.is_empty() {
        return Err("the doc holds no table".into());
    }
    Ok(rows)
}

/// The classic macOS malloc's size for an allocation of `bytes` (the doc).
fn rounded(bytes: usize) -> usize {
    match bytes {
        0 => 0,
        b if b <= 1008 => b.div_ceil(16) * 16,
        b if b <= 127 * 1024 => b.div_ceil(512) * 512,
        b => b.div_ceil(16384) * 16384,
    }
}

// ---- the visit ----------------------------------------------------------------------------------

/// What a visit of a held item tells, each by its field: each allocation
/// that is no string's, each owned string with its allocation, each
/// static word a buffer points at, and each number.
trait Sink {
    fn heap(&mut self, field: &'static str, bytes: usize);
    /// An owned string: its text, and its allocation where its capacity
    /// is above none.
    fn string(&mut self, field: &'static str, _text: &str, capacity: usize) {
        if capacity > 0 {
            self.heap(field, capacity);
        }
    }
    /// A static word: no allocation of its own, the buffer that points at
    /// it being the field's [`Sink::heap`].
    fn word(&mut self, _field: &'static str, _word: &'static str) {}
    fn number(&mut self, _field: &'static str, _value: f64) {}
}

fn owned(sink: &mut impl Sink, field: &'static str, s: &String) {
    sink.string(field, s, s.capacity());
}

fn maybe(sink: &mut impl Sink, field: &'static str, s: &Option<String>) {
    if let Some(s) = s {
        owned(sink, field, s);
    }
}

fn buffer<T>(sink: &mut impl Sink, field: &'static str, v: &Vec<T>) {
    if v.capacity() > 0 && size_of::<T>() > 0 {
        sink.heap(field, v.capacity() * size_of::<T>());
    }
}

fn strings(sink: &mut impl Sink, field: &'static str, each: &'static str, v: &Vec<String>) {
    buffer(sink, field, v);
    v.iter().for_each(|s| owned(sink, each, s));
}

fn numbers(sink: &mut impl Sink, field: &'static str, v: &Vec<Option<f64>>) {
    buffer(sink, field, v);
    v.iter().flatten().for_each(|n| sink.number(field, *n));
}

fn unread(sink: &mut impl Sink, u: &Unread) {
    let Unread {
        part,
        problem,
        line: _,
        name,
        socket: _,
    } = u;
    match part {
        Part::Field(s)
        | Part::Properties(s)
        | Part::Lines(s)
        | Part::Flags(s)
        | Part::Numbers(s) => owned(sink, "Unread.part", s),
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
        | Part::Weight => {}
    }
    owned(sink, "Unread.problem", problem);
    maybe(sink, "Unread.name", name);
}

fn unreads(sink: &mut impl Sink, field: &'static str, v: &Vec<Unread>) {
    buffer(sink, field, v);
    v.iter().for_each(|u| unread(sink, u));
}

fn property(sink: &mut impl Sink, p: &Property) {
    let Property {
        array,
        name,
        values,
        text,
        pieces,
        divided: _,
    } = p;
    owned(sink, "Property.array", array);
    owned(sink, "Property.name", name);
    buffer(sink, "Property.values", values);
    for v in values {
        owned(sink, "Property.values[]", v);
    }
    owned(sink, "Property.text", text);
    buffer(sink, "Property.pieces", pieces);
    for Piece { text, value: _ } in pieces {
        owned(sink, "Piece.text", text);
    }
}

fn line(sink: &mut impl Sink, l: &Line) {
    let Line {
        source,
        flags,
        flags_unread: _,
        flags_unknown,
        template,
        numbers: ns,
        text,
        rows,
    } = l;
    owned(sink, "Line.source", source);
    strings(sink, "Line.flags", "Line.flags[]", flags);
    strings(
        sink,
        "Line.flags_unknown",
        "Line.flags_unknown[]",
        flags_unknown,
    );
    owned(sink, "Line.template", template);
    numbers(sink, "Line.numbers", ns);
    owned(sink, "Line.text", text);
    buffer(sink, "Line.rows", rows);
    for Row {
        template,
        numbers: ns,
        first: _,
    } in rows
    {
        owned(sink, "Row.template", template);
        numbers(sink, "Row.numbers", ns);
    }
}

fn facts(sink: &mut impl Sink, f: &Facts) {
    let Facts {
        id,
        realm,
        league,
        location_kind,
        location_id,
        container,
        socketed_in,
        first_seen: _,
        first_seen_age,
        last_seen: _,
        last_seen_age,
        removed_at: _,
        removed_at_age,
    } = f;
    owned(sink, "Facts.id", id);
    owned(sink, "Facts.realm", realm);
    maybe(sink, "Facts.league", league);
    owned(sink, "Facts.location_kind", location_kind);
    owned(sink, "Facts.location_id", location_id);
    maybe(sink, "Facts.container", container);
    maybe(sink, "Facts.socketed_in", socketed_in);
    maybe(sink, "Facts.first_seen_age", first_seen_age);
    maybe(sink, "Facts.last_seen_age", last_seen_age);
    maybe(sink, "Facts.removed_at_age", removed_at_age);
}

/// A `BTreeMap`'s leaf of eleven entries, for each eleven (the doc).
fn tree_nodes<K, V>(sink: &mut impl Sink, field: &'static str, len: usize) {
    if len > 0 {
        let leaf = 8 + 11 * (size_of::<K>() + size_of::<V>()) + 4;
        for _ in 0..len.div_ceil(11) {
            sink.heap(field, leaf.div_ceil(8) * 8);
        }
    }
}

fn item(sink: &mut impl Sink, i: &Item) {
    let Item {
        facts: f,
        name,
        typeline,
        base,
        rarity,
        frame,
        ilvl: _,
        item_level,
        stack: _,
        reqlevel: _,
        note,
        descr,
        texts,
        monster_level,
        unidentified_tier: _,
        icon,
        flags,
        properties,
        requirements,
        requires,
        lines,
        sockets,
        cell: _,
        unread: u,
    } = i;
    facts(sink, f);
    let unique = rarity
        .as_deref()
        .is_some_and(|r| r.eq_ignore_ascii_case("unique"));
    maybe(
        sink,
        if unique {
            "Item.name (unique)"
        } else {
            "Item.name (other)"
        },
        name,
    );
    maybe(sink, "Item.typeline", typeline);
    maybe(sink, "Item.base", base);
    maybe(sink, "Item.rarity", rarity);
    maybe(sink, "Item.frame", frame);
    maybe(sink, "Item.item_level", item_level);
    maybe(sink, "Item.note", note);
    maybe(sink, "Item.descr", descr);
    tree_nodes::<String, String>(sink, "Item.texts", texts.len());
    for (k, v) in texts {
        owned(sink, "Item.texts[] key", k);
        owned(sink, "Item.texts[] value", v);
    }
    maybe(sink, "Item.monster_level", monster_level);
    maybe(sink, "Item.icon", icon);
    strings(sink, "Item.flags", "Item.flags[]", flags);
    buffer(sink, "Item.properties", properties);
    properties.iter().for_each(|p| property(sink, p));
    buffer(sink, "Item.requirements", requirements);
    requirements.iter().for_each(|p| property(sink, p));
    maybe(sink, "Item.requires", requires);
    buffer(sink, "Item.lines", lines);
    lines.iter().for_each(|l| line(sink, l));
    if let Some(sockets) = sockets {
        buffer(sink, "Item.sockets", sockets);
        for Socket {
            group: _,
            colour,
            colour_unread: _,
            kind,
        } in sockets
        {
            maybe(sink, "Socket.colour", colour);
            maybe(sink, "Socket.kind", kind);
        }
    }
    unreads(sink, "Item.unread", u);
}

fn named(
    sink: &mut impl Sink,
    id_field: &'static str,
    name_field: &'static str,
    n: &Option<Named>,
) {
    if let Some(Named { id, name }) = n {
        owned(sink, id_field, id);
        maybe(sink, name_field, name);
    }
}

fn place(sink: &mut impl Sink, p: &Place) {
    let Place {
        realm,
        league,
        kind,
        id,
        name,
        tab_type,
        parent,
        container,
        socketed_in,
        cell: _,
        fetched_at: _,
        fetched_at_age,
        public: _,
        remove_only: _,
    } = p;
    owned(sink, "Place.realm", realm);
    maybe(sink, "Place.league", league);
    owned(sink, "Place.kind", kind);
    owned(sink, "Place.id", id);
    maybe(sink, "Place.name", name);
    maybe(sink, "Place.tab_type", tab_type);
    named(sink, "Place.parent.id", "Place.parent.name", parent);
    maybe(sink, "Place.container", container);
    named(
        sink,
        "Place.socketed_in.id",
        "Place.socketed_in.name",
        socketed_in,
    );
    maybe(sink, "Place.fetched_at_age", fetched_at_age);
}

fn classed(sink: &mut impl Sink, c: &Classed) {
    match c {
        Classed::Is(name) => owned(sink, "Classed.names[]", name),
        Classed::All(names) | Classed::FrameUnread { candidates: names } => {
            strings(sink, "Classed.names", "Classed.names[]", names)
        }
        Classed::Among { candidates, why } => {
            strings(sink, "Classed.names", "Classed.names[]", candidates);
            unread(sink, why);
        }
        Classed::Open(why) => unread(sink, why),
        Classed::BaseUnread => {}
        Classed::BestiaryUnread {
            candidates,
            otherwise,
        } => {
            strings(sink, "Classed.names", "Classed.names[]", candidates);
            sink.heap("Classed.otherwise", size_of::<Classed>());
            classed(sink, otherwise);
        }
    }
}

fn category(sink: &mut impl Sink, c: &Category) {
    // its list's capacity and its colour's reason are the crate's own
    // (the doc): the list is counted at its length
    let listed = c.listed();
    if !listed.is_empty() {
        sink.heap("Category.listed", size_of_val(listed));
    }
    for word in listed {
        sink.word("Category.listed", word);
    }
}

fn priced(sink: &mut impl Sink, p: &Priced) {
    match p {
        Priced::Is(price) => {
            sink.heap("Priced.price", size_of::<PriceOf>());
            let PriceOf {
                kind,
                amount,
                amount_unread,
                lot,
                lot_unread,
                currency,
                text,
                side: _,
                from,
                why,
                ..
            } = price.as_ref();
            owned(sink, "PriceOf.kind", kind);
            if let Some(a) = amount {
                sink.number("PriceOf.amount", *a);
            }
            if let Some(l) = lot {
                sink.number("PriceOf.lot", *l as f64);
            }
            amount_unread.iter().for_each(|u| unread(sink, u));
            lot_unread.iter().for_each(|u| unread(sink, u));
            owned(sink, "PriceOf.currency", currency);
            owned(sink, "PriceOf.text", text);
            maybe(sink, "PriceOf.from", from);
            owned(sink, "PriceOf.why", why);
        }
        Priced::None { kind, why } => {
            owned(sink, "Priced.none.kind", kind);
            owned(sink, "Priced.none.why", why);
        }
        Priced::Open(why) => unread(sink, why),
    }
}

/// Every allocation, text and number of one held item, its `Arc`'s
/// allocation first.
fn held(sink: &mut impl Sink, h: &Held) {
    sink.heap("Arc<Held>", size_of::<Held>() + 2 * size_of::<usize>());
    let Held {
        item: i,
        place: p,
        class,
        category: c,
        price,
        site,
        ..
    } = h;
    item(sink, i);
    place(sink, p);
    classed(sink, class);
    category(sink, c);
    priced(sink, price);
    match site {
        Sited::Open(why) => unread(sink, why),
        Sited::Search | Sited::None | Sited::Removed => {}
    }
    // the raw note beside the item, which the crate keeps to itself (the doc)
    if let Some(note) = &i.note {
        sink.string("Held.note", note, note.len());
    }
}

/// The item's kind: its frame crossed with its tab's type.
fn kind_of(h: &Held) -> String {
    let frame = h.item.frame.as_deref().unwrap_or("none");
    let tab = match h.place.kind.as_str() {
        "character" => "character",
        _ => h.place.tab_type.as_deref().unwrap_or("none"),
    };
    format!("{frame}/{tab}")
}

// ---- the walk -----------------------------------------------------------------------------------

#[derive(Debug, Default, Clone, Copy)]
struct Bytes {
    allocations: u64,
    bytes: u64,
    rounded: u64,
}

impl Bytes {
    fn add(&mut self, bytes: usize) {
        self.allocations += 1;
        self.bytes += bytes as u64;
        self.rounded += rounded(bytes) as u64;
    }

    fn with(&mut self, other: Bytes) {
        self.allocations += other.allocations;
        self.bytes += other.bytes;
        self.rounded += other.rounded;
    }

    fn json(self) -> Value {
        json!({ "allocations": self.allocations, "bytes": self.bytes, "rounded": self.rounded })
    }
}

/// The table, and what each field and each kind's groups hold.
struct Walk {
    groups: HashMap<&'static str, Group>,
    fields: HashMap<&'static str, Bytes>,
    kinds: BTreeMap<String, (u64, BTreeMap<Group, Bytes>)>,
    kind: String,
    unknown: Option<&'static str>,
}

impl Walk {
    fn new(table: &[(&'static str, Group)]) -> Walk {
        Walk {
            groups: table.iter().copied().collect(),
            fields: HashMap::new(),
            kinds: BTreeMap::new(),
            kind: String::new(),
            unknown: None,
        }
    }

    fn of(&mut self, h: &Held) {
        self.kind = kind_of(h);
        self.kinds.entry(self.kind.clone()).or_default().0 += 1;
        held(self, h);
    }
}

impl Sink for Walk {
    fn heap(&mut self, field: &'static str, bytes: usize) {
        let Some(group) = self.groups.get(field).copied() else {
            self.unknown.get_or_insert(field);
            return;
        };
        self.fields.entry(field).or_default().add(bytes);
        let kind = self.kinds.entry(self.kind.clone()).or_default();
        kind.1.entry(group).or_default().add(bytes);
    }
}

/// The corpus's own vector of `Arc`s, at its length.
fn corpus_items(walk: &mut Walk, corpus: &Corpus) {
    let bytes = size_of_val(corpus.items());
    if bytes > 0 {
        walk.fields.entry("Corpus.items").or_default().add(bytes);
    }
}

fn sizes() -> Value {
    json!({
        "Held": size_of::<Held>(), "Item": size_of::<Item>(), "Facts": size_of::<Facts>(),
        "Place": size_of::<Place>(), "Line": size_of::<Line>(), "Row": size_of::<Row>(),
        "Property": size_of::<Property>(), "Piece": size_of::<Piece>(), "Socket": size_of::<Socket>(),
        "Unread": size_of::<Unread>(), "Classed": size_of::<Classed>(), "Category": size_of::<Category>(),
        "Priced": size_of::<Priced>(), "PriceOf": size_of::<PriceOf>(), "String": size_of::<String>(),
    })
}

fn walked(corpus: &Corpus, table: &[(&'static str, Group)]) -> Result<Walk, Failed> {
    let mut walk = Walk::new(table);
    for h in corpus.items() {
        walk.of(h);
    }
    corpus_items(&mut walk, corpus);
    if let Some(field) = walk.unknown {
        return Err(format!("the walk met {field}, which the doc's table has no row for").into());
    }
    Ok(walk)
}

fn walk_lines(corpus: &Corpus, table: &[(&'static str, Group)]) -> Result<(), Failed> {
    let walk = walked(corpus, table)?;
    let items = corpus.items().len();
    out(json!({ "walk": "sizes", "items": items, "sizes": sizes() }));
    let mut groups: BTreeMap<Group, Bytes> = BTreeMap::new();
    for (field, group) in table {
        let b = walk.fields.get(field).copied().unwrap_or_default();
        groups.entry(*group).or_default().with(b);
        out(json!({ "walk": "field", "field": field, "group": group.word(), "bytes": b.json() }));
    }
    let mut total = Bytes::default();
    for (group, b) in &groups {
        total.with(*b);
        out(
            json!({ "walk": "group", "group": group.word(), "bytes": b.json(),
                    "per_item": b.bytes as f64 / items.max(1) as f64 }),
        );
    }
    for (kind, (n, by)) in &walk.kinds {
        let mut all = Bytes::default();
        by.values().for_each(|b| all.with(*b));
        let by: serde_json::Map<String, Value> = by
            .iter()
            .map(|(g, b)| (g.word().to_string(), json!(b.bytes)))
            .collect();
        out(
            json!({ "walk": "kind", "kind": kind, "items": n, "bytes": all.json(),
                    "per_item": all.bytes as f64 / *n as f64, "groups": by }),
        );
    }
    out(json!({
        "walk": "total", "items": items, "bytes": total.json(),
        "per_item": total.bytes as f64 / items.max(1) as f64,
        "unreached": ["the corpus's own maps and `made`", "a Category's colour reason",
                      "a Category's list past its length", "a Held's raw note past Item.note's length",
                      "a BTreeMap's nodes past one leaf each eleven entries"],
    }));
    Ok(())
}

// ---- the vocabulary -----------------------------------------------------------------------------

/// What one field or one group holds: how many texts or numbers, their
/// bytes as written, and the distinct ones.
#[derive(Default)]
struct Vocab {
    occurrences: u64,
    text_occurrences: u64,
    bytes: u64,
    texts: HashSet<Box<str>>,
    numbers: HashSet<u64>,
}

impl Vocab {
    fn text(&mut self, text: &str) {
        self.occurrences += 1;
        self.text_occurrences += 1;
        self.bytes += text.len() as u64;
        if !self.texts.contains(text) {
            self.texts.insert(text.into());
        }
    }

    fn number(&mut self, n: f64) {
        self.occurrences += 1;
        self.numbers.insert(n.to_bits());
    }

    fn distinct(&self) -> usize {
        self.texts.len() + self.numbers.len()
    }

    fn distinct_bytes(&self) -> u64 {
        self.texts.iter().map(|t| t.len() as u64).sum()
    }

    fn json(&self) -> Value {
        json!({ "occurrences": self.occurrences, "bytes": self.bytes, "distinct": self.distinct(),
                "distinct_bytes": self.distinct_bytes() })
    }
}

/// Every text and number by field and by group, and one pool of every
/// text.
struct Census {
    groups: HashMap<&'static str, Group>,
    fields: BTreeMap<&'static str, Vocab>,
    by_group: BTreeMap<Group, Vocab>,
    pool: Vocab,
    unknown: Option<&'static str>,
}

impl Census {
    fn new(table: &[(&'static str, Group)]) -> Census {
        Census {
            groups: table.iter().copied().collect(),
            fields: BTreeMap::new(),
            by_group: BTreeMap::new(),
            pool: Vocab::default(),
            unknown: None,
        }
    }

    /// The field's group, as the walk's: a field with no row is noted,
    /// and the census refused once it is taken.
    fn group(&mut self, field: &'static str) -> Group {
        self.groups.get(field).copied().unwrap_or_else(|| {
            self.unknown.get_or_insert(field);
            Group::Inline
        })
    }

    fn taken(self) -> Result<Census, Failed> {
        match self.unknown {
            Some(field) => {
                Err(format!("the census met {field}, which the doc's table has no row for").into())
            }
            None => Ok(self),
        }
    }
}

impl Census {
    fn text(&mut self, field: &'static str, text: &str) {
        let group = self.group(field);
        self.fields.entry(field).or_default().text(text);
        self.by_group.entry(group).or_default().text(text);
        self.pool.text(text);
    }
}

impl Sink for Census {
    fn heap(&mut self, _field: &'static str, _bytes: usize) {}

    fn string(&mut self, field: &'static str, text: &str, _capacity: usize) {
        self.text(field, text);
    }

    fn word(&mut self, field: &'static str, word: &'static str) {
        self.text(field, word);
    }

    fn number(&mut self, field: &'static str, value: f64) {
        let group = self.group(field);
        self.fields.entry(field).or_default().number(value);
        self.by_group.entry(group).or_default().number(value);
    }
}

/// A seeded order of `n` indexes (splitmix64, Fisher–Yates).
fn shuffled(n: usize) -> Vec<usize> {
    let mut state = SEED;
    let mut next = || {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    };
    let mut order: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        let j = (next() % (i as u64 + 1)) as usize;
        order.swap(i, j);
    }
    order
}

fn vocab_lines(corpus: &Corpus, table: &[(&'static str, Group)]) -> Result<(), Failed> {
    let items = corpus.items();
    let mut census = Census::new(table);
    let mut curves: BTreeMap<Group, Vec<(usize, usize)>> = BTreeMap::new();
    let mut seen_at: Vec<usize> = SEEN.iter().copied().filter(|&s| s < items.len()).collect();
    seen_at.push(items.len());
    for (seen, at) in shuffled(items.len()).into_iter().enumerate() {
        held(&mut census, &items[at]);
        if seen_at.contains(&(seen + 1)) {
            for (group, v) in &census.by_group {
                curves
                    .entry(*group)
                    .or_default()
                    .push((seen + 1, v.distinct()));
            }
        }
    }
    let census = census.taken()?;
    out(json!({ "vocab": "items", "items": items.len(), "seed": SEED }));
    for (field, v) in &census.fields {
        let group = census.groups.get(field).map_or("none", |g| g.word());
        out(json!({ "vocab": "field", "field": field, "group": group, "of": v.json() }));
    }
    for (group, v) in &census.by_group {
        out(
            json!({ "vocab": "group", "group": group.word(), "of": v.json(),
                    "distinct_at": curves.get(group).cloned().unwrap_or_default() }),
        );
    }
    out(json!({ "vocab": "pool", "of": census.pool.json() }));
    Ok(())
}

// ---- the savings --------------------------------------------------------------------------------

/// A line's text is its template with its numbers put back in order.
fn restated(l: &Line) -> bool {
    let mut numbers = l.numbers.iter();
    let mut made = String::with_capacity(l.text.len());
    for c in l.template.chars() {
        if c != '#' {
            made.push(c);
            continue;
        }
        match numbers.next() {
            Some(Some(n)) if n.fract() == 0.0 && n.abs() < 1e15 => {
                made.push_str(&format!("{n:.0}"))
            }
            Some(Some(n)) => made.push_str(&n.to_string()),
            _ => return false,
        }
    }
    numbers.next().is_none() && made == l.text
}

/// One set of owned strings: how many, their allocations, and the
/// distinct texts.
#[derive(Default)]
struct Strings {
    occurrences: u64,
    heap: u64,
    texts: HashSet<Box<str>>,
}

impl Strings {
    fn add(&mut self, text: &str, capacity: usize) {
        self.occurrences += 1;
        self.heap += capacity as u64;
        if !self.texts.contains(text) {
            self.texts.insert(text.into());
        }
    }

    fn distinct_bytes(&self) -> u64 {
        self.texts.iter().map(|t| t.len() as u64).sum()
    }
}

/// One location field over one location's items: its first text, and
/// whether every item of the location holds that text.
struct Located {
    first: Box<str>,
    first_capacity: u64,
    same: bool,
    occurrences: u64,
    heap: u64,
}

/// What the savings are computed from: the very occurrences and bytes the
/// walk counts, from the same visit, each string with its own allocation.
struct Ledger {
    groups: HashMap<&'static str, Group>,
    /// Every byte the visit counts, by field: a string's allocation and
    /// every other's apart.
    string_heap: HashMap<&'static str, u64>,
    other_heap: HashMap<&'static str, u64>,
    by_group: BTreeMap<Group, Strings>,
    pool: Strings,
    words: u64,
    /// The location the item being visited lies at, and each location's
    /// items.
    location: usize,
    items_at: Vec<u64>,
    located: HashMap<(usize, &'static str), Located>,
    unknown: Option<&'static str>,
}

impl Ledger {
    fn group(&mut self, field: &'static str) -> Group {
        self.groups.get(field).copied().unwrap_or_else(|| {
            self.unknown.get_or_insert(field);
            Group::Inline
        })
    }
}

impl Sink for Ledger {
    fn heap(&mut self, field: &'static str, bytes: usize) {
        self.group(field);
        *self.other_heap.entry(field).or_default() += bytes as u64;
    }

    fn string(&mut self, field: &'static str, text: &str, capacity: usize) {
        let group = self.group(field);
        *self.string_heap.entry(field).or_default() += capacity as u64;
        self.by_group.entry(group).or_default().add(text, capacity);
        self.pool.add(text, capacity);
        if group == Group::Location {
            match self.located.entry((self.location, field)) {
                std::collections::hash_map::Entry::Vacant(e) => {
                    e.insert(Located {
                        first: text.into(),
                        first_capacity: capacity as u64,
                        same: true,
                        occurrences: 1,
                        heap: capacity as u64,
                    });
                }
                std::collections::hash_map::Entry::Occupied(mut e) => {
                    let l = e.get_mut();
                    l.same &= *l.first == *text;
                    l.occurrences += 1;
                    l.heap += capacity as u64;
                }
            }
        }
    }

    fn word(&mut self, field: &'static str, _word: &'static str) {
        self.group(field);
        self.words += 1;
    }
}

/// The ledger of every item, held to the walk: refused where a field is
/// both a string and another allocation, where a group's bytes are not
/// the walk's, or where the whole is not the walk's.
fn ledger(corpus: &Corpus, walk: &Walk, table: &[(&'static str, Group)]) -> Result<Ledger, Failed> {
    let mut l = Ledger {
        groups: table.iter().copied().collect(),
        string_heap: HashMap::new(),
        other_heap: HashMap::new(),
        by_group: BTreeMap::new(),
        pool: Strings::default(),
        words: 0,
        location: 0,
        items_at: Vec::new(),
        located: HashMap::new(),
        unknown: None,
    };
    let mut locations: HashMap<(&str, &str, Option<&str>), usize> = HashMap::new();
    for h in corpus.items() {
        let p = &h.place;
        let next = locations.len();
        l.location = *locations
            .entry((&p.kind, &p.id, p.league.as_deref()))
            .or_insert(next);
        if l.location == l.items_at.len() {
            l.items_at.push(0);
        }
        l.items_at[l.location] += 1;
        held(&mut l, h);
    }
    l.heap("Corpus.items", size_of_val(corpus.items()));
    if let Some(field) = l.unknown {
        return Err(format!("the ledger met {field}, which the doc's table has no row for").into());
    }
    if let Some(field) = l.string_heap.keys().find(|f| l.other_heap.contains_key(*f)) {
        return Err(format!(
            "{field} is both a string and another allocation, so no saving can take it whole"
        )
        .into());
    }
    for group in Group::ALL {
        let walked: u64 = table
            .iter()
            .filter(|(_, g)| *g == group)
            .filter_map(|(f, _)| walk.fields.get(f))
            .map(|b| b.bytes)
            .sum();
        let ledgered: u64 = table
            .iter()
            .filter(|(_, g)| *g == group)
            .map(|(f, _)| l.string_heap.get(f).unwrap_or(&0) + l.other_heap.get(f).unwrap_or(&0))
            .sum();
        if walked != ledgered {
            return Err(format!(
                "the savings' baseline of {} is {ledgered} bytes where the walk counts {walked}",
                group.word()
            )
            .into());
        }
    }
    Ok(l)
}

fn savings_lines(corpus: &Corpus, table: &[(&'static str, Group)]) -> Result<(), Failed> {
    let items = corpus.items();
    let n = items.len() as u64;
    let walk = walked(corpus, table)?;
    let l = ledger(corpus, &walk, table)?;
    let header = size_of::<String>() as u64;
    let walk_bytes: u64 = walk.fields.values().map(|b| b.bytes).sum();
    let strings_heap: u64 = l.string_heap.values().sum();
    let other_heap: u64 = l.other_heap.values().sum();
    if l.pool.heap != strings_heap || strings_heap + other_heap != walk_bytes {
        return Err(
            "the savings' strings and other allocations do not add up to the walk's bytes".into(),
        );
    }
    out(
        json!({ "savings": "reconciled", "items": n, "walk_bytes": walk_bytes,
                "strings_heap": strings_heap, "other_heap": other_heap,
                "string_occurrences": l.pool.occurrences, "static_words": l.words }),
    );
    // each saving: what it replaces, from the walk's own occurrences and
    // bytes (each string's allocation and its 24-byte header), and what
    // replaces it
    let saving = |name: &str, group: &str, heap: u64, occurrences: u64, after: u64, more: Value| {
        let baseline = heap + header * occurrences;
        let mut line = json!({ "savings": name, "group": group,
                               "baseline": { "heap": heap, "headers": header * occurrences,
                                             "occurrences": occurrences, "bytes": baseline },
                               "after": after, "saved": baseline as i64 - after as i64 });
        if let (Value::Object(line), Value::Object(more)) = (&mut line, more) {
            line.extend(more);
        }
        out(line);
    };

    // interned: each group's owned strings, and one pool of them all; the
    // static words a category points at are interned already
    for (group, v) in &l.by_group {
        saving(
            "interned",
            group.word(),
            v.heap,
            v.occurrences,
            v.distinct_bytes() + 4 * v.occurrences,
            json!({ "distinct": v.texts.len(), "distinct_bytes": v.distinct_bytes() }),
        );
    }
    let pool = &l.pool;
    saving(
        "interned",
        "pool",
        pool.heap,
        pool.occurrences,
        pool.distinct_bytes() + 4 * pool.occurrences,
        json!({ "distinct": pool.texts.len(), "distinct_bytes": pool.distinct_bytes() }),
    );

    // restating text dropped, and the lines whose text is exactly their
    // template with their numbers put back
    let (mut lines, mut exact, mut exact_bytes) = (0u64, 0u64, 0u64);
    for h in items {
        for line in &h.item.lines {
            lines += 1;
            if restated(line) {
                exact += 1;
                exact_bytes += line.text.capacity() as u64;
            }
        }
    }
    let restates = l.by_group.get(&Group::Restates);
    saving(
        "dropped",
        "restates",
        restates.map_or(0, |v| v.heap),
        restates.map_or(0, |v| v.occurrences),
        0,
        json!({ "lines": lines, "lines_restated_exactly": exact, "their_text_heap": exact_bytes,
                   "share": exact as f64 / lines.max(1) as f64 }),
    );

    // a location's fields once a location: only a field every item of the
    // location holds alike is kept once; any other stays with each item
    let (mut once, mut varying, mut constant_fields, mut varying_fields) = (0u64, 0u64, 0u64, 0u64);
    for ((location, _), field) in &l.located {
        if field.same && field.occurrences == l.items_at[*location] {
            once += field.first_capacity + header;
            constant_fields += 1;
        } else {
            varying += field.heap + header * field.occurrences;
            varying_fields += 1;
        }
    }
    let location = l.by_group.get(&Group::Location);
    saving(
        "once a location",
        "location",
        location.map_or(0, |v| v.heap),
        location.map_or(0, |v| v.occurrences),
        once + varying + 8 * n,
        json!({ "locations": l.items_at.len(), "once": once, "varying": varying, "pointers": 8 * n,
                   "fields_alike": constant_fields, "fields_varying": varying_fields }),
    );

    // a closed word as a byte: its strings and the category's pointers to
    // static words
    let closed = l.by_group.get(&Group::Closed);
    let pointers = l.other_heap.get("Category.listed").copied().unwrap_or(0);
    let (heap, occurrences) = closed.map_or((0, 0), |v| (v.heap, v.occurrences));
    saving(
        "a byte",
        "closed",
        heap + pointers,
        occurrences,
        occurrences + l.words,
        json!({ "static_words": l.words, "their_pointers": pointers }),
    );

    // the kept form
    let mut kept_bytes = 0u64;
    let mut by_kind: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    for h in items {
        let bytes = kept::encode(&[Kept::of(h)]).len() as u64 - 1;
        kept_bytes += bytes;
        let k = by_kind.entry(kind_of(h)).or_default();
        k.0 += 1;
        k.1 += bytes;
    }
    out(
        json!({ "savings": "kept", "bytes": kept_bytes, "per_item": kept_bytes as f64 / n.max(1) as f64 }),
    );
    for (kind, (count, bytes)) in by_kind {
        out(
            json!({ "savings": "kept", "kind": kind, "items": count, "bytes": bytes,
                    "per_item": bytes as f64 / count as f64 }),
        );
    }
    Ok(())
}

// ---- the asks -----------------------------------------------------------------------------------

/// `tools/ask-times.py`'s eight asks, as the request `acq --json search
/// --realm pc --limit 10` sends for each one's words, then `named`, the
/// module doc's ninth.
fn asks() -> Vec<(&'static str, Value)> {
    let rows =
        |text: &str| json!({ "query": { "text": text }, "view": { "rows": { "limit": 10 } } });
    vec![
        ("empty", rows("")),
        ("line", rows(&format!("{LIFE}>=90"))),
        ("total", rows("pseudo.total_ele_res>=80")),
        ("facts", rows("rarity=rare ilvl>=84")),
        ("pattern", rows("text~\"explo(de|sion)s?\"")),
        (
            "counted",
            json!({ "query": { "text": "" }, "view": { "counts": { "keys": ["class"] } } }),
        ),
        ("priced", rows("has:priced")),
        (
            "sorted",
            json!({ "query": { "text": format!("{LIFE}>=90") },
                    "view": { "rows": { "limit": 10, "sort": format!("line({LIFE}).arg1"), "desc": true } } }),
        ),
        (
            "named",
            json!({ "query": { "text": "" }, "view": { "rows": { "limit": 10, "sort": "name" } } }),
        ),
    ]
}

fn request(
    ask: &Value,
    places: Option<&[Value]>,
    membership: Membership,
) -> Result<Request, Failed> {
    let mut r = ask.clone();
    r["scope"] = json!({ "realm": "pc", "membership": membership.as_str() });
    if let Some(places) = places {
        r["scope"]["places"] = json!(places);
    }
    Ok(serde_json::from_value(r)?)
}

fn chosen(name: &str) -> Result<Vec<(&'static str, Value)>, Failed> {
    let all = asks();
    if name == "all" {
        return Ok(all);
    }
    let one: Vec<_> = all.into_iter().filter(|(n, _)| *n == name).collect();
    if one.is_empty() {
        let names: Vec<_> = asks().into_iter().map(|(n, _)| n).collect();
        return Err(format!(
            "no ask is named {name}: name one of {} or all",
            names.join(", ")
        )
        .into());
    }
    Ok(one)
}

fn ms_since(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

/// The median and the range of `times`.
fn spread(mut times: Vec<f64>) -> Value {
    times.sort_by(f64::total_cmp);
    let n = times.len();
    let median = if n % 2 == 1 {
        times[n / 2]
    } else {
        (times[n / 2 - 1] + times[n / 2]) / 2.0
    };
    json!({ "median": median, "min": times[0], "max": times[n - 1], "runs": n })
}

/// `runs` timed answers after one untimed, each on `workers` or by the
/// crate's rule: their spread and the count matched, the same each time.
fn timed(
    corpus: &Corpus,
    r: &Request,
    workers: Option<usize>,
    runs: usize,
) -> Result<(Value, usize), Failed> {
    let answer = |r: &Request| -> Result<usize, Failed> {
        Ok(match workers {
            Some(w) => {
                answer_on(corpus, r, w, acquisition_store::now())?
                    .total
                    .matched
            }
            None => acquisition_search::answer(corpus, r)?.total.matched,
        })
    };
    let matched = answer(r)?;
    let mut times = Vec::with_capacity(runs);
    for _ in 0..runs {
        let t = Instant::now();
        if answer(r)? != matched {
            return Err("two answers of one ask matched different counts".into());
        }
        times.push(ms_since(t));
    }
    Ok((spread(times), matched))
}

/// The places of a scope of at least `size` items: the first locations
/// in the corpus's order until their items reach it, each as a scope
/// names one; none where the size is the corpus whole. Beside them the
/// items the scope holds, as the answer counts them, never the count
/// asked for: a location is taken whole.
fn scope_of(corpus: &Corpus, size: usize) -> Result<(Option<Vec<Value>>, usize), Failed> {
    let items = corpus.items();
    if size >= items.len() {
        return Ok((None, items.len()));
    }
    let places = places_holding(items.iter().take(size));
    let every = request(
        &json!({ "view": { "rows": { "limit": 0 } } }),
        Some(&places),
        Membership::Live,
    )?;
    let held = acquisition_search::answer(corpus, &every)?.total.matched;
    Ok((Some(places), held))
}

/// The location of each of `items`, each once in the order first met, as
/// a scope names it.
fn places_holding<'a>(items: impl IntoIterator<Item = &'a Arc<Held>>) -> Vec<Value> {
    let mut places: Vec<Value> = Vec::new();
    let mut seen: HashSet<(&str, &str, Option<&str>)> = HashSet::new();
    for h in items {
        let p = &h.place;
        if seen.insert((&p.kind, &p.id, p.league.as_deref())) {
            let mut place = json!({ "kind": p.kind, "id": p.id });
            if let Some(league) = &p.league
                && p.kind == "stash"
            {
                place["league"] = json!(league);
            }
            places.push(place);
        }
    }
    places
}

// ---- opening and the checkpoints ----------------------------------------------------------------

fn out(line: Value) {
    let mut stdout = std::io::stdout().lock();
    // a closed pipe ends the run where the next line is written
    let _ = writeln!(stdout, "{line}");
    let _ = stdout.flush();
}

/// A checkpoint: its line, then under `--hold` a line read from stdin.
fn checkpoint(hold: bool, name: &str, mut more: Value) {
    more["checkpoint"] = json!(name);
    more["pid"] = json!(std::process::id());
    out(more);
    if hold {
        let mut line = String::new();
        let _ = std::io::stdin().lock().read_line(&mut line);
    }
}

/// The account's facts path and its intent, as `ask-split.rs` finds them.
fn opened(dir: &str) -> Result<(std::path::PathBuf, Annotations), Failed> {
    let mock = std::path::Path::new(dir).join("mock");
    let index = Index::load(&mock)?;
    let [account] = index.entries() else {
        return Err(format!("{} does not hold one account", mock.display()).into());
    };
    let uuid = account.uuid.as_deref().ok_or("the account has no uuid")?;
    let intent = match std::fs::symlink_metadata(annotations_path(&mock, uuid)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Annotations::open_memory_for(uuid)?,
        _ => Annotations::open_read_only_for(&mock, uuid)?,
    };
    Ok((account.facts_path(&mock), intent))
}

/// The `ids` checkpoint, after one `Corpus::held` of the corpus's first
/// item, which makes its index of ids where the load did not; then the
/// `shown` checkpoint, after one `Corpus::shown` of it, which adds what
/// showing an item first makes (the category tables), so neither is
/// counted as the other.
fn indexed(corpus: &Corpus, hold: bool) -> Result<(), Failed> {
    let first = corpus.items().first().map(|h| h.item.facts.id.clone());
    let t = Instant::now();
    let found = first.as_deref().is_some_and(|id| corpus.held(id).is_some());
    let items = corpus.items().len();
    checkpoint(
        hold,
        "ids",
        json!({ "ms": ms_since(t), "found": found, "items": items }),
    );
    let t = Instant::now();
    let shown = match first.as_deref() {
        Some(id) => corpus.shown(id, acquisition_store::now())?.is_some(),
        None => false,
    };
    checkpoint(
        hold,
        "shown",
        json!({ "ms": ms_since(t), "found": shown, "items": items }),
    );
    Ok(())
}

/// The ids a live read of pc leaves out, as the store's rows give them:
/// what the corpus keeps in its map of what left, counted by kind with
/// their bytes. Read after the checkpoints, so it is in none.
fn gone(store: &Store) -> Result<Value, Failed> {
    let mut kinds: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut distinct: HashSet<String> = HashSet::new();
    store.read_corpus(RealmScope::One("pc"), |header, _| {
        for g in &header.gone {
            let kind = kinds.entry(g.kind.clone()).or_default();
            kind.0 += 1;
            kind.1 += g.id.len();
            distinct.insert(g.id.clone());
        }
        Ok(())
    })?;
    let by_kind: BTreeMap<_, _> = kinds
        .into_iter()
        .map(|(k, (n, bytes))| (k, json!({ "ids": n, "id_bytes": bytes })))
        .collect();
    Ok(json!({ "gone": by_kind, "distinct": distinct.len() }))
}

fn loaded(
    store: &Store,
    intent: &Annotations,
    decode: Option<usize>,
) -> Result<(Corpus, Value), Failed> {
    let realm = Realm::parse("pc")?;
    let mut split = Split::default();
    let t = Instant::now();
    let corpus = match decode {
        Some(w) => {
            Corpus::load_split_with(store, intent, Some(&realm), Membership::Live, w, &mut split)?
        }
        None => Corpus::load_split(store, intent, Some(&realm), Membership::Live, &mut split)?,
    };
    let line = json!({ "items": corpus.items().len(), "load_ms": ms_since(t), "rows_read": split.rows_read,
                       "locations_derived": split.locations_derived, "holdings_asked": split.holdings_asked,
                       "decode_workers": split.workers });
    Ok((corpus, line))
}

struct Options {
    hold: bool,
    decode: Option<usize>,
    workers: Option<usize>,
    ask: String,
    scopes: Vec<usize>,
    runs: usize,
    loads: usize,
    landings: usize,
    responses: Option<String>,
    answering: bool,
}

fn options(mut args: impl Iterator<Item = String>) -> Result<Options, Failed> {
    let mut o = Options {
        hold: false,
        decode: None,
        workers: None,
        ask: "empty".into(),
        scopes: vec![4_000, 8_000, 22_000, 44_000, 113_000, 1_000_000],
        runs: 11,
        loads: 40,
        landings: 200,
        responses: None,
        answering: false,
    };
    let count = |v: Option<String>, flag: &str| -> Result<usize, Failed> {
        v.and_then(|v| v.parse().ok())
            .filter(|&n: &usize| n > 0)
            .ok_or_else(|| format!("{flag} takes a count above zero").into())
    };
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--hold" => o.hold = true,
            "--answering" => o.answering = true,
            "--decode" => o.decode = Some(count(args.next(), "--decode")?),
            "--workers" => o.workers = Some(count(args.next(), "--workers")?),
            "--runs" => o.runs = count(args.next(), "--runs")?,
            "--loads" => o.loads = count(args.next(), "--loads")?,
            "--landings" => o.landings = count(args.next(), "--landings")?,
            "--ask" => o.ask = args.next().ok_or("--ask takes an ask's name or all")?,
            "--responses" => o.responses = Some(args.next().ok_or("--responses takes a file")?),
            "--scopes" => {
                let list = args
                    .next()
                    .ok_or("--scopes takes counts, comma-separated")?;
                o.scopes = list
                    .split(',')
                    .map(|n| count(Some(n.to_string()), "--scopes"))
                    .collect::<Result<_, _>>()?;
            }
            other => return Err(format!("{other} is no option; the module doc lists them").into()),
        }
    }
    Ok(o)
}

// ---- the modes ----------------------------------------------------------------------------------

fn main() -> Result<(), Failed> {
    let usage = "usage: corpus-bytes <open|load|ask|walk|vocab|savings|warm|sweep|reload|landing> <store-dir> [options]";
    let mut args = std::env::args().skip(1);
    let (Some(mode), Some(dir)) = (args.next(), args.next()) else {
        return Err(usage.into());
    };
    let o = options(args)?;
    let table = table()?;
    let (path, intent) = opened(&dir)?;
    if mode == "landing" {
        return landing(&o, &path, &intent);
    }
    let store = Store::open_read_only(&path)?;
    checkpoint(o.hold, "open", json!({}));
    match mode.as_str() {
        "open" => {}
        "load" | "ask" | "walk" | "vocab" | "savings" | "sweep" => {
            let (corpus, line) = loaded(&store, &intent, o.decode)?;
            checkpoint(o.hold, "load", line);
            indexed(&corpus, o.hold)?;
            out(gone(&store)?);
            match mode.as_str() {
                "ask" => {
                    for (name, ask) in chosen(&o.ask)? {
                        let r = request(&ask, None, Membership::Live)?;
                        let t = Instant::now();
                        let matched = match o.workers {
                            Some(w) => {
                                answer_on(&corpus, &r, w, acquisition_store::now())?
                                    .total
                                    .matched
                            }
                            None => acquisition_search::answer(&corpus, &r)?.total.matched,
                        };
                        let line = json!({ "ask": name, "ms": ms_since(t), "matched": matched,
                                           "workers": o.workers });
                        checkpoint(o.hold, &format!("ask:{name}"), line);
                    }
                }
                "walk" => walk_lines(&corpus, &table)?,
                "vocab" => vocab_lines(&corpus, &table)?,
                "savings" => savings_lines(&corpus, &table)?,
                "sweep" => sweep(&corpus, &o)?,
                _ => {}
            }
        }
        "warm" => warm(&store, &intent, &o)?,
        "reload" => reload(&store, &intent, &o)?,
        _ => return Err(usage.into()),
    }
    Ok(())
}

fn live() -> Result<Request, Failed> {
    request(&json!({}), None, Membership::Live)
}

fn warm(store: &Store, intent: &Annotations, o: &Options) -> Result<(), Failed> {
    let holder = Holder::new();
    let live = live()?;
    let t = Instant::now();
    let corpus = holder.corpus(&live, store, intent)?;
    checkpoint(
        o.hold,
        "load",
        json!({ "items": corpus.items().len(), "load_ms": ms_since(t) }),
    );
    let mut priced = None;
    for (name, ask) in asks() {
        let r = request(&ask, None, Membership::Live)?;
        let (times, matched) = timed(&corpus, &r, None, o.runs)?;
        out(json!({ "warm": name, "matched": matched, "ms": times }));
        if name == "priced" {
            priced = Some((ask, matched));
        }
    }
    let (priced, unscoped) = priced.ok_or("the nine asks hold no `priced`")?;
    // a scope that names places (C204): every location that holds an
    // item, whose answer is the unscoped one's, then the first item's
    // location alone
    let every = places_holding(corpus.items());
    let one = places_holding(corpus.items().first());
    for (name, places) in [("scoped", every), ("one", one)] {
        let r = request(&priced, Some(&places), Membership::Live)?;
        let (times, matched) = timed(&corpus, &r, None, o.runs)?;
        if name == "scoped" && matched != unscoped {
            return Err(format!(
                "`priced` over every location that holds an item matched {matched}, and over the corpus {unscoped}"
            )
            .into());
        }
        out(json!({ "warm": name, "matched": matched, "places": places.len(), "ms": times }));
    }
    let mut times = Vec::with_capacity(o.runs);
    holder.corpus(&live, store, intent)?;
    for _ in 0..o.runs {
        let t = Instant::now();
        let again = holder.corpus(&live, store, intent)?;
        times.push(ms_since(t));
        if !Arc::ptr_eq(&again, &corpus) {
            return Err("the holder's check loaded again over a store that did not move".into());
        }
    }
    out(json!({ "warm": "check", "ms": spread(times) }));
    Ok(())
}

fn sweep(corpus: &Corpus, o: &Options) -> Result<(), Failed> {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut counts = vec![1, 2, 4, 8, cores];
    counts.sort_unstable();
    counts.dedup();
    let total = corpus.items().len();
    let mut sizes: Vec<usize> = o.scopes.iter().copied().filter(|&s| s < total).collect();
    sizes.push(total);
    for size in sizes {
        let (places, held) = scope_of(corpus, size)?;
        for (name, ask) in asks() {
            let r = request(&ask, places.as_deref(), Membership::Live)?;
            let mut matched = None;
            for &w in &counts {
                let (times, m) = timed(corpus, &r, Some(w), o.runs)?;
                if *matched.get_or_insert(m) != m {
                    return Err(format!(
                        "{name} over {held} items matched differently on {w} workers"
                    )
                    .into());
                }
                out(json!({ "sweep": name, "asked": size, "items": held,
                            "places": places.as_ref().map_or(0, Vec::len),
                            "workers": w, "matched": m, "ms": times }));
            }
        }
    }
    Ok(())
}

fn reload(store: &Store, intent: &Annotations, o: &Options) -> Result<(), Failed> {
    let holder = Holder::new();
    for n in 0..o.loads {
        let membership = if n % 2 == 0 {
            Membership::Live
        } else {
            Membership::All
        };
        let r = request(&json!({}), None, membership)?;
        let t = Instant::now();
        let items = holder.corpus(&r, store, intent)?.items().len();
        let line = json!({ "load": n + 1, "membership": membership.as_str(), "items": items,
                           "ms": ms_since(t) });
        checkpoint(o.hold, "reload", line);
    }
    Ok(())
}

/// The first tab of the responses that holds an item: where it is
/// recorded, the params it was written with, and its body, as
/// `responses-world` reads a line.
fn first_tab(responses: &str) -> Result<(Endpoint, Value, Value), Failed> {
    for line in std::io::BufReader::new(std::fs::File::open(responses)?).lines() {
        let mut response: Value = serde_json::from_str(&line?)?;
        let holds = response["body"]["stash"]["items"]
            .as_array()
            .is_some_and(|items| !items.is_empty());
        if response["kind"] != "stash" || !holds {
            continue;
        }
        let params = match response.get("params") {
            Some(params) => params.clone(),
            None => {
                let id = response["id"].as_str().ok_or("a stash line names no tab")?;
                json!({ "realm": "pc", "league": "Standard", "id": id })
            }
        };
        let endpoint =
            Endpoint::from_job("stash", &params).ok_or("a stash line's params name no tab")?;
        return Ok((endpoint, params, response["body"].take()));
    }
    Err("the responses hold no tab with an item".into())
}

/// The ids a tab's body puts in the corpus: each item and each gem
/// socketed in it, at any depth, as the store's ingest lifts them. A
/// granted skill is id-less and its host's, so it adds none; any other
/// id-less item the ingest refuses before a corpus is made.
fn ids(body: &Value) -> Result<HashSet<&str>, Failed> {
    fn tree<'a>(items: &'a [Value], ids: &mut HashSet<&'a str>) {
        for item in items {
            ids.extend(item["id"].as_str());
            if let Some(gems) = item["socketedItems"].as_array() {
                tree(gems, ids);
            }
        }
    }
    let items = body["stash"]["items"]
        .as_array()
        .ok_or("the tab's body lists no items")?;
    let mut ids = HashSet::new();
    tree(items, &mut ids);
    Ok(ids)
}

/// Tells the ask beside a landing to stop when dropped, so every way out
/// of the landing (its end, an error, a panic) ends the ask, and the
/// scope that joins it returns.
struct StopOnDrop<'a>(&'a std::sync::atomic::AtomicBool);

impl Drop for StopOnDrop<'_> {
    fn drop(&mut self) {
        self.0.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

fn landing(o: &Options, path: &std::path::Path, intent: &Annotations) -> Result<(), Failed> {
    let responses = o
        .responses
        .as_deref()
        .ok_or("landing takes --responses, the file the world was written from")?;
    let mut store = FactsWriter::open(path)?;
    checkpoint(o.hold, "open", json!({}));
    let (endpoint, params, whole) = first_tab(responses)?;
    let Endpoint::Stash {
        league, id, sub, ..
    } = &endpoint
    else {
        return Err("the first tab is no stash".into());
    };
    let (league, location) = (league.clone(), sub.clone().unwrap_or_else(|| id.clone()));
    let mut short = whole.clone();
    let items = short["stash"]["items"]
        .as_array_mut()
        .ok_or("the tab's body lists no items")?;
    if items.pop().is_none() {
        return Err("the tab holds no item to take away".into());
    }
    let holder = Holder::new();
    let live = live()?;
    let answering = request(&asks()[0].1, None, Membership::Live)?;
    let t = Instant::now();
    let first = holder.corpus(&live, &store, intent)?;
    let held = first.items().len();
    let in_the_tab = |h: &Held| {
        h.item.facts.location_id == location
            && h.item.facts.league.as_deref() == Some(league.as_str())
    };
    // what no landing touches, which each corpus after one holds beside the tab
    let outside = first.items().iter().filter(|h| !in_the_tab(h)).count();
    // the corpus an ask answers over through the next landing: none
    // without `--answering`, so a landing alone holds one corpus
    let mut prior = o.answering.then_some(first);
    checkpoint(
        o.hold,
        "load",
        json!({ "items": held, "load_ms": ms_since(t), "answering": o.answering }),
    );
    // an even count, so the last landing is the tab whole
    for n in 0..o.landings.div_ceil(2) * 2 {
        let body = if n % 2 == 0 { &short } else { &whole };
        let tab = ids(body)?;
        let expected = outside + tab.len();
        let stop = std::sync::atomic::AtomicBool::new(false);
        let landed = std::thread::scope(|scope| -> Result<Option<(Arc<Corpus>, usize)>, Failed> {
            let stopping = StopOnDrop(&stop);
            // an ask over the corpus held before the landing, begun before
            // the tab is recorded and answering again until the reading
            let asking = prior.as_deref().map(|prior| {
                let (began, begun) = std::sync::mpsc::channel();
                let (stop, answering) = (&stop, &answering);
                let asker = scope.spawn(move || -> Result<usize, String> {
                    let mut answered = 0;
                    let _ = began.send(());
                    while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                        acquisition_search::answer(prior, answering).map_err(|e| e.to_string())?;
                        answered += 1;
                    }
                    Ok(answered)
                });
                let _ = begun.recv();
                asker
            });
            store.record(&endpoint, &params, 200, body, acquisition_store::now())?;
            let t = Instant::now();
            let corpus = holder.corpus(&live, &store, intent)?;
            let ms = ms_since(t);
            let in_tab: HashSet<&str> = corpus
                .items()
                .iter()
                .filter(|h| in_the_tab(h))
                .map(|h| h.item.facts.id.as_str())
                .collect();
            if in_tab != tab || corpus.items().len() != expected {
                return Err(format!(
                    "landing {n} gave a corpus that does not hold the tab as recorded"
                )
                .into());
            }
            let line = json!({ "landing": n + 1, "items": expected, "ms": ms,
                               "answering": asking.is_some() });
            let Some(asking) = asking else {
                drop(corpus);
                checkpoint(o.hold, "landing", line);
                return Ok(None);
            };
            checkpoint(o.hold, "landing", line);
            drop(stopping);
            let answered = match asking.join() {
                Ok(Ok(answered)) => answered,
                Ok(Err(e)) => return Err(e.into()),
                Err(_) => return Err("the ask beside the landing panicked".into()),
            };
            Ok(Some((corpus, answered)))
        })?;
        if let Some((corpus, answered)) = landed {
            out(json!({ "landing": n + 1, "answered_beside": answered }));
            prior = Some(corpus);
        }
    }
    Ok(())
}
