//! Spike (throwaway): the kept form as one self-contained blob a location
//! (a page with a local table of the values it uses, each with its hash),
//! and a loader that makes corpus-wide tables from the blobs. Copies the
//! normal form of `spike-pages.rs`. Never in the gate.
//!
//! ```sh
//! spike-keptload write <store-dir> <out-file> [--x23 <out-file>]
//! spike-keptload load <file> --way serial|sharded --workers N [--verify <store-dir> [--x23]]
//! ```
#![allow(dead_code)]

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::hash::Hasher;
use std::io::{BufRead, Write};
use std::ops::Range;
use std::sync::Arc;
use std::time::Instant;

use acquisition_search::answer::Membership;
use acquisition_search::corpus::{Held, Named, Place};
use acquisition_search::derive::{Cell, Facts, Item, Line, Piece, Property, Row, Socket, Unread};
use acquisition_search::price::Sited;
use acquisition_search::{Category, Classed, Corpus, Priced, Realm};
use acquisition_store::{Annotations, Index as StoreIndex, Store, annotations_path};
use serde_json::{Value, json};

type Failed = Box<dyn std::error::Error>;

const NONE: u32 = u32::MAX;
const NO_NUM: u64 = 0x7FF4_0000_0000_0001;
const NO_I32: u32 = i32::MIN as u32;

// ---- hashing and the open-addressing index ------------------------------------------------------

struct Fnv(u64);
impl Fnv {
    fn new() -> Fnv {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
}
impl Hasher for Fnv {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 ^= u64::from(*b);
            self.0 = self.0.wrapping_mul(0x100_0000_01b3);
        }
    }
}
impl std::fmt::Write for Fnv {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        Hasher::write(self, s.as_bytes());
        Ok(())
    }
}
fn hash_bytes(b: &[u8]) -> u64 {
    let mut h = Fnv::new();
    h.write(b);
    // finalise: spread the low bits
    let x = h.0;
    x ^ (x >> 29)
}
fn hash_words(w: &[u32]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for x in w {
        h ^= u64::from(*x);
        h = h.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(23);
    }
    h ^ (h >> 31)
}

/// Ids by hash, open addressing, linear probing, at most half full.
#[derive(Clone)]
struct Index {
    slots: Vec<u32>,
    n: usize,
}
impl Index {
    fn new() -> Index {
        Index { slots: vec![NONE; 64], n: 0 }
    }
    fn find(&self, h: u64, eq: impl Fn(u32) -> bool) -> Option<u32> {
        let mask = self.slots.len() - 1;
        let mut at = (h as usize) & mask;
        loop {
            let id = self.slots[at];
            if id == NONE {
                return None;
            }
            if eq(id) {
                return Some(id);
            }
            at = (at + 1) & mask;
        }
    }
    fn insert(&mut self, h: u64, id: u32, rehash: impl Fn(u32) -> u64) {
        if (self.n + 1) * 2 > self.slots.len() {
            let mut grown = vec![NONE; self.slots.len() * 2];
            let mask = grown.len() - 1;
            for &old in &self.slots {
                if old != NONE {
                    let mut at = (rehash(old) as usize) & mask;
                    while grown[at] != NONE {
                        at = (at + 1) & mask;
                    }
                    grown[at] = old;
                }
            }
            self.slots = grown;
        }
        let mask = self.slots.len() - 1;
        let mut at = (h as usize) & mask;
        while self.slots[at] != NONE {
            at = (at + 1) & mask;
        }
        self.slots[at] = id;
        self.n += 1;
    }
    fn bytes(&self) -> usize {
        self.slots.len() * 4
    }
}

// ---- the string table and the record tables ----------------------------------------------------

#[derive(Clone)]
struct Strs {
    bytes: Vec<u8>,
    offs: Vec<u32>,
    /// The roles each string is used in (R_*): what a resolve reads.
    role: Vec<u8>,
    index: Index,
}
const R_HEADER: u8 = 1;
const R_ROW: u8 = 2;
const R_RARITY: u8 = 4;
const R_TEMPLATE: u8 = 8;
impl Strs {
    fn new() -> Strs {
        Strs { bytes: Vec::new(), offs: vec![0], role: Vec::new(), index: Index::new() }
    }
    fn intern_r(&mut self, text: &str, role: u8) -> u32 {
        let id = self.intern(text);
        self.role[id as usize] |= role;
        id
    }
    fn put_r(&mut self, text: Option<&str>, role: u8) -> u32 {
        text.map_or(NONE, |t| self.intern_r(t, role))
    }
    fn len(&self) -> usize {
        self.offs.len() - 1
    }
    fn raw(&self, s: u32) -> &[u8] {
        &self.bytes[self.offs[s as usize] as usize..self.offs[s as usize + 1] as usize]
    }
    fn get(&self, s: u32) -> &str {
        std::str::from_utf8(self.raw(s)).expect("utf8")
    }
    fn opt(&self, s: u32) -> Option<String> {
        (s != NONE).then(|| self.get(s).to_string())
    }
    fn intern(&mut self, text: &str) -> u32 {
        let h = hash_bytes(text.as_bytes());
        if let Some(id) = self.index.find(h, |id| self.raw(id) == text.as_bytes()) {
            return id;
        }
        let id = self.len() as u32;
        self.bytes.extend_from_slice(text.as_bytes());
        self.offs.push(self.bytes.len() as u32);
        self.role.push(0);
        let (bytes, offs) = (&self.bytes, &self.offs);
        self.index.insert(h, id, |id| {
            hash_bytes(&bytes[offs[id as usize] as usize..offs[id as usize + 1] as usize])
        });
        id
    }
    fn put(&mut self, text: Option<&str>) -> u32 {
        text.map_or(NONE, |t| self.intern(t))
    }
    fn bytes(&self) -> [usize; 3] {
        [self.bytes.len(), self.offs.len() * 4 + self.role.len(), self.index.bytes()]
    }
}

/// Distinct records of `u32` words: whole lines, whole properties, lists.
#[derive(Clone)]
struct Recs {
    words: Vec<u32>,
    offs: Vec<u32>,
    index: Index,
}
impl Recs {
    fn new() -> Recs {
        Recs { words: Vec::new(), offs: vec![0], index: Index::new() }
    }
    fn len(&self) -> usize {
        self.offs.len() - 1
    }
    fn get(&self, id: u32) -> &[u32] {
        &self.words[self.offs[id as usize] as usize..self.offs[id as usize + 1] as usize]
    }
    fn intern(&mut self, rec: &[u32]) -> u32 {
        let h = hash_words(rec);
        if let Some(id) = self.index.find(h, |id| self.get(id) == rec) {
            return id;
        }
        let id = self.len() as u32;
        self.words.extend_from_slice(rec);
        self.offs.push(self.words.len() as u32);
        let (words, offs) = (&self.words, &self.offs);
        self.index.insert(h, id, |id| {
            hash_words(&words[offs[id as usize] as usize..offs[id as usize + 1] as usize])
        });
        id
    }
    fn bytes(&self) -> [usize; 3] {
        [self.words.len() * 4, self.offs.len() * 4, self.index.bytes()]
    }
}

/// Distinct values of a crate type that cannot be built from outside it
/// (Category, a price) or that is rare: kept whole, deduplicated by the
/// hash of its Debug text and its own equality.
#[derive(Clone)]
struct Side<T> {
    items: Vec<T>,
    index: Index,
}
fn debug_hash<T: std::fmt::Debug>(t: &T) -> u64 {
    let mut h = Fnv::new();
    let _ = write!(h, "{t:?}");
    h.0 ^ (h.0 >> 29)
}
impl<T: std::fmt::Debug + PartialEq + Clone> Side<T> {
    fn new() -> Side<T> {
        Side { items: Vec::new(), index: Index::new() }
    }
    fn intern(&mut self, t: &T) -> u32 {
        let h = debug_hash(t);
        if let Some(id) = self.index.find(h, |id| self.items[id as usize] == *t) {
            return id;
        }
        let id = self.items.len() as u32;
        self.items.push(t.clone());
        let items = &self.items;
        self.index.insert(h, id, |id| debug_hash(&items[id as usize]));
        id
    }
    /// The Debug text's bytes, as a stand-in for the heap a value owns.
    fn text_bytes(&self) -> usize {
        self.items.iter().map(|t| format!("{t:?}").len()).sum()
    }
}

// ---- the fixed record ---------------------------------------------------------------------------

const W: usize = 40;
type Rec = [u32; W];
// field positions
const ID: usize = 0; // 8 words: 32 raw bytes, or a symbol in word 0 under B_ID_SYM
const NAME: usize = 8;
const TYPELINE: usize = 9;
const BASE: usize = 10;
const RARITY: usize = 11;
const FRAME: usize = 12;
const ICON: usize = 13;
const ITEM_LEVEL: usize = 14;
const REQUIRES: usize = 15;
const NOTE: usize = 16;
const DESCR: usize = 17;
const MONSTER: usize = 18;
const ILVL: usize = 19;
const STACK: usize = 20;
const REQLEVEL: usize = 21;
const UNID: usize = 22;
const CELLX: usize = 23;
const CELLY: usize = 24;
const FIRST: usize = 25; // 2 words
const LAST: usize = 27; // 2 words
const REMOVED: usize = 29; // 2 words
const CLASS: usize = 31;
const CATEGORY: usize = 32;
const PRICE: usize = 33;
const SITE: usize = 34;
const SOCKETS: usize = 35;
const FLAGS: usize = 36;
const TEXTS: usize = 37;
const VAR: usize = 38;
const BITS: usize = 39;

const B_ID_SYM: u32 = 1;
const B_FACTS_LOC: u32 = 2;
const B_SOCK: u32 = 4;
const B_SOCK_SYM: u32 = 8;
const B_PCONT_SAME: u32 = 16;
const B_PSOCK: u32 = 32;
const B_PCELL_NONE: u32 = 64;
const B_PCELL_ITEM: u32 = 128;
const B_PLACE_EXC: u32 = 256;
const B_AGES: u32 = 512;
const B_REMOVED: u32 = 1024;
const B_CELL: u32 = 2048;

struct Page {
    /// The place said once: its id in the place table, with no container,
    /// no socket and no cell.
    place: u32,
    recs: Box<[Rec]>,
    var: Box<[u32]>,
}

#[derive(Clone)]
struct Tables {
    strs: Strs,
    lines: Recs,
    props: Recs,
    lists: Recs,
    sockets: Recs,
    unread: Side<Unread>,
    places: Side<Place>,
    classes: Side<Classed>,
    categories: Side<Category>,
    prices: Side<Priced>,
    sites: Side<Sited>,
}

struct Norm {
    t: Tables,
    pages: Vec<Arc<Page>>,
}

fn i64_words(v: i64) -> [u32; 2] {
    [v as u64 as u32, ((v as u64) >> 32) as u32]
}
fn words_i64(w: &[u32]) -> i64 {
    (u64::from(w[0]) | (u64::from(w[1]) << 32)) as i64
}
fn opt_i32(v: Option<i64>) -> u32 {
    v.map_or(NO_I32, |v| v as i32 as u32)
}
fn i32_opt(w: u32) -> Option<i64> {
    (w != NO_I32).then_some(i64::from(w as i32))
}
fn num_words(v: Option<f64>) -> [u32; 2] {
    let b = v.map_or(NO_NUM, f64::to_bits);
    [b as u32, (b >> 32) as u32]
}
fn words_num(w: &[u32]) -> Option<f64> {
    let b = u64::from(w[0]) | (u64::from(w[1]) << 32);
    (b != NO_NUM).then_some(f64::from_bits(b))
}

/// 64 lower-case hex digits as 32 bytes.
fn hex_id(id: &str) -> Option<[u32; 8]> {
    let b = id.as_bytes();
    if b.len() != 64 || !b.iter().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c)) {
        return None;
    }
    let nib = |c: u8| if c.is_ascii_digit() { c - b'0' } else { c - b'a' + 10 };
    let mut out = [0u32; 8];
    for (i, w) in out.iter_mut().enumerate() {
        let mut x = 0u32;
        for j in 0..8 {
            x = (x << 4) | u32::from(nib(b[i * 8 + j]));
        }
        *w = x;
    }
    Some(out)
}
fn id_hex(w: &[u32]) -> String {
    let mut s = String::with_capacity(64);
    for x in &w[..8] {
        let _ = write!(s, "{x:08x}");
    }
    s
}

// ---- encoding -----------------------------------------------------------------------------------

fn line_words(s: &mut Strs, l: &Line, out: &mut Vec<u32>) {
    out.clear();
    out.push(s.intern(&l.source));
    out.push(s.intern_r(&l.template, R_TEMPLATE));
    out.push(s.intern_r(&l.text, R_ROW));
    out.push(u32::from(l.flags_unread));
    out.push(l.flags.len() as u32);
    for f in &l.flags {
        out.push(s.intern(f));
    }
    out.push(l.flags_unknown.len() as u32);
    for f in &l.flags_unknown {
        out.push(s.intern(f));
    }
    out.push(l.numbers.len() as u32);
    for n in &l.numbers {
        out.extend(num_words(*n));
    }
    out.push(l.rows.len() as u32);
    for r in &l.rows {
        out.push(s.intern_r(&r.template, R_TEMPLATE));
        out.push(r.first.map_or(NONE, |f| f as u32));
        out.push(r.numbers.len() as u32);
        for n in &r.numbers {
            out.extend(num_words(*n));
        }
    }
}

/// A line read back; also the shape the asks resolve over.
struct LineView<'a> {
    source: u32,
    template: u32,
    text: u32,
    w: &'a [u32],
}
fn line_view(w: &[u32]) -> LineView<'_> {
    LineView { source: w[0], template: w[1], text: w[2], w }
}
/// The first number of a line (arg1) and of each row: (template, first number).
fn line_first(w: &[u32]) -> (Option<Option<f64>>, Vec<(u32, Option<Option<f64>>)>) {
    let mut at = 3 + 1;
    let nf = w[at] as usize;
    at += 1 + nf;
    let nu = w[at] as usize;
    at += 1 + nu;
    let nn = w[at] as usize;
    let whole = (nn > 0).then(|| words_num(&w[at + 1..]));
    at += 1 + 2 * nn;
    let nr = w[at] as usize;
    at += 1;
    let mut rows = Vec::new();
    for _ in 0..nr {
        let t = w[at];
        let n = w[at + 2] as usize;
        rows.push((t, (n > 0).then(|| words_num(&w[at + 3..]))));
        at += 3 + 2 * n;
    }
    (whole, rows)
}
fn line_of(s: &Strs, w: &[u32]) -> Line {
    let mut at = 3;
    let flags_unread = w[at] != 0;
    at += 1;
    let nf = w[at] as usize;
    let flags = w[at + 1..at + 1 + nf].iter().map(|x| s.get(*x).to_string()).collect();
    at += 1 + nf;
    let nu = w[at] as usize;
    let flags_unknown = w[at + 1..at + 1 + nu].iter().map(|x| s.get(*x).to_string()).collect();
    at += 1 + nu;
    let nn = w[at] as usize;
    let numbers = (0..nn).map(|i| words_num(&w[at + 1 + 2 * i..])).collect();
    at += 1 + 2 * nn;
    let nr = w[at] as usize;
    at += 1;
    let mut rows = Vec::with_capacity(nr);
    for _ in 0..nr {
        let template = s.get(w[at]).to_string();
        let first = (w[at + 1] != NONE).then_some(w[at + 1] as usize);
        let n = w[at + 2] as usize;
        let numbers = (0..n).map(|i| words_num(&w[at + 3 + 2 * i..])).collect();
        at += 3 + 2 * n;
        rows.push(Row { template, numbers, first });
    }
    Line {
        source: s.get(w[0]).to_string(),
        flags,
        flags_unread,
        flags_unknown,
        template: s.get(w[1]).to_string(),
        numbers,
        text: s.get(w[2]).to_string(),
        rows,
    }
}

fn prop_words(s: &mut Strs, p: &Property, out: &mut Vec<u32>) {
    out.clear();
    out.push(s.intern(&p.array));
    out.push(s.intern(&p.name));
    out.push(s.intern_r(&p.text, R_ROW));
    out.push(u32::from(p.divided));
    out.push(p.values.len() as u32);
    for v in &p.values {
        out.push(s.intern(v));
    }
    out.push(p.pieces.len() as u32);
    for piece in &p.pieces {
        out.push(s.intern(&piece.text));
        out.push(piece.value.map_or(NONE, |v| v as u32));
    }
}
fn prop_of(s: &Strs, w: &[u32]) -> Property {
    let nv = w[4] as usize;
    let values = w[5..5 + nv].iter().map(|x| s.get(*x).to_string()).collect();
    let at = 5 + nv;
    let np = w[at] as usize;
    let pieces = (0..np)
        .map(|i| Piece {
            text: s.get(w[at + 1 + 2 * i]).to_string(),
            value: (w[at + 2 + 2 * i] != NONE).then_some(w[at + 2 + 2 * i] as usize),
        })
        .collect();
    Property {
        array: s.get(w[0]).to_string(),
        name: s.get(w[1]).to_string(),
        values,
        text: s.get(w[2]).to_string(),
        pieces,
        divided: w[3] != 0,
    }
}

fn sockets_words(s: &mut Strs, v: &[Socket], out: &mut Vec<u32>) {
    out.clear();
    for k in v {
        out.push(opt_i32(k.group));
        out.push(s.put(k.colour.as_deref()));
        out.push(u32::from(k.colour_unread));
        out.push(s.put(k.kind.as_deref()));
    }
}
fn sockets_of(s: &Strs, w: &[u32]) -> Vec<Socket> {
    w.chunks(4)
        .map(|c| Socket {
            group: i32_opt(c[0]),
            colour: s.opt(c[1]),
            colour_unread: c[2] != 0,
            kind: s.opt(c[3]),
        })
        .collect()
}

/// The place with what varies by item taken out: the page's.
fn bare(p: &Place) -> Place {
    let mut b = p.clone();
    b.container = None;
    b.socketed_in = None;
    b.cell = None;
    b
}

fn same_loc(a: &Place, b: &Place) -> bool {
    a.realm == b.realm && a.kind == b.kind && a.id == b.id && a.league == b.league
}

struct Builder {
    t: Tables,
    layout: bool,
    buf: Vec<u32>,
    ids: Vec<u32>,
}

impl Builder {
    fn new(layout: bool) -> Builder {
        Builder {
            t: Tables {
                strs: Strs::new(),
                lines: Recs::new(),
                props: Recs::new(),
                lists: Recs::new(),
                sockets: Recs::new(),
                unread: Side::new(),
                places: Side::new(),
                classes: Side::new(),
                categories: Side::new(),
                prices: Side::new(),
                sites: Side::new(),
            },
            layout,
            buf: Vec::new(),
            ids: Vec::new(),
        }
    }

    fn list(&mut self, words: &[u32]) -> u32 {
        if words.is_empty() { NONE } else { self.t.lists.intern(words) }
    }

    fn put_id(&mut self, id: &str, out: &mut Vec<u32>) -> bool {
        match hex_id(id) {
            Some(w) => {
                out.extend(w);
                false
            }
            None => {
                out.push(self.t.strs.intern(id));
                true
            }
        }
    }

    fn page(&mut self, held: &[&Held]) -> Page {
        let base = bare(&held[0].place);
        let place = self.t.places.intern(&base);
        let mut recs = Vec::with_capacity(if self.layout { held.len() } else { 0 });
        let mut var: Vec<u32> = Vec::new();
        for h in held {
            let (rec, v) = self.item(h, &base);
            if self.layout {
                let mut rec = rec;
                rec[VAR] = var.len() as u32;
                var.extend_from_slice(&v);
                recs.push(rec);
            }
        }
        Page { place, recs: recs.into_boxed_slice(), var: var.into_boxed_slice() }
    }

    fn item(&mut self, h: &Held, base: &Place) -> (Rec, Vec<u32>) {
        let i = &h.item;
        let f = &i.facts;
        let mut r: Rec = [0; W];
        let mut bits = 0u32;
        let mut idw = Vec::with_capacity(8);
        if self.put_id(&f.id, &mut idw) {
            bits |= B_ID_SYM;
            r[ID] = idw[0];
        } else {
            r[ID..ID + 8].copy_from_slice(&idw);
        }
        let s = &mut self.t.strs;
        r[NAME] = s.put_r(i.name.as_deref(), R_HEADER);
        r[TYPELINE] = s.put_r(i.typeline.as_deref(), R_HEADER);
        r[BASE] = s.put_r(i.base.as_deref(), R_HEADER);
        r[RARITY] = s.put_r(i.rarity.as_deref(), R_RARITY);
        r[FRAME] = s.put(i.frame.as_deref());
        r[ICON] = s.put(i.icon.as_deref());
        r[ITEM_LEVEL] = s.put_r(i.item_level.as_deref(), R_ROW);
        r[REQUIRES] = s.put_r(i.requires.as_deref(), R_ROW);
        r[NOTE] = s.put(i.note.as_deref());
        r[DESCR] = s.put(i.descr.as_deref());
        r[MONSTER] = s.put(i.monster_level.as_deref());
        r[ILVL] = opt_i32(i.ilvl);
        r[STACK] = opt_i32(i.stack);
        r[REQLEVEL] = opt_i32(i.reqlevel);
        r[UNID] = opt_i32(i.unidentified_tier);
        if let Some(c) = i.cell {
            bits |= B_CELL;
            r[CELLX] = c.x as i32 as u32;
            r[CELLY] = c.y as i32 as u32;
        }
        r[FIRST..FIRST + 2].copy_from_slice(&i64_words(f.first_seen));
        r[LAST..LAST + 2].copy_from_slice(&i64_words(f.last_seen));
        if let Some(t) = f.removed_at {
            bits |= B_REMOVED;
            r[REMOVED..REMOVED + 2].copy_from_slice(&i64_words(t));
        }
        r[CLASS] = self.t.classes.intern(&h.class);
        r[CATEGORY] = self.t.categories.intern(&h.category);
        r[PRICE] = self.t.prices.intern(&h.price);
        r[SITE] = self.t.sites.intern(&h.site);
        r[SOCKETS] = match &i.sockets {
            None => NONE,
            Some(v) => {
                let mut buf = std::mem::take(&mut self.buf);
                sockets_words(&mut self.t.strs, v, &mut buf);
                let id = self.t.sockets.intern(&buf);
                self.buf = buf;
                id
            }
        };
        let flags: Vec<u32> = i.flags.iter().map(|x| self.t.strs.intern(x)).collect();
        r[FLAGS] = self.list(&flags);
        let texts: Vec<u32> = i
            .texts
            .iter()
            .flat_map(|(k, v)| [k.as_str(), v.as_str()])
            .map(|x| self.t.strs.intern(x))
            .collect();
        r[TEXTS] = self.list(&texts);

        // the variable part
        let mut v: Vec<u32> = Vec::with_capacity(16);
        let mut buf = std::mem::take(&mut self.buf);
        v.push(i.lines.len() as u32);
        for l in &i.lines {
            line_words(&mut self.t.strs, l, &mut buf);
            v.push(self.t.lines.intern(&buf));
        }
        v.push(i.properties.len() as u32);
        for p in &i.properties {
            prop_words(&mut self.t.strs, p, &mut buf);
            v.push(self.t.props.intern(&buf));
        }
        v.push(i.requirements.len() as u32);
        for p in &i.requirements {
            prop_words(&mut self.t.strs, p, &mut buf);
            v.push(self.t.props.intern(&buf));
        }
        self.buf = buf;
        v.push(i.unread.len() as u32);
        for u in &i.unread {
            v.push(self.t.unread.intern(u));
        }
        v.push(self.t.strs.put(f.container.as_deref()));
        let loc_same = f.realm == base.realm
            && f.league == base.league
            && f.location_kind == base.kind
            && f.location_id == base.id;
        if !loc_same {
            bits |= B_FACTS_LOC;
            let s = &mut self.t.strs;
            v.extend([
                s.intern(&f.realm),
                s.put(f.league.as_deref()),
                s.intern(&f.location_kind),
                s.intern(&f.location_id),
            ]);
        }
        if let Some(sock) = &f.socketed_in {
            bits |= B_SOCK;
            if self.put_id(sock, &mut v) {
                bits |= B_SOCK_SYM;
            }
        }
        let p = &h.place;
        let mut exc = false;
        if p.container == f.container {
            bits |= B_PCONT_SAME;
        } else {
            v.push(self.t.strs.put(p.container.as_deref()));
        }
        match &p.socketed_in {
            None => {}
            Some(n) if Some(&n.id) == f.socketed_in.as_ref() => {
                bits |= B_PSOCK;
                v.push(self.t.strs.put(n.name.as_deref()));
            }
            Some(_) => exc = true,
        }
        if p.cell.is_none() {
            bits |= B_PCELL_NONE;
        } else if p.cell == i.cell {
            bits |= B_PCELL_ITEM;
        } else {
            exc = true;
        }
        if exc || bare(p) != *base {
            bits |= B_PLACE_EXC;
            v.push(self.t.places.intern(p));
        }
        if f.first_seen_age.is_some()
            || f.last_seen_age.is_some()
            || f.removed_at_age.is_some()
        {
            bits |= B_AGES;
            let s = &mut self.t.strs;
            v.extend([
                s.put(f.first_seen_age.as_deref()),
                s.put(f.last_seen_age.as_deref()),
                s.put(f.removed_at_age.as_deref()),
            ]);
        }
        r[BITS] = bits;
        (r, v)
    }
}

/// The corpus's items as pages: a run of items at one location is a page.
fn pages_of(items: &[Arc<Held>]) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    for i in 1..=items.len() {
        if i == items.len() || !same_loc(&items[i].place, &items[start].place) {
            out.push(start..i);
            start = i;
        }
    }
    out
}

fn build(items: &[Arc<Held>], layout: bool) -> Norm {
    let mut b = Builder::new(layout);
    let mut pages = Vec::new();
    for r in pages_of(items) {
        let held: Vec<&Held> = items[r].iter().map(|h| &**h).collect();
        pages.push(Arc::new(b.page(&held)));
    }
    Norm { t: b.t, pages }
}

// ---- decoding: the oracle -----------------------------------------------------------------------

struct Var<'a> {
    lines: &'a [u32],
    props: &'a [u32],
    reqs: &'a [u32],
    unread: &'a [u32],
    rest: &'a [u32],
}
fn var_of<'a>(page: &'a Page, rec: &Rec) -> Var<'a> {
    let v = &page.var[rec[VAR] as usize..];
    let mut at = 0;
    let mut take = |at: &mut usize| {
        let n = v[*at] as usize;
        let s = &v[*at + 1..*at + 1 + n];
        *at += 1 + n;
        s
    };
    let lines = take(&mut at);
    let props = take(&mut at);
    let reqs = take(&mut at);
    let unread = take(&mut at);
    Var { lines, props, reqs, unread, rest: &v[at..] }
}

fn read_id(t: &Tables, w: &[u32], sym: bool) -> (String, usize) {
    if sym { (t.strs.get(w[0]).to_string(), 1) } else { (id_hex(w), 8) }
}

/// The six pub parts of a `Held`, read back from its page.
struct Back {
    item: Item,
    place: Place,
    class: Classed,
    category: Category,
    price: Priced,
    site: Sited,
}

fn item_id(t: &Tables, r: &Rec) -> String {
    if r[BITS] & B_ID_SYM != 0 { t.strs.get(r[ID]).to_string() } else { id_hex(&r[ID..ID + 8]) }
}

fn decode(t: &Tables, page: &Page, k: usize) -> Back {
    let r = &page.recs[k];
    let bits = r[BITS];
    let s = &t.strs;
    let v = var_of(page, r);
    let base = &t.places.items[page.place as usize];
    let mut rest = v.rest;
    let container = s.opt(rest[0]);
    rest = &rest[1..];
    let (realm, league, kind, loc) = if bits & B_FACTS_LOC != 0 {
        let x = (s.get(rest[0]).to_string(), s.opt(rest[1]), s.get(rest[2]).to_string(), s.get(rest[3]).to_string());
        rest = &rest[4..];
        x
    } else {
        (base.realm.clone(), base.league.clone(), base.kind.clone(), base.id.clone())
    };
    let socketed_in = if bits & B_SOCK != 0 {
        let (id, n) = read_id(t, rest, bits & B_SOCK_SYM != 0);
        rest = &rest[n..];
        Some(id)
    } else {
        None
    };
    let pcontainer = if bits & B_PCONT_SAME != 0 {
        container.clone()
    } else {
        let c = s.opt(rest[0]);
        rest = &rest[1..];
        c
    };
    let psock = if bits & B_PSOCK != 0 {
        let n = Named { id: socketed_in.clone().expect("socketed"), name: s.opt(rest[0]) };
        rest = &rest[1..];
        Some(n)
    } else {
        None
    };
    let exc = if bits & B_PLACE_EXC != 0 {
        let p = t.places.items[rest[0] as usize].clone();
        rest = &rest[1..];
        Some(p)
    } else {
        None
    };
    let ages = if bits & B_AGES != 0 {
        let a = (s.opt(rest[0]), s.opt(rest[1]), s.opt(rest[2]));
        rest = &rest[3..];
        a
    } else {
        (None, None, None)
    };
    let _ = rest;
    let facts = Facts {
        id: item_id(t, r),
        realm,
        league,
        location_kind: kind,
        location_id: loc,
        container,
        socketed_in,
        first_seen: words_i64(&r[FIRST..]),
        first_seen_age: ages.0,
        last_seen: words_i64(&r[LAST..]),
        last_seen_age: ages.1,
        removed_at: (bits & B_REMOVED != 0).then(|| words_i64(&r[REMOVED..])),
        removed_at_age: ages.2,
    };
    let cell = (bits & B_CELL != 0).then(|| Cell { x: i64::from(r[CELLX] as i32), y: i64::from(r[CELLY] as i32) });
    let list = |id: u32| if id == NONE { &[][..] } else { t.lists.get(id) };
    let texts: BTreeMap<String, String> = list(r[TEXTS])
        .chunks(2)
        .map(|c| (s.get(c[0]).to_string(), s.get(c[1]).to_string()))
        .collect();
    let item = Item {
        facts,
        name: s.opt(r[NAME]),
        typeline: s.opt(r[TYPELINE]),
        base: s.opt(r[BASE]),
        rarity: s.opt(r[RARITY]),
        frame: s.opt(r[FRAME]),
        ilvl: i32_opt(r[ILVL]),
        item_level: s.opt(r[ITEM_LEVEL]),
        stack: i32_opt(r[STACK]),
        reqlevel: i32_opt(r[REQLEVEL]),
        note: s.opt(r[NOTE]),
        descr: s.opt(r[DESCR]),
        texts,
        monster_level: s.opt(r[MONSTER]),
        unidentified_tier: i32_opt(r[UNID]),
        icon: s.opt(r[ICON]),
        flags: list(r[FLAGS]).iter().map(|x| s.get(*x).to_string()).collect(),
        properties: v.props.iter().map(|p| prop_of(s, t.props.get(*p))).collect(),
        requirements: v.reqs.iter().map(|p| prop_of(s, t.props.get(*p))).collect(),
        requires: s.opt(r[REQUIRES]),
        lines: v.lines.iter().map(|l| line_of(s, t.lines.get(*l))).collect(),
        sockets: (r[SOCKETS] != NONE).then(|| sockets_of(s, t.sockets.get(r[SOCKETS]))),
        cell,
        unread: v.unread.iter().map(|u| t.unread.items[*u as usize].clone()).collect(),
    };
    let place = match exc {
        Some(p) => p,
        None => {
            let mut p = base.clone();
            p.container = pcontainer;
            p.socketed_in = psock;
            p.cell = if bits & B_PCELL_ITEM != 0 { item.cell } else { None };
            p
        }
    };
    Back {
        item,
        place,
        class: t.classes.items[r[CLASS] as usize].clone(),
        category: t.categories.items[r[CATEGORY] as usize].clone(),
        price: t.prices.items[r[PRICE] as usize].clone(),
        site: t.sites.items[r[SITE] as usize].clone(),
    }
}

fn oracle(n: &Norm, items: &[Arc<Held>]) -> Value {
    let mut at = 0;
    let mut equal = 0usize;
    let mut unequal: BTreeMap<&str, usize> = BTreeMap::new();
    for page in &n.pages {
        for k in 0..page.recs.len() {
            let h = &items[at];
            let b = decode(&n.t, page, k);
            let mut ok = true;
            for (name, same) in [
                ("item", b.item == h.item),
                ("place", b.place == h.place),
                ("class", b.class == h.class),
                ("category", b.category == h.category),
                ("price", b.price == h.price),
                ("site", b.site == h.site),
            ] {
                if !same {
                    ok = false;
                    *unequal.entry(name).or_default() += 1;
                }
            }
            equal += usize::from(ok);
            at += 1;
        }
    }
    json!({ "compared": at, "equal": equal, "of_items": items.len(), "unequal_by_part": unequal })
}
// ---- owner x23 ----------------------------------------------------------------------------------

/// The normal form replicated `k` times, each copy's ids made distinct by
/// the last word of the raw id (and of the socketed-in id) xored with the
/// copy's number. Tables are shared, so they stay at the source's size.
fn replicate(n: &Norm, k: u32) -> Norm {
    let mut pages = Vec::with_capacity(n.pages.len() * k as usize);
    for copy in 0..k {
        for p in &n.pages {
            let mut recs = p.recs.to_vec();
            let mut var = p.var.to_vec();
            for r in recs.iter_mut() {
                let bits = r[BITS];
                assert_eq!(bits & (B_ID_SYM | B_SOCK_SYM), 0, "a non-hex id");
                r[ID + 7] ^= copy;
                if bits & B_SOCK != 0 {
                    // find the socketed-in id in the var part
                    let v = &var[r[VAR] as usize..];
                    let mut at = 0;
                    for _ in 0..4 {
                        at += 1 + v[at] as usize;
                    }
                    at += 1; // container
                    if bits & B_FACTS_LOC != 0 {
                        at += 4;
                    }
                    let abs = r[VAR] as usize + at + 7;
                    var[abs] ^= copy;
                }
            }
            pages.push(Arc::new(Page { place: p.place, recs: recs.into_boxed_slice(), var: var.into_boxed_slice() }));
        }
    }
    Norm { t: n.t.clone(), pages }
}

// ---- opening ------------------------------------------------------------------------------------

fn opened(dir: &str) -> Result<(std::path::PathBuf, Annotations), Failed> {
    let mock = std::path::Path::new(dir).join("mock");
    let index = StoreIndex::load(&mock)?;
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

fn out(line: Value) {
    let mut stdout = std::io::stdout().lock();
    let _ = writeln!(stdout, "{line}");
    let _ = stdout.flush();
}

fn checkpoint(hold: bool, name: &str, mut more: Value) {
    more["checkpoint"] = json!(name);
    more["pid"] = json!(std::process::id());
    out(more);
    if hold {
        let mut line = String::new();
        let _ = std::io::stdin().lock().read_line(&mut line);
    }
}

fn arg(args: &[String], flag: &str) -> Option<String> {
    args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1).cloned())
}

fn ms_since(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

// ==== the kept form: one self-contained blob a location ===========================================

/// The tables a page's words name.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
enum K {
    Str = 0,
    Line,
    Prop,
    List,
    Sock,
    Unread,
    Place,
    Class,
    Cat,
    Price,
    Site,
}
const NK: usize = 11;
const RECK: [K; 4] = [K::Line, K::Prop, K::List, K::Sock];
const SIDEK: [K; 6] = [K::Unread, K::Place, K::Class, K::Cat, K::Price, K::Site];
const MAGIC: u32 = 0x4B45_5031;

/// Every id-bearing word of a page, with the table it names (NONE skipped).
fn visit_page(place: &mut u32, recs: &mut [Rec], var: &mut [u32], f: &mut impl FnMut(K, &mut u32)) {
    let mut g = |k: K, x: &mut u32| {
        if *x != NONE {
            f(k, x);
        }
    };
    g(K::Place, place);
    for r in recs.iter_mut() {
        let bits = r[BITS];
        if bits & B_ID_SYM != 0 {
            g(K::Str, &mut r[ID]);
        }
        for at in NAME..=MONSTER {
            g(K::Str, &mut r[at]);
        }
        g(K::Class, &mut r[CLASS]);
        g(K::Cat, &mut r[CATEGORY]);
        g(K::Price, &mut r[PRICE]);
        g(K::Site, &mut r[SITE]);
        g(K::Sock, &mut r[SOCKETS]);
        g(K::List, &mut r[FLAGS]);
        g(K::List, &mut r[TEXTS]);
        let mut at = r[VAR] as usize;
        for kind in [K::Line, K::Prop, K::Prop, K::Unread] {
            let n = var[at] as usize;
            at += 1;
            for x in &mut var[at..at + n] {
                g(kind, x);
            }
            at += n;
        }
        let mut sk = |k: K, at: &mut usize| {
            g(k, &mut var[*at]);
            *at += 1;
        };
        sk(K::Str, &mut at); // container
        if bits & B_FACTS_LOC != 0 {
            for _ in 0..4 {
                sk(K::Str, &mut at);
            }
        }
        if bits & B_SOCK != 0 {
            if bits & B_SOCK_SYM != 0 {
                sk(K::Str, &mut at);
            } else {
                at += 8;
            }
        }
        if bits & B_PCONT_SAME == 0 {
            sk(K::Str, &mut at);
        }
        if bits & B_PSOCK != 0 {
            sk(K::Str, &mut at);
        }
        if bits & B_PLACE_EXC != 0 {
            sk(K::Place, &mut at);
        }
        if bits & B_AGES != 0 {
            for _ in 0..3 {
                sk(K::Str, &mut at);
            }
        }
    }
}

/// The positions of the string ids inside a record of a record table.
fn str_pos(k: K, w: &[u32], out: &mut Vec<usize>) {
    out.clear();
    match k {
        K::Line => {
            out.extend([0, 1, 2]);
            let mut at = 4;
            for _ in 0..2 {
                let n = w[at] as usize;
                out.extend(at + 1..at + 1 + n);
                at += 1 + n;
            }
            at += 1 + 2 * w[at] as usize;
            let nr = w[at] as usize;
            at += 1;
            for _ in 0..nr {
                out.push(at);
                at += 3 + 2 * w[at + 2] as usize;
            }
        }
        K::Prop => {
            out.extend([0, 1, 2]);
            let nv = w[4] as usize;
            out.extend(5..5 + nv);
            let at = 5 + nv;
            for i in 0..w[at] as usize {
                out.push(at + 1 + 2 * i);
            }
        }
        K::List => out.extend(0..w.len()),
        K::Sock => {
            for c in 0..w.len() / 4 {
                out.extend([c * 4 + 1, c * 4 + 3]);
            }
        }
        _ => unreachable!(),
    }
}

/// A record's content hash: string words count by their text's hash, so the
/// hash is the same whatever ids a table gives the strings.
fn rec_hash(w: &[u32], is_str: impl Fn(usize) -> bool, shash: impl Fn(u32) -> u64) -> u64 {
    let mut h: u64 = 0x243F_6A88_85A3_08D3 ^ w.len() as u64;
    for (i, x) in w.iter().enumerate() {
        let v = if is_str(i) {
            if *x == NONE { 0x5555_5555_5555_5555 } else { shash(*x) }
        } else {
            u64::from(*x)
        };
        h ^= v;
        h = h.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(27);
    }
    h ^ (h >> 31)
}

fn push_u64(o: &mut Vec<u32>, h: u64) {
    o.push(h as u32);
    o.push((h >> 32) as u32);
}
fn push_bytes(o: &mut Vec<u32>, b: &[u8]) {
    for c in b.chunks(4) {
        let mut w = [0u8; 4];
        w[..c.len()].copy_from_slice(c);
        o.push(u32::from_le_bytes(w));
    }
}

/// What the kept form knows of the corpus-wide tables at write time: the
/// hash of each value, computed once.
struct Hashes {
    strs: Vec<u64>,
    recs: [Vec<u64>; 4],
    side_text: [Vec<String>; 6],
}

fn side_texts<T: std::fmt::Debug>(s: &Side<T>) -> Vec<String> {
    s.items.iter().map(|t| format!("{t:?}")).collect()
}

fn hashes_of(t: &Tables) -> Hashes {
    let strs: Vec<u64> = (0..t.strs.len() as u32).map(|s| hash_bytes(t.strs.raw(s))).collect();
    let mut pos = Vec::new();
    let recs = RECK.map(|k| {
        let r = rec_table(t, k);
        (0..r.len() as u32)
            .map(|id| {
                let w = r.get(id);
                str_pos(k, w, &mut pos);
                let mut is = vec![false; w.len()];
                for p in &pos {
                    is[*p] = true;
                }
                rec_hash(w, |i| is[i], |s| strs[s as usize])
            })
            .collect()
    });
    let side_text = [
        side_texts(&t.unread),
        side_texts(&t.places),
        side_texts(&t.classes),
        side_texts(&t.categories),
        side_texts(&t.prices),
        side_texts(&t.sites),
    ];
    Hashes { strs, recs, side_text }
}

fn rec_table(t: &Tables, k: K) -> &Recs {
    match k {
        K::Line => &t.lines,
        K::Prop => &t.props,
        K::List => &t.lists,
        K::Sock => &t.sockets,
        _ => unreachable!(),
    }
}

/// Global ids to a page's local ids, reset after each page.
struct Localizer {
    map: Vec<Vec<u32>>,
    order: Vec<Vec<u32>>,
}
impl Localizer {
    fn new(t: &Tables, h: &Hashes) -> Localizer {
        let lens = [
            t.strs.len(),
            t.lines.len(),
            t.props.len(),
            t.lists.len(),
            t.sockets.len(),
            h.side_text[0].len(),
            h.side_text[1].len(),
            h.side_text[2].len(),
            h.side_text[3].len(),
            h.side_text[4].len(),
            h.side_text[5].len(),
        ];
        Localizer { map: lens.iter().map(|n| vec![NONE; *n]).collect(), order: vec![Vec::new(); NK] }
    }
    fn local(&mut self, k: K, x: u32) -> u32 {
        let m = &mut self.map[k as usize][x as usize];
        if *m == NONE {
            *m = self.order[k as usize].len() as u32;
            self.order[k as usize].push(x);
        }
        *m
    }
    fn reset(&mut self) {
        for k in 0..NK {
            for g in self.order[k].drain(..) {
                self.map[k][g as usize] = NONE;
            }
        }
    }
}

/// One location's blob: its page with local tables of every value it uses,
/// each value with its hash. Names no corpus-wide id.
fn blob_of(t: &Tables, h: &Hashes, lz: &mut Localizer, page: &Page) -> Vec<u32> {
    let mut place = page.place;
    let mut recs = page.recs.to_vec();
    let mut var = page.var.to_vec();
    visit_page(&mut place, &mut recs, &mut var, &mut |k, x| *x = lz.local(k, *x));
    // the record tables' words, their strings made local
    let mut pos = Vec::new();
    let mut rec_out: Vec<(Vec<u32>, Vec<u32>, Vec<u32>, Vec<u64>)> = Vec::new();
    for k in RECK {
        let table = rec_table(t, k);
        let ids = lz.order[k as usize].clone();
        let (mut words, mut offs, mut mask, mut hs) = (Vec::new(), vec![0u32], Vec::new(), Vec::new());
        for g in ids {
            let w = table.get(g);
            str_pos(k, w, &mut pos);
            let start = words.len();
            words.extend_from_slice(w);
            for p in &pos {
                let at = start + p;
                if words[at] != NONE {
                    words[at] = lz.local(K::Str, words[at]);
                }
                if mask.len() <= at / 32 {
                    mask.resize(at / 32 + 1, 0u32);
                }
                mask[at / 32] |= 1 << (at % 32);
            }
            offs.push(words.len() as u32);
            hs.push(h.recs[k as usize - 1][g as usize]);
        }
        mask.resize(words.len().div_ceil(32), 0);
        rec_out.push((words, offs, mask, hs));
    }
    let mut o = vec![MAGIC, place, recs.len() as u32];
    for k in 0..NK {
        o.push(lz.order[k].len() as u32);
    }
    // strings: hashes, roles, offsets, bytes
    let sids = &lz.order[K::Str as usize];
    for s in sids {
        push_u64(&mut o, h.strs[*s as usize]);
    }
    let roles: Vec<u8> = sids.iter().map(|s| t.strs.role[*s as usize]).collect();
    push_bytes(&mut o, &roles);
    let mut bytes = Vec::new();
    o.push(0);
    for s in sids {
        bytes.extend_from_slice(t.strs.raw(*s));
        o.push(bytes.len() as u32);
    }
    push_bytes(&mut o, &bytes);
    for (words, offs, mask, hs) in rec_out {
        for x in hs {
            push_u64(&mut o, x);
        }
        o.extend(offs);
        o.extend(words);
        o.extend(mask);
    }
    for (i, k) in SIDEK.iter().enumerate() {
        let ids = &lz.order[*k as usize];
        let texts = &h.side_text[i];
        let mut bytes = Vec::new();
        for g in ids {
            push_u64(&mut o, hash_bytes(texts[*g as usize].as_bytes()));
        }
        o.push(0);
        for g in ids {
            bytes.extend_from_slice(texts[*g as usize].as_bytes());
            o.push(bytes.len() as u32);
        }
        push_bytes(&mut o, &bytes);
    }
    for r in &recs {
        o.extend_from_slice(r);
    }
    o.push(var.len() as u32);
    o.extend(var);
    lz.reset();
    o
}

/// The kept file: blob count, then each blob as its word length and words.
fn write_blobs(n: &Norm, path: &str) -> Result<Value, Failed> {
    let h = hashes_of(&n.t);
    let mut lz = Localizer::new(&n.t, &h);
    let mut o: Vec<u32> = vec![n.pages.len() as u32];
    let mut per_page: Vec<[u32; NK]> = Vec::new();
    let mut parts = [0usize; 8];
    for p in &n.pages {
        let b = blob_of(&n.t, &h, &mut lz, p);
        {
            let v = decode_blob(&b);
            parts[0] += 3 + NK;
            parts[1] += v.strs.hash.len() + v.recs.iter().map(|r| r.hash.len()).sum::<usize>() + v.sides.iter().map(|r| r.hash.len()).sum::<usize>();
            parts[2] += v.strs.offs.len() + v.roles.len().div_ceil(4) + v.strs.bytes.len().div_ceil(4);
            parts[3] += v.strs.bytes.len().div_ceil(4);
            parts[4] += v.recs.iter().map(|r| r.offs.len() + r.words.len() + r.mask.len()).sum::<usize>();
            parts[5] += v.sides.iter().map(|r| r.offs.len() + r.bytes.len().div_ceil(4)).sum::<usize>();
            parts[6] += v.page_recs.len();
            parts[7] += v.var.len() + 1;
        }
        let mut c = [0u32; NK];
        c.copy_from_slice(&b[3..3 + NK]);
        per_page.push(c);
        o.push(b.len() as u32);
        o.extend(b);
    }
    let bytes: Vec<u8> = o.iter().flat_map(|w| w.to_le_bytes()).collect();
    std::fs::write(path, &bytes)?;
    let items: usize = n.pages.iter().map(|p| p.recs.len()).sum();
    let names = ["strs", "lines", "props", "lists", "sockets", "unread", "places", "classes", "categories", "prices", "sites"];
    let mut stats = serde_json::Map::new();
    let mut lookups = 0usize;
    for (k, name) in names.iter().enumerate() {
        let mut v: Vec<u32> = per_page.iter().map(|c| c[k]).collect();
        let sum: usize = v.iter().map(|x| *x as usize).sum();
        lookups += sum;
        v.sort_unstable();
        stats.insert(
            name.to_string(),
            json!({ "sum": sum, "per_page_mean": sum as f64 / v.len() as f64, "per_page_median": v[v.len() / 2],
                    "per_page_max": v[v.len() - 1], "per_item": sum as f64 / items as f64 }),
        );
    }
    Ok(json!({ "path": path, "bytes": bytes.len(), "per_item": bytes.len() as f64 / items as f64, "items": items,
               "pages": n.pages.len(), "lookups": lookups,
               "bytes_per_item_by_part": { "header": parts[0] as f64 * 4.0 / items as f64, "hashes": parts[1] as f64 * 4.0 / items as f64,
                   "strings_all": parts[2] as f64 * 4.0 / items as f64, "strings_text": parts[3] as f64 * 4.0 / items as f64,
                   "rec_tables": parts[4] as f64 * 4.0 / items as f64, "side_tables": parts[5] as f64 * 4.0 / items as f64,
                   "page_fixed": parts[6] as f64 * 4.0 / items as f64, "page_var": parts[7] as f64 * 4.0 / items as f64 }, "lookups_per_item": lookups as f64 / items as f64, "distinct": stats }))
}

// ---- the loader ---------------------------------------------------------------------------------

fn as_bytes(w: &[u32]) -> &[u8] {
    // SAFETY: u32 has no padding and any byte pattern is a u8.
    unsafe { std::slice::from_raw_parts(w.as_ptr().cast::<u8>(), w.len() * 4) }
}
fn h64(w: &[u32], i: usize) -> u64 {
    u64::from(w[2 * i]) | (u64::from(w[2 * i + 1]) << 32)
}

struct RecView<'a> {
    hash: &'a [u32],
    offs: &'a [u32],
    words: &'a [u32],
    mask: &'a [u32],
}
struct TextView<'a> {
    hash: &'a [u32],
    offs: &'a [u32],
    bytes: &'a [u8],
}
impl TextView<'_> {
    fn text(&self, i: usize) -> &[u8] {
        &self.bytes[self.offs[i] as usize..self.offs[i + 1] as usize]
    }
}
/// A blob decoded: where each of its parts lies, nothing copied.
struct View<'a> {
    place: u32,
    counts: [usize; NK],
    strs: TextView<'a>,
    roles: &'a [u8],
    recs: [RecView<'a>; 4],
    sides: [TextView<'a>; 6],
    page_recs: &'a [u32],
    var: &'a [u32],
}

fn decode_blob(b: &[u32]) -> View<'_> {
    assert_eq!(b[0], MAGIC, "not a blob");
    let place = b[1];
    let nrecs = b[2] as usize;
    let mut counts = [0usize; NK];
    for k in 0..NK {
        counts[k] = b[3 + k] as usize;
    }
    let mut at = 3 + NK;
    let mut take = |n: usize| {
        let s = &b[at..at + n];
        at += n;
        s
    };
    let ns = counts[0];
    let shash = take(2 * ns);
    let roles = &as_bytes(take(ns.div_ceil(4)))[..ns];
    let soffs = take(ns + 1);
    let sbytes = &as_bytes(take((soffs[ns] as usize).div_ceil(4)))[..soffs[ns] as usize];
    let strs = TextView { hash: shash, offs: soffs, bytes: sbytes };
    for i in 0..ns {
        std::str::from_utf8(strs.text(i)).expect("a string is not utf-8");
    }
    let recs = RECK.map(|k| {
        let n = counts[k as usize];
        let hash = take(2 * n);
        let offs = take(n + 1);
        let nw = offs[n] as usize;
        let words = take(nw);
        let mask = take(nw.div_ceil(32));
        RecView { hash, offs, words, mask }
    });
    let sides = SIDEK.map(|k| {
        let n = counts[k as usize];
        let hash = take(2 * n);
        let offs = take(n + 1);
        let len = offs[n] as usize;
        let bytes = &as_bytes(take(len.div_ceil(4)))[..len];
        std::str::from_utf8(bytes).expect("a side text is not utf-8");
        TextView { hash, offs, bytes }
    });
    let page_recs = take(nrecs * W);
    let nv = take(1)[0] as usize;
    let var = take(nv);
    assert_eq!(at, b.len(), "a blob has words past its page");
    View { place, counts, strs, roles, recs, sides, page_recs, var }
}

/// A corpus-wide table of values, each with its hash, found by its index.
struct Tab<T> {
    data: Vec<T>,
    offs: Vec<u32>,
    hash: Vec<u64>,
    role: Vec<u8>,
    index: Index,
}
impl<T: Copy + PartialEq> Tab<T> {
    fn new() -> Tab<T> {
        Tab { data: Vec::new(), offs: vec![0], hash: Vec::new(), role: Vec::new(), index: Index::new() }
    }
    fn len(&self) -> usize {
        self.hash.len()
    }
    fn get(&self, id: u32) -> &[T] {
        &self.data[self.offs[id as usize] as usize..self.offs[id as usize + 1] as usize]
    }
    fn intern(&mut self, h: u64, v: &[T], role: u8) -> u32 {
        let found = {
            let (hash, data, offs) = (&self.hash, &self.data, &self.offs);
            self.index.find(h, |id| {
                hash[id as usize] == h && &data[offs[id as usize] as usize..offs[id as usize + 1] as usize] == v
            })
        };
        if let Some(id) = found {
            self.role[id as usize] |= role;
            return id;
        }
        let id = self.len() as u32;
        self.data.extend_from_slice(v);
        self.offs.push(self.data.len() as u32);
        self.hash.push(h);
        self.role.push(role);
        let hash = &self.hash;
        self.index.insert(h, id, |id| hash[id as usize]);
        id
    }
}

/// What a load makes: corpus-wide tables, one index a shard, and pages of
/// corpus-wide ids.
struct Loaded {
    strs: Tab<u8>,
    recs: Vec<Tab<u32>>,
    sides: Vec<Tab<u8>>,
    /// The shards' indexes holding corpus-wide ids (the sharded way); the
    /// serial way's index is in the table.
    shard_index: Vec<Vec<Index>>,
    pages: Vec<Arc<Page>>,
}

/// Where each page's local ids start in the flat maps, a table each.
fn bases_of(views: &[View]) -> (Vec<[usize; NK]>, [usize; NK]) {
    let mut at = [0usize; NK];
    let mut out = Vec::with_capacity(views.len());
    for v in views {
        out.push(at);
        for k in 0..NK {
            at[k] += v.counts[k];
        }
    }
    (out, at)
}

#[derive(Clone, Copy)]
struct Ptr(*mut u32);
unsafe impl Send for Ptr {}
unsafe impl Sync for Ptr {}
impl Ptr {
    /// SAFETY: each index is written by one worker only.
    unsafe fn set(self, i: usize, v: u32) {
        unsafe { *self.0.add(i) = v }
    }
}

/// Ranges of about equal weight, one a worker.
fn split_by(weights: &[usize], workers: usize) -> Vec<Range<usize>> {
    let total: usize = weights.iter().sum();
    let mut out = Vec::new();
    let mut start = 0;
    let mut seen = 0;
    for (i, w) in weights.iter().enumerate() {
        seen += w;
        if seen * workers >= total * (out.len() + 1) && out.len() + 1 < workers {
            out.push(start..i + 1);
            start = i + 1;
        }
    }
    out.push(start..weights.len());
    out
}

fn par_ranges<R: Send>(ranges: Vec<Range<usize>>, f: impl Fn(Range<usize>) -> R + Sync) -> Vec<R> {
    if ranges.len() == 1 {
        return vec![f(ranges[0].clone())];
    }
    std::thread::scope(|s| {
        let hs: Vec<_> = ranges.into_iter().map(|r| s.spawn(|| f(r))).collect();
        hs.into_iter().map(|h| h.join().expect("worker")).collect()
    })
}

fn par_n<R: Send>(n: usize, f: impl Fn(usize) -> R + Sync) -> Vec<R> {
    if n == 1 {
        return vec![f(0)];
    }
    std::thread::scope(|s| {
        let hs: Vec<_> = (0..n).map(|w| { let f = &f; s.spawn(move || f(w)) }).collect();
        hs.into_iter().map(|h| h.join().expect("worker")).collect()
    })
}

fn remap_rec(r: &RecView, i: usize, smap: &[u32], sbase: usize, buf: &mut Vec<u32>) {
    buf.clear();
    let (a, b) = (r.offs[i] as usize, r.offs[i + 1] as usize);
    for j in a..b {
        let w = r.words[j];
        buf.push(if r.mask[j / 32] >> (j % 32) & 1 == 1 && w != NONE { smap[sbase + w as usize] } else { w });
    }
}

/// The pages rebuilt with corpus-wide ids, on `workers`.
fn build_pages(views: &[View], bases: &[[usize; NK]], maps: &[Vec<u32>], workers: usize) -> Vec<Arc<Page>> {
    let weights: Vec<usize> = views.iter().map(|v| v.page_recs.len() + v.var.len()).collect();
    let parts = par_ranges(split_by(&weights, workers), |r| {
        r.map(|p| {
            let v = &views[p];
            let mut recs: Vec<Rec> = v.page_recs.chunks_exact(W).map(|c| c.try_into().expect("W")).collect();
            let mut var = v.var.to_vec();
            let mut place = v.place;
            let base = &bases[p];
            visit_page(&mut place, &mut recs, &mut var, &mut |k, x| {
                *x = maps[k as usize][base[k as usize] + *x as usize];
            });
            Arc::new(Page { place, recs: recs.into_boxed_slice(), var: var.into_boxed_slice() })
        })
        .collect::<Vec<_>>()
    });
    parts.into_iter().flatten().collect()
}

/// The way (a): one thread interns every page's values in page order.
fn intern_serial(views: &[View], bases: &[[usize; NK]], totals: [usize; NK]) -> (Tab<u8>, Vec<Tab<u32>>, Vec<Tab<u8>>, Vec<Vec<u32>>) {
    let mut maps: Vec<Vec<u32>> = totals.iter().map(|n| vec![NONE; *n]).collect();
    let mut strs = Tab::<u8>::new();
    let mut recs: Vec<Tab<u32>> = (0..4).map(|_| Tab::new()).collect();
    let mut sides: Vec<Tab<u8>> = (0..6).map(|_| Tab::new()).collect();
    let mut buf = Vec::new();
    for (p, v) in views.iter().enumerate() {
        let b = &bases[p];
        let sb = b[0];
        for i in 0..v.counts[0] {
            maps[0][sb + i] = strs.intern(h64(v.strs.hash, i), v.strs.text(i), v.roles[i]);
        }
        let (smap, rest) = maps.split_at_mut(1);
        for (j, k) in RECK.iter().enumerate() {
            let r = &v.recs[j];
            let kb = b[*k as usize];
            for i in 0..v.counts[*k as usize] {
                remap_rec(r, i, &smap[0], sb, &mut buf);
                rest[*k as usize - 1][kb + i] = recs[j].intern(h64(r.hash, i), &buf, 0);
            }
        }
        for (j, k) in SIDEK.iter().enumerate() {
            let s = &v.sides[j];
            let kb = b[*k as usize];
            for i in 0..v.counts[*k as usize] {
                maps[*k as usize][kb + i] = sides[j].intern(h64(s.hash, i), s.text(i), 0);
            }
        }
    }
    (strs, recs, sides, maps)
}

fn shard_of(h: u64, n: usize) -> usize {
    (((h >> 32) * n as u64) >> 32) as usize
}
const SHARD_SHIFT: u32 = 27;
const SHARD_MASK: u32 = (1 << SHARD_SHIFT) - 1;

/// Shard tables joined into one: data and offsets concatenated, each
/// shard's index kept with its ids made corpus-wide.
fn concat<T: Copy + PartialEq + Send>(shards: Vec<Tab<T>>) -> (Tab<T>, Vec<u32>, Vec<Index>) {
    let mut off = Vec::with_capacity(shards.len());
    let mut out = Tab::<T>::new();
    let total: usize = shards.iter().map(Tab::len).sum();
    let total_data: usize = shards.iter().map(|s| s.data.len()).sum();
    out.data.reserve_exact(total_data);
    out.offs.reserve_exact(total);
    out.hash.reserve_exact(total);
    out.role.reserve_exact(total);
    let mut indexes = Vec::with_capacity(shards.len());
    for s in shards {
        off.push(out.len() as u32);
        let d = out.data.len() as u32;
        out.data.extend_from_slice(&s.data);
        out.offs.extend(s.offs[1..].iter().map(|o| o + d));
        out.hash.extend_from_slice(&s.hash);
        out.role.extend_from_slice(&s.role);
        indexes.push(s.index);
    }
    let off2 = off.clone();
    let fixed: Vec<Index> = std::thread::scope(|sc| {
        let hs: Vec<_> = indexes
            .into_iter()
            .zip(off2)
            .map(|(mut ix, o)| {
                sc.spawn(move || {
                    for s in ix.slots.iter_mut() {
                        if *s != NONE {
                            *s += o;
                        }
                    }
                    ix
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().expect("fix")).collect()
    });
    (out, off, fixed)
}

/// Shard-local ids (shard in the top bits) made corpus-wide, on `workers`.
fn fix_map(map: &mut [u32], off: &[u32], workers: usize) {
    let chunk = map.len().div_ceil(workers).max(1);
    std::thread::scope(|sc| {
        for c in map.chunks_mut(chunk) {
            sc.spawn(move || {
                for x in c.iter_mut() {
                    *x = off[(*x >> SHARD_SHIFT) as usize] + (*x & SHARD_MASK);
                }
            });
        }
    });
}

/// The way (b): the hash space split in `workers` shards; each worker
/// interns the values of its shard from every page, with no lock; then
/// the shards are joined and the maps made corpus-wide.
fn intern_sharded(
    views: &[View],
    bases: &[[usize; NK]],
    totals: [usize; NK],
    workers: usize,
    t: &mut BTreeMap<&'static str, f64>,
) -> (Tab<u8>, Vec<Tab<u32>>, Vec<Tab<u8>>, Vec<Vec<u32>>, Vec<Vec<Index>>) {
    let mut maps: Vec<Vec<u32>> = totals.iter().map(|n| vec![NONE; *n]).collect();
    let n = workers;
    let t0 = Instant::now();
    // strings
    let sp = Ptr(maps[0].as_mut_ptr());
    let shards: Vec<Tab<u8>> = par_n(n, |w| {
        let mut tab = Tab::<u8>::new();
        for (p, v) in views.iter().enumerate() {
            let sb = bases[p][0];
            for i in 0..v.counts[0] {
                let h = h64(v.strs.hash, i);
                if shard_of(h, n) == w {
                    let id = tab.intern(h, v.strs.text(i), v.roles[i]);
                    unsafe { sp.set(sb + i, ((w as u32) << SHARD_SHIFT) | id) };
                }
            }
        }
        tab
    });
    t.insert("intern.strs_shards", ms_since(t0));
    let t1 = Instant::now();
    let (strs, soff, sindex) = concat(shards);
    fix_map(&mut maps[0], &soff, workers);
    t.insert("intern.strs_join", ms_since(t1));
    // the record tables, all four in one pass of each worker
    let t2 = Instant::now();
    let (smap, rest) = maps.split_at_mut(1);
    let smap = &smap[0];
    let rp: Vec<Ptr> = (0..4).map(|j| Ptr(rest[j].as_mut_ptr())).collect();
    let shards: Vec<Vec<Tab<u32>>> = par_n(n, |w| {
        let mut tabs: Vec<Tab<u32>> = (0..4).map(|_| Tab::new()).collect();
        let mut buf = Vec::new();
        for (p, v) in views.iter().enumerate() {
            let sb = bases[p][0];
            for (j, k) in RECK.iter().enumerate() {
                let r = &v.recs[j];
                let kb = bases[p][*k as usize];
                for i in 0..v.counts[*k as usize] {
                    let h = h64(r.hash, i);
                    if shard_of(h, n) == w {
                        remap_rec(r, i, smap, sb, &mut buf);
                        let id = tabs[j].intern(h, &buf, 0);
                        unsafe { rp[j].set(kb + i, ((w as u32) << SHARD_SHIFT) | id) };
                    }
                }
            }
        }
        tabs
    });
    t.insert("intern.recs_shards", ms_since(t2));
    let t3 = Instant::now();
    let mut by_kind: Vec<Vec<Tab<u32>>> = (0..4).map(|_| Vec::new()).collect();
    for tabs in shards {
        for (j, tab) in tabs.into_iter().enumerate() {
            by_kind[j].push(tab);
        }
    }
    let mut recs = Vec::new();
    let mut indexes = vec![sindex];
    for (j, shards) in by_kind.into_iter().enumerate() {
        let (tab, off, ix) = concat(shards);
        fix_map(&mut rest[j], &off, workers);
        recs.push(tab);
        indexes.push(ix);
    }
    t.insert("intern.recs_join", ms_since(t3));
    // the side tables: few, serial
    let t4 = Instant::now();
    let mut sides: Vec<Tab<u8>> = (0..6).map(|_| Tab::new()).collect();
    for (p, v) in views.iter().enumerate() {
        for (j, k) in SIDEK.iter().enumerate() {
            let s = &v.sides[j];
            let kb = bases[p][*k as usize];
            for i in 0..v.counts[*k as usize] {
                maps[*k as usize][kb + i] = sides[j].intern(h64(s.hash, i), s.text(i), 0);
            }
        }
    }
    t.insert("intern.sides", ms_since(t4));
    (strs, recs, sides, maps, indexes)
}

/// The kept file read whole into words (the file cache warm).
fn read_words(path: &str) -> Result<Vec<u32>, Failed> {
    use std::io::Read;
    let mut f = std::fs::File::open(path)?;
    let len = f.metadata()?.len() as usize;
    assert_eq!(len % 4, 0);
    let mut words = vec![0u32; len / 4];
    // SAFETY: the buffer is len bytes of u32s; any byte pattern is a u32.
    let bytes = unsafe { std::slice::from_raw_parts_mut(words.as_mut_ptr().cast::<u8>(), len) };
    f.read_exact(bytes)?;
    Ok(words)
}

fn load(path: &str, way: &str, workers: usize) -> Result<(Loaded, Value), Failed> {
    let mut t: BTreeMap<&'static str, f64> = BTreeMap::new();
    let t0 = Instant::now();
    let words = read_words(path)?;
    t.insert("read", ms_since(t0));
    let t1 = Instant::now();
    // the blobs' bounds: a walk of lengths only
    let nb = words[0] as usize;
    let mut spans = Vec::with_capacity(nb);
    let mut at = 1;
    for _ in 0..nb {
        let n = words[at] as usize;
        spans.push(at + 1..at + 1 + n);
        at += 1 + n;
    }
    assert_eq!(at, words.len());
    let weights: Vec<usize> = spans.iter().map(ExactSizeIterator::len).collect();
    let views: Vec<View> =
        par_ranges(split_by(&weights, workers), |r| r.map(|i| decode_blob(&words[spans[i].clone()])).collect::<Vec<_>>())
            .into_iter()
            .flatten()
            .collect();
    let (bases, totals) = bases_of(&views);
    t.insert("decode", ms_since(t1));
    let t2 = Instant::now();
    let (strs, recs, sides, maps, shard_index) = match way {
        "serial" => {
            let (a, b, c, d) = intern_serial(&views, &bases, totals);
            (a, b, c, d, Vec::new())
        }
        "sharded" => intern_sharded(&views, &bases, totals, workers, &mut t),
        _ => return Err(format!("no way {way}").into()),
    };
    t.insert("intern", ms_since(t2));
    let t3 = Instant::now();
    let pages = build_pages(&views, &bases, &maps, workers);
    t.insert("build", ms_since(t3));
    let t4 = Instant::now();
    drop(maps);
    drop(views);
    drop(words);
    t.insert("drop_input", ms_since(t4));
    let total = ms_since(t0);
    let items: usize = pages.iter().map(|p| p.recs.len()).sum();
    let lookups: usize = totals.iter().sum();
    let line = json!({ "way": way, "workers": workers, "items": items, "pages": pages.len(), "total_ms": total, "ms": t,
                       "lookups": lookups, "distinct": { "strs": strs.len(), "lines": recs[0].len(), "props": recs[1].len(),
                       "lists": recs[2].len(), "sockets": recs[3].len(),
                       "sides": sides.iter().map(Tab::len).collect::<Vec<_>>() } });
    Ok((Loaded { strs, recs, sides, shard_index, pages }, line))
}

// ---- the oracle of a load: the loaded form decodes as the form built directly ---------------------

fn typed_side<T: std::fmt::Debug + Clone + PartialEq>(direct: &Side<T>, loaded: &Tab<u8>) -> Result<Side<T>, Failed> {
    let by_text: HashMap<String, &T> = direct.items.iter().map(|t| (format!("{t:?}"), t)).collect();
    let mut items = Vec::with_capacity(loaded.len());
    for i in 0..loaded.len() as u32 {
        let text = std::str::from_utf8(loaded.get(i))?;
        items.push((*by_text.get(text).ok_or("a loaded side value the direct form lacks")?).clone());
    }
    Ok(Side { items, index: Index::new() })
}

fn recs_of(t: &Tab<u32>) -> Recs {
    Recs { words: t.data.clone(), offs: t.offs.clone(), index: Index::new() }
}

/// The loaded form as the prototype's `Norm`: its own tables, with the
/// side values made typed again through the direct form's.
fn as_norm(l: &Loaded, direct: &Tables) -> Result<Norm, Failed> {
    let t = Tables {
        strs: Strs { bytes: l.strs.data.clone(), offs: l.strs.offs.clone(), role: l.strs.role.clone(), index: Index::new() },
        lines: recs_of(&l.recs[0]),
        props: recs_of(&l.recs[1]),
        lists: recs_of(&l.recs[2]),
        sockets: recs_of(&l.recs[3]),
        unread: typed_side(&direct.unread, &l.sides[0])?,
        places: typed_side(&direct.places, &l.sides[1])?,
        classes: typed_side(&direct.classes, &l.sides[2])?,
        categories: typed_side(&direct.categories, &l.sides[3])?,
        prices: typed_side(&direct.prices, &l.sides[4])?,
        sites: typed_side(&direct.sites, &l.sides[5])?,
    };
    Ok(Norm { t, pages: l.pages.clone() })
}

/// Every item of the two forms decoded and compared, part by part; and the
/// tables' indexes checked: each value is found under its own hash.
fn same_forms(a: &Norm, b: &Norm, l: &Loaded) -> Value {
    let mut compared = 0usize;
    let mut unequal: BTreeMap<&str, usize> = BTreeMap::new();
    let pages_equal = a.pages.len() == b.pages.len();
    for (pa, pb) in a.pages.iter().zip(&b.pages) {
        if pa.recs.len() != pb.recs.len() {
            *unequal.entry("page_len").or_default() += 1;
            continue;
        }
        for k in 0..pa.recs.len() {
            let x = decode(&a.t, pa, k);
            let y = decode(&b.t, pb, k);
            for (name, same) in [
                ("item", x.item == y.item),
                ("place", x.place == y.place),
                ("class", x.class == y.class),
                ("category", x.category == y.category),
                ("price", x.price == y.price),
                ("site", x.site == y.site),
            ] {
                if !same {
                    *unequal.entry(name).or_default() += 1;
                }
            }
            compared += 1;
        }
    }
    // the indexes: every distinct value found again by its hash, as itself
    let mut index_misses = 0usize;
    let find = |ix: &Index, tab_hash: &[u64], id: u32| ix.find(tab_hash[id as usize], |x| x == id).is_some();
    let ixs = |j: usize| -> Vec<&Index> {
        if l.shard_index.is_empty() {
            match j {
                0 => vec![&l.strs.index],
                _ => vec![&l.recs[j - 1].index],
            }
        } else {
            l.shard_index[j].iter().collect()
        }
    };
    for j in 0..5 {
        let hash = if j == 0 { &l.strs.hash } else { &l.recs[j - 1].hash };
        let ix = ixs(j);
        for id in 0..hash.len() as u32 {
            if !ix.iter().any(|i| find(i, hash, id)) {
                index_misses += 1;
            }
        }
    }
    // distinctness: no two ids of one table hold one value
    let mut dup = 0usize;
    let mut seen: HashMap<&[u8], ()> = HashMap::new();
    for id in 0..l.strs.len() as u32 {
        if seen.insert(l.strs.get(id), ()).is_some() {
            dup += 1;
        }
    }
    json!({ "pages_equal": pages_equal, "compared": compared, "unequal_by_part": unequal, "index_misses": index_misses,
            "duplicate_strings": dup, "strings": [a.t.strs.len(), b.t.strs.len()], "lines": [a.t.lines.len(), b.t.lines.len()] })
}

fn main() -> Result<(), Failed> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "spike-keptload write <store-dir> <out-file> [--x23 <file>] \
                 | load <file> --way serial|sharded --workers N [--verify <store-dir> [--x23]]";
    match args.first().map(String::as_str) {
        Some("write") => {
            let dir = args.get(1).ok_or(usage)?;
            let file = args.get(2).ok_or(usage)?;
            let (path, intent) = opened(dir)?;
            let store = Store::open_read_only(&path)?;
            let realm = Realm::parse("pc")?;
            let corpus = Corpus::load_of(&store, &intent, Some(&realm), Membership::Live)?;
            let items = corpus.items();
            let norm = build(items, true);
            out(json!({ "step": "oracle_direct", "result": oracle(&norm, items) }));
            let t = Instant::now();
            let mut w = write_blobs(&norm, file)?;
            w["write_ms"] = json!(ms_since(t));
            out(json!({ "step": "blobs", "world": dir, "r": w }));
            if let Some(x23) = arg(&args, "--x23") {
                let big = replicate(&norm, 23);
                let w = write_blobs(&big, &x23)?;
                out(json!({ "step": "blobs", "world": "owner x23", "r": w }));
            }
        }
        Some("load") => {
            let file = args.get(1).ok_or(usage)?;
            let way = arg(&args, "--way").unwrap_or_else(|| "serial".to_string());
            let workers: usize = arg(&args, "--workers").map_or(Ok(1), |r| r.parse())?;
            let (loaded, line) = load(file, &way, workers)?;
            out(json!({ "step": "load", "file": file, "r": line }));
            if let Some(dir) = arg(&args, "--verify") {
                let (path, intent) = opened(&dir)?;
                let store = Store::open_read_only(&path)?;
                let realm = Realm::parse("pc")?;
                let corpus = Corpus::load_of(&store, &intent, Some(&realm), Membership::Live)?;
                let items = corpus.items();
                let mut direct = build(items, true);
                let x23 = args.iter().any(|a| a == "--x23");
                if x23 {
                    direct = replicate(&direct, 23);
                }
                let mine = as_norm(&loaded, &direct.t)?;
                out(json!({ "step": "verify_forms", "r": same_forms(&direct, &mine, &loaded) }));
                if !x23 {
                    out(json!({ "step": "verify_items", "r": oracle(&mine, items) }));
                }
            }
        }
        _ => return Err(usage.into()),
    }
    Ok(())
}
