//! Spike (throwaway): a normalised corpus. Tables shared by the corpus
//! (strings, whole lines, whole properties, small lists, and the side
//! values a `Held` carries), and one immutable page per location: a
//! fixed record per item and a variable part of ids. Never in the gate.
//!
//! ```sh
//! spike-pages build <store-dir> <out-file> [--x23 <out-file>] [--runs N] [--skip-asks]
//! spike-pages read <file> [--reloads N] [--hold-old] [--hold]
//! ```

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
use acquisition_search::{Category, Classed, Corpus, Priced, Realm, Request};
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

// ---- accounting ---------------------------------------------------------------------------------

fn accounting(n: &Norm, items: usize) -> Value {
    let t = &n.t;
    let recs: usize = n.pages.iter().map(|p| p.recs.len() * W * 4).sum();
    let var: usize = n.pages.iter().map(|p| p.var.len() * 4).sum();
    // Arc's two counts + the Page struct; the Vec of Arcs
    let page_over = n.pages.len() * (16 + std::mem::size_of::<Page>()) + n.pages.capacity() * 8;
    let three = |name: &str, b: [usize; 3]| json!({ "part": name, "data": b[0], "offs": b[1], "index": b[2] });
    let side = |name: &str, len: usize, size: usize, text: usize, index: usize| {
        json!({ "part": name, "distinct": len, "inline": len * size, "heap_as_debug_text": text, "index": index })
    };
    let mut rows = vec![
        json!({ "part": "pages.fixed", "data": recs }),
        json!({ "part": "pages.var", "data": var }),
        json!({ "part": "pages.overhead", "data": page_over, "pages": n.pages.len() }),
        three("strings", t.strs.bytes()),
        three("lines", t.lines.bytes()),
        three("props", t.props.bytes()),
        three("lists", t.lists.bytes()),
        three("sockets", t.sockets.bytes()),
        side("unread", t.unread.items.len(), std::mem::size_of::<Unread>(), t.unread.text_bytes(), t.unread.index.bytes()),
        side("places", t.places.items.len(), std::mem::size_of::<Place>(), t.places.text_bytes(), t.places.index.bytes()),
        side("classes", t.classes.items.len(), std::mem::size_of::<Classed>(), t.classes.text_bytes(), t.classes.index.bytes()),
        side("categories", t.categories.items.len(), std::mem::size_of::<Category>(), t.categories.text_bytes(), t.categories.index.bytes()),
        side("prices", t.prices.items.len(), std::mem::size_of::<Priced>(), t.prices.text_bytes(), t.prices.index.bytes()),
        side("sites", t.sites.items.len(), std::mem::size_of::<Sited>(), t.sites.text_bytes(), t.sites.index.bytes()),
    ];
    let mut total = 0usize;
    for r in &mut rows {
        let sum: usize = ["data", "offs", "index", "inline", "heap_as_debug_text"]
            .iter()
            .filter_map(|k| r.get(*k).and_then(Value::as_u64))
            .map(|x| x as usize)
            .sum();
        total += sum;
        r["bytes"] = json!(sum);
        r["per_item"] = json!(sum as f64 / items as f64);
    }
    let mut roles = serde_json::Map::new();
    for (name, r) in [("header", R_HEADER), ("row", R_ROW), ("rarity", R_RARITY), ("template", R_TEMPLATE), ("none", 0)] {
        let (mut k, mut b) = (0usize, 0usize);
        for s in 0..t.strs.len() {
            let role = t.strs.role[s];
            if (r == 0 && role == 0) || role & r != 0 {
                k += 1;
                b += t.strs.raw(s as u32).len();
            }
        }
        roles.insert(name.to_string(), json!({ "strings": k, "bytes": b }));
    }
    let mut fields = serde_json::Map::new();
    for (name, at) in [("name", NAME), ("typeline", TYPELINE), ("base", BASE), ("icon", ICON), ("note", NOTE), ("descr", DESCR), ("item_level", ITEM_LEVEL), ("requires", REQUIRES)] {
        let mut seen = std::collections::HashSet::new();
        for p in &n.pages {
            for r in p.recs.iter() {
                if r[at] != NONE {
                    seen.insert(r[at]);
                }
            }
        }
        let b: usize = seen.iter().map(|s| t.strs.raw(*s).len()).sum();
        fields.insert(name.to_string(), json!({ "distinct": seen.len(), "bytes": b }));
    }
    roles.insert("fields".to_string(), json!(fields));
    json!({ "items": items, "pages": n.pages.len(), "strings": t.strs.len(), "roles": roles, "lines": t.lines.len(),
            "props": t.props.len(), "lists": t.lists.len(), "socket_lists": t.sockets.len(),
            "total": total, "per_item": total as f64 / items as f64, "rows": rows })
}

// ---- the asks over the normal form --------------------------------------------------------------

/// Page ranges of about equal items, one a worker.
fn split(n: &Norm, workers: usize) -> Vec<Range<usize>> {
    let total: usize = n.pages.iter().map(|p| p.recs.len()).sum();
    let mut out = Vec::new();
    let mut start = 0;
    let mut seen = 0;
    for (i, p) in n.pages.iter().enumerate() {
        seen += p.recs.len();
        if seen * workers >= total * (out.len() + 1) && out.len() + 1 < workers {
            out.push(start..i + 1);
            start = i + 1;
        }
    }
    out.push(start..n.pages.len());
    out
}

fn par<R: Send>(n: &Norm, workers: usize, f: impl Fn(Range<usize>) -> R + Sync) -> Vec<R> {
    if workers == 1 {
        return vec![f(0..n.pages.len())];
    }
    let parts = split(n, workers);
    std::thread::scope(|s| {
        let hs: Vec<_> = parts.into_iter().map(|r| s.spawn(|| f(r))).collect();
        hs.into_iter().map(|h| h.join().expect("worker")).collect()
    })
}

struct Bits(Vec<u64>);
impl Bits {
    fn new(n: usize) -> Bits {
        Bits(vec![0; n.div_ceil(64)])
    }
    fn set(&mut self, i: u32) {
        self.0[(i / 64) as usize] |= 1 << (i % 64);
    }
    fn has(&self, i: u32) -> bool {
        i != NONE && self.0[(i / 64) as usize] >> (i % 64) & 1 == 1
    }
}

/// A filter's answer: matched, and the first ten as (page, record).
fn filter(n: &Norm, workers: usize, test: impl Fn(&Page, &Rec) -> bool + Sync) -> (usize, Vec<(usize, usize)>) {
    let parts = par(n, workers, |r| {
        let mut count = 0usize;
        let mut first = Vec::new();
        for pi in r {
            let page = &n.pages[pi];
            for (k, rec) in page.recs.iter().enumerate() {
                if test(page, rec) {
                    count += 1;
                    if first.len() < 10 {
                        first.push((pi, k));
                    }
                }
            }
        }
        (count, first)
    });
    let mut count = 0;
    let mut first = Vec::new();
    for (c, f) in parts {
        count += c;
        for x in f {
            if first.len() < 10 {
                first.push(x);
            }
        }
    }
    (count, first)
}

const LIFE: &str = "# to maximum Life";

static RESOLVE_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The strings of `role` where `test` holds, split over `workers`.
fn resolve_strs(t: &Tables, workers: usize, role: u8, test: impl Fn(&str) -> bool + Sync) -> Bits {
    let n = t.strs.len();
    let chunk = (n.div_ceil(workers)).div_ceil(64) * 64;
    let run = |r: Range<usize>| {
        let mut words = vec![0u64; r.len().div_ceil(64)];
        for s in r.clone() {
            if t.strs.role[s] & role != 0 && test(t.strs.get(s as u32)) {
                let k = s - r.start;
                words[k / 64] |= 1 << (k % 64);
            }
        }
        words
    };
    let ranges: Vec<Range<usize>> = (0..workers).map(|w| (w * chunk).min(n)..((w + 1) * chunk).min(n)).collect();
    let parts: Vec<Vec<u64>> = if workers == 1 {
        vec![run(0..n)]
    } else {
        std::thread::scope(|sc| {
            let hs: Vec<_> = ranges.iter().cloned().map(|r| sc.spawn(move || run(r))).collect();
            hs.into_iter().map(|h| h.join().expect("worker")).collect()
        })
    };
    let mut bits = Bits::new(n);
    let mut at = 0;
    for p in parts {
        for w in p {
            if at < bits.0.len() {
                bits.0[at] = w;
            }
            at += 1;
        }
    }
    bits
}

/// Each line's arg1 of the named template (whole or a row), as the ask reads it.
fn resolve_line(t: &Tables, workers: usize, template: &str) -> Vec<Option<Option<f64>>> {
    let want = resolve_strs(t, workers, R_TEMPLATE, |s| s.eq_ignore_ascii_case(template));
    let want = |s: u32| want.has(s);
    (0..t.lines.len() as u32)
        .map(|l| {
            let w = t.lines.get(l);
            let lv = line_view(w);
            let (whole, rows) = line_first(w);
            if want(lv.template) {
                return Some(whole.flatten());
            }
            for (rt, first) in rows {
                if want(rt) {
                    return Some(first.flatten());
                }
            }
            None
        })
        .collect()
}


fn ids_of(n: &Norm, first: &[(usize, usize)]) -> Vec<String> {
    first.iter().map(|(p, k)| item_id(&n.t, &n.pages[*p].recs[*k])).collect()
}

fn total_rows() -> Vec<(String, f64)> {
    let table: toml::Value = toml::from_str(acquisition_search::totals::TOTALS_TABLE_TOML).expect("toml");
    let mut out = Vec::new();
    for t in table["total"].as_array().expect("totals") {
        if t["name"].as_str() == Some("total_ele_res") {
            for r in t["rows"].as_array().expect("rows") {
                assert_eq!(r["slot"].as_str(), Some("arg1"));
                out.push((r["template"].as_str().expect("t").to_string(), r["weight"].as_integer().expect("w") as f64));
            }
        }
    }
    out
}

/// One ask: its result as (matched, first ten ids) or a count table.
fn ask(n: &Norm, name: &str, workers: usize, totals: &[(String, f64)]) -> Value {
    let t = &n.t;
    match name {
        "empty" => {
            let (c, f) = filter(n, workers, |_, _| true);
            json!({ "matched": c, "first": ids_of(n, &f) })
        }
        "facts" => {
            let t0 = Instant::now();
            let rare = resolve_strs(t, workers, R_RARITY, |s| s.eq_ignore_ascii_case("rare"));
            RESOLVE_NS.store(t0.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
            let (c, f) = filter(n, workers, |_, r| rare.has(r[RARITY]) && r[ILVL] != NO_I32 && (r[ILVL] as i32) >= 84);
            json!({ "matched": c, "first": ids_of(n, &f) })
        }
        "line" => {
            let t0 = Instant::now();
            let life = resolve_line(t, workers, LIFE);
            RESOLVE_NS.store(t0.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
            let ok: Vec<bool> = life.iter().map(|v| matches!(v, Some(Some(x)) if *x >= 90.0)).collect();
            let (c, f) = filter(n, workers, |p, r| var_of(p, r).lines.iter().any(|l| ok[*l as usize]));
            json!({ "matched": c, "first": ids_of(n, &f) })
        }
        "sorted" => {
            let t0 = Instant::now();
            let life = resolve_line(t, workers, LIFE);
            RESOLVE_NS.store(t0.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
            let val: Vec<f64> = life.iter().map(|v| v.flatten().unwrap_or(f64::NAN)).collect();
            let parts = par(n, workers, |r| {
                let mut count = 0usize;
                let mut top: Vec<(f64, usize, usize)> = Vec::new();
                for pi in r {
                    let page = &n.pages[pi];
                    for (k, rec) in page.recs.iter().enumerate() {
                        let mut best = f64::NAN;
                        for l in var_of(page, rec).lines {
                            let x = val[*l as usize];
                            if x >= 90.0 && !(x <= best) {
                                best = x;
                            }
                        }
                        if !best.is_nan() {
                            count += 1;
                            if top.len() < 10 || best > top[top.len() - 1].0 {
                                let at = top.partition_point(|e| e.0 >= best);
                                top.insert(at, (best, pi, k));
                                top.truncate(10);
                            }
                        }
                    }
                }
                (count, top)
            });
            let mut count = 0;
            let mut all = Vec::new();
            for (c, t) in parts {
                count += c;
                all.extend(t);
            }
            // descending by value; ties in corpus order (stable over pages in order)
            all.sort_by(|a, b| b.0.total_cmp(&a.0).then((a.1, a.2).cmp(&(b.1, b.2))));
            all.truncate(10);
            let first: Vec<(usize, usize)> = all.iter().map(|e| (e.1, e.2)).collect();
            json!({ "matched": count, "first": ids_of(n, &first),
                    "values": all.iter().map(|e| e.0).collect::<Vec<_>>() })
        }
        "pattern" => {
            let t0 = Instant::now();
            let re = regex::RegexBuilder::new("explo(de|sion)s?").case_insensitive(true).build().expect("re");
            let whole = resolve_strs(t, workers, R_HEADER, |s| re.is_match(s));
            let rows = resolve_strs(t, workers, R_ROW, |s| s.split('\n').any(|row| re.is_match(row)));
            let mut props = Bits::new(t.props.len());
            for p in 0..t.props.len() as u32 {
                if rows.has(t.props.get(p)[2]) {
                    props.set(p);
                }
            }
            let mut lines = Bits::new(t.lines.len());
            for l in 0..t.lines.len() as u32 {
                if rows.has(line_view(t.lines.get(l)).text) {
                    lines.set(l);
                }
            }
            RESOLVE_NS.store(t0.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
            let (c, f) = filter(n, workers, |p, r| {
                whole.has(r[NAME])
                    || whole.has(r[TYPELINE])
                    || whole.has(r[BASE])
                    || rows.has(r[ITEM_LEVEL])
                    || rows.has(r[REQUIRES])
                    || {
                        let v = var_of(p, r);
                        v.props.iter().any(|x| props.has(*x)) || v.lines.iter().any(|x| lines.has(*x))
                    }
            });
            json!({ "matched": c, "first": ids_of(n, &f) })
        }
        "priced" => {
            let priced: Vec<bool> = t.prices.items.iter().map(|p| matches!(p, Priced::Is(_))).collect();
            let (c, f) = filter(n, workers, |_, r| priced[r[PRICE] as usize]);
            json!({ "matched": c, "first": ids_of(n, &f) })
        }
        "counted" => {
            let parts = par(n, workers, |r| {
                let mut counts = vec![0usize; t.classes.items.len()];
                for pi in r {
                    for rec in n.pages[pi].recs.iter() {
                        counts[rec[CLASS] as usize] += 1;
                    }
                }
                counts
            });
            let mut by_class = vec![0usize; t.classes.items.len()];
            for p in parts {
                for (a, b) in by_class.iter_mut().zip(p) {
                    *a += b;
                }
            }
            let mut names: BTreeMap<String, usize> = BTreeMap::new();
            let mut undecided = 0;
            for (c, k) in t.classes.items.iter().zip(by_class) {
                let ns = c.names();
                if ns.is_empty() {
                    undecided += k;
                }
                for name in ns {
                    *names.entry(name.to_string()).or_default() += k;
                }
            }
            json!({ "classes": names, "undecided": undecided })
        }
        "total" => {
            let t0 = Instant::now();
            let want: HashMap<&str, f64> = totals.iter().map(|(t, w)| (t.as_str(), *w)).collect();
            let skip = |s: u32| matches!(t.strs.get(s), "crucible" | "utility");
            // each line: contribution, incomplete, and whether it contributes at all
            let per: Vec<(f64, bool, bool)> = (0..t.lines.len() as u32)
                .map(|l| {
                    let w = t.lines.get(l);
                    let lv = line_view(w);
                    if skip(lv.source) {
                        return (0.0, false, false);
                    }
                    let (whole, rows) = line_first(w);
                    let mut c = (0.0, false, false);
                    if let Some(wt) = want.get(t.strs.get(lv.template)) {
                        match whole.flatten() {
                            Some(x) => c = (c.0 + x * wt, c.1, true),
                            None => c = (c.0, true, true),
                        }
                    }
                    for (rt, first) in rows {
                        if let Some(wt) = want.get(t.strs.get(rt)) {
                            match first.flatten() {
                                Some(x) => c = (c.0 + x * wt, c.1, true),
                                None => c = (c.0, true, true),
                            }
                        }
                    }
                    c
                })
                .collect();
            RESOLVE_NS.store(t0.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
            let (c, f) = filter(n, workers, |p, r| {
                let mut sum = 0.0;
                let mut any = false;
                for l in var_of(p, r).lines {
                    let (x, inc, yes) = per[*l as usize];
                    if inc {
                        return false;
                    }
                    if yes {
                        any = true;
                        sum += x;
                    }
                }
                any && sum >= 80.0
            });
            json!({ "matched": c, "first": ids_of(n, &f) })
        }
        _ => json!({ "error": name }),
    }
}

const ASKS: [&str; 8] = ["empty", "facts", "line", "pattern", "counted", "priced", "sorted", "total"];

fn crate_asks() -> Vec<(&'static str, Value)> {
    let life = format!("\"{LIFE}\"");
    let rows = |text: &str| json!({ "query": { "text": text }, "view": { "rows": { "limit": 10 } } });
    vec![
        ("empty", rows("")),
        ("line", rows(&format!("{life}>=90"))),
        ("total", rows("pseudo.total_ele_res>=80")),
        ("facts", rows("rarity=rare ilvl>=84")),
        ("pattern", rows("text~\"explo(de|sion)s?\"")),
        ("counted", json!({ "query": { "text": "" }, "view": { "counts": { "keys": ["class"], "limit": 1000 } } })),
        ("priced", rows("has:priced")),
        (
            "sorted",
            json!({ "query": { "text": format!("{life}>=90") },
                    "view": { "rows": { "limit": 10, "sort": format!("line({life}).arg1"), "desc": true } } }),
        ),
    ]
}

fn request(ask: &Value) -> Result<Request, Failed> {
    let mut r = ask.clone();
    r["scope"] = json!({ "realm": "pc", "membership": Membership::Live.as_str() });
    Ok(serde_json::from_value(r)?)
}

/// The crate's own answer for each ask: matched and first ten ids, and
/// for `counted` the class table.
fn crate_answers(corpus: &Corpus) -> Result<HashMap<&'static str, Value>, Failed> {
    let mut out = HashMap::new();
    for (name, a) in crate_asks() {
        let ans = acquisition_search::answer(corpus, &request(&a)?)?;
        let v = if name == "counted" {
            let view = serde_json::to_value(&ans.view)?;
            let mut classes = BTreeMap::new();
            let mut extra = json!(null);
            if let Some(tables) = view.pointer("/counts/tables").and_then(Value::as_array) {
                for row in tables[0]["buckets"].as_array().cloned().unwrap_or_default() {
                    if let (Some(v), Some(c)) = (row["value"].as_str(), row["count"].as_u64()) {
                        classes.insert(v.to_string(), c as usize);
                    }
                }
                extra = tables[0].clone();
                extra["buckets"] = json!(null);
            }
            json!({ "classes": classes, "matched": ans.total.matched, "undecided": ans.total.undecided.count, "table_rest": extra })
        } else {
            json!({ "matched": ans.total.matched, "undecided": ans.total.undecided.count,
                    "first": ans.rows.iter().map(|r| r.id.clone()).collect::<Vec<_>>() })
        };
        out.insert(name, v);
    }
    Ok(out)
}

fn ms_since(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

fn timed(n: &Norm, name: &str, workers: usize, runs: usize, totals: &[(String, f64)]) -> (Value, Value) {
    let first = ask(n, name, workers, totals);
    let mut times = Vec::new();
    let mut resolves = Vec::new();
    for _ in 0..runs {
        RESOLVE_NS.store(0, std::sync::atomic::Ordering::Relaxed);
        let t = Instant::now();
        let v = ask(n, name, workers, totals);
        times.push(ms_since(t));
        resolves.push(RESOLVE_NS.load(std::sync::atomic::Ordering::Relaxed) as f64 / 1e6);
        assert_eq!(v, first, "two answers of one ask differ");
    }
    times.sort_by(f64::total_cmp);
    resolves.sort_by(f64::total_cmp);
    (json!({ "median": times[runs / 2], "min": times[0], "max": times[runs - 1], "runs": runs,
             "resolve_median": resolves[runs / 2] }), first)
}

// ---- the file -----------------------------------------------------------------------------------

struct Out(Vec<u8>);
impl Out {
    fn u32(&mut self, x: u32) {
        self.0.extend_from_slice(&x.to_le_bytes());
    }
    fn words(&mut self, w: &[u32]) {
        self.u32(w.len() as u32);
        for x in w {
            self.u32(*x);
        }
    }
    fn bytes(&mut self, b: &[u8]) {
        self.u32(b.len() as u32);
        self.0.extend_from_slice(b);
    }
}

/// The side tables go to the file as their Debug text: the crate's types
/// cannot be built from outside it (Category, a price), so the reader
/// holds these as bytes (said in the report).
fn side_out<T: std::fmt::Debug>(o: &mut Out, s: &Side<T>) {
    let mut text = Vec::new();
    let mut offs = vec![0u32];
    for t in &s.items {
        text.extend_from_slice(format!("{t:?}").as_bytes());
        offs.push(text.len() as u32);
    }
    o.bytes(&text);
    o.words(&offs);
    o.words(&s.index.slots);
}

fn write_file(n: &Norm, path: &str) -> Result<usize, Failed> {
    let mut o = Out(Vec::new());
    let t = &n.t;
    o.bytes(&t.strs.bytes);
    o.words(&t.strs.offs);
    o.bytes(&t.strs.role);
    o.words(&t.strs.index.slots);
    for r in [&t.lines, &t.props, &t.lists, &t.sockets] {
        o.words(&r.words);
        o.words(&r.offs);
        o.words(&r.index.slots);
    }
    side_out(&mut o, &t.unread);
    side_out(&mut o, &t.places);
    side_out(&mut o, &t.classes);
    side_out(&mut o, &t.categories);
    side_out(&mut o, &t.prices);
    side_out(&mut o, &t.sites);
    o.u32(n.pages.len() as u32);
    for p in &n.pages {
        o.u32(p.place);
        o.u32(p.recs.len() as u32);
        for r in p.recs.iter() {
            for x in r {
                o.u32(*x);
            }
        }
        o.words(&p.var);
    }
    std::fs::write(path, &o.0)?;
    Ok(o.0.len())
}

/// What the fresh process holds: the tables as read, side tables as bytes.
#[allow(dead_code)]
struct ReadForm {
    strs: (Vec<u8>, Vec<u32>, Vec<u8>, Vec<u32>),
    recs: Vec<(Vec<u32>, Vec<u32>, Vec<u32>)>,
    sides: Vec<(Vec<u8>, Vec<u32>, Vec<u32>)>,
    pages: Vec<Arc<Page>>,
}

/// The file streamed through a 1 MiB buffer: no whole-file copy is held.
struct In(std::io::BufReader<std::fs::File>);
impl In {
    fn u32(&mut self) -> u32 {
        let mut b = [0u8; 4];
        std::io::Read::read_exact(&mut self.0, &mut b).expect("read");
        u32::from_le_bytes(b)
    }
    fn words(&mut self) -> Vec<u32> {
        let n = self.u32() as usize;
        let mut v = vec![0u32; n];
        self.fill(&mut v);
        v
    }
    fn fill(&mut self, v: &mut [u32]) {
        let mut b = [0u8; 4096];
        let mut at = 0;
        while at < v.len() {
            let k = (v.len() - at).min(1024);
            std::io::Read::read_exact(&mut self.0, &mut b[..k * 4]).expect("read");
            for j in 0..k {
                v[at + j] = u32::from_le_bytes(b[j * 4..j * 4 + 4].try_into().expect("4"));
            }
            at += k;
        }
    }
    fn bytes(&mut self) -> Vec<u8> {
        let n = self.u32() as usize;
        let mut v = vec![0u8; n];
        std::io::Read::read_exact(&mut self.0, &mut v).expect("read");
        v
    }
}

fn read_file(path: &str) -> Result<ReadForm, Failed> {
    let mut i = In(std::io::BufReader::with_capacity(1 << 20, std::fs::File::open(path)?));
    let strs = (i.bytes(), i.words(), i.bytes(), i.words());
    let recs = (0..4).map(|_| (i.words(), i.words(), i.words())).collect();
    let sides = (0..6).map(|_| (i.bytes(), i.words(), i.words())).collect();
    let np = i.u32() as usize;
    let mut pages = Vec::with_capacity(np);
    for _ in 0..np {
        let place = i.u32();
        let nr = i.u32() as usize;
        let mut recs: Vec<Rec> = vec![[0; W]; nr];
        for r in recs.iter_mut() {
            i.fill(r);
        }
        let var = i.words();
        pages.push(Arc::new(Page { place, recs: recs.into_boxed_slice(), var: var.into_boxed_slice() }));
    }
    let mut rest = [0u8; 1];
    assert_eq!(std::io::Read::read(&mut i.0, &mut rest)?, 0, "the file has bytes past the form");
    Ok(ReadForm { strs, recs, sides, pages })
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

fn time_asks(n: &Norm, label: &str, runs: usize, totals: &[(String, f64)], expect: &dyn Fn(&str, &Value) -> Value) {
    for name in ASKS {
        for workers in [1usize, 4] {
            let (spread, result) = timed(n, name, workers, runs, totals);
            let check = expect(name, &result);
            let items: usize = n.pages.iter().map(|p| p.recs.len()).sum();
            let ns = spread["median"].as_f64().unwrap_or(0.0) * 1e6 / items as f64;
            out(json!({ "world": label, "ask": name, "workers": workers, "ms": spread, "ns_an_item": ns, "check": check,
                        "result": if name == "counted" { json!("(table)") } else { result } }));
        }
    }
}

fn main() -> Result<(), Failed> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "spike-pages build <store-dir> <out-file> [--x23 <file>] | read <file> [--reloads N] [--hold-old] [--hold]";
    match args.first().map(String::as_str) {
        Some("build") => {
            let dir = args.get(1).ok_or(usage)?;
            let file = args.get(2).ok_or(usage)?;
            let runs: usize = arg(&args, "--runs").map_or(Ok(11), |r| r.parse())?;
            let (path, intent) = opened(dir)?;
            let store = Store::open_read_only(&path)?;
            let realm = Realm::parse("pc")?;
            let t = Instant::now();
            let corpus = Corpus::load_of(&store, &intent, Some(&realm), Membership::Live)?;
            out(json!({ "step": "load", "items": corpus.items().len(), "ms": ms_since(t) }));
            let skip_asks = args.iter().any(|a| a == "--skip-asks");
            let theirs = if skip_asks { HashMap::new() } else { crate_answers(&corpus)? };
            out(json!({ "step": "crate_answers", "answers": theirs }));
            let items = corpus.items();
            let t = Instant::now();
            let interned = build(items, false);
            let intern_ms = ms_since(t);
            drop(interned);
            let t = Instant::now();
            let norm = build(items, true);
            let full_ms = ms_since(t);
            out(json!({ "step": "build", "intern_only_ms": intern_ms, "full_ms": full_ms, "rest_ms": full_ms - intern_ms }));
            let t = Instant::now();
            let o = oracle(&norm, items);
            out(json!({ "step": "oracle", "result": o, "ms": ms_since(t) }));
            let n_items = items.len();
            out(json!({ "step": "accounting", "world": dir, "a": accounting(&norm, n_items) }));
            let bytes = write_file(&norm, file)?;
            out(json!({ "step": "file", "path": file, "bytes": bytes, "per_item": bytes as f64 / n_items as f64 }));
            drop(corpus);
            drop(store);
            let totals = total_rows();
            let label = std::path::Path::new(dir).file_name().and_then(|f| f.to_str()).unwrap_or("world").to_string();
            if !skip_asks {
                let theirs2 = theirs.clone();
                time_asks(&norm, &label, runs, &totals, &|name, mine| {
                    let want = &theirs2[name];
                    if name == "counted" {
                        json!({ "equal": want["classes"] == mine["classes"] })
                    } else {
                        json!({ "matched_equal": want["matched"] == mine["matched"], "first_equal": want["first"] == mine["first"],
                                "theirs": want["matched"], "mine": mine["matched"] })
                    }
                });
            }
            if let Some(x23) = arg(&args, "--x23") {
                let t = Instant::now();
                let big = replicate(&norm, 23);
                out(json!({ "step": "replicate", "ms": ms_since(t) }));
                let nb: usize = big.pages.iter().map(|p| p.recs.len()).sum();
                out(json!({ "step": "accounting", "world": "owner x23", "a": accounting(&big, nb) }));
                let bytes = write_file(&big, &x23)?;
                out(json!({ "step": "file", "path": x23, "bytes": bytes, "per_item": bytes as f64 / nb as f64 }));
                if !skip_asks {
                    let base: HashMap<&str, Value> = ASKS.iter().map(|a| (*a, ask(&norm, a, 1, &totals))).collect();
                    time_asks(&big, "owner x23", runs, &totals, &|name, mine| {
                        let b = &base[name];
                        if name == "counted" {
                            let scaled: BTreeMap<String, u64> = b["classes"].as_object().expect("o").iter()
                                .map(|(k, v)| (k.clone(), v.as_u64().unwrap_or(0) * 23)).collect();
                            json!({ "equal_23x": json!(scaled) == mine["classes"] })
                        } else {
                            let m = b["matched"].as_u64().unwrap_or(0) * 23;
                            json!({ "matched_23x": json!(m) == mine["matched"],
                                    "first_equal_owner": if name == "sorted" { json!("n/a: ties across copies") } else { json!(b["first"] == mine["first"]) } })
                        }
                    });
                }
            }
        }
        Some("read") => {
            let file = args.get(1).ok_or(usage)?;
            let reloads: usize = arg(&args, "--reloads").map_or(Ok(0), |r| r.parse())?;
            let hold = args.iter().any(|a| a == "--hold");
            let hold_old = args.iter().any(|a| a == "--hold-old");
            checkpoint(hold, "baseline", json!({}));
            let t = Instant::now();
            let mut form = Some(read_file(file)?);
            let items: usize = form.as_ref().map_or(0, |f| f.pages.iter().map(|p| p.recs.len()).sum());
            checkpoint(hold, "read", json!({ "ms": ms_since(t), "items": items }));
            for k in 0..reloads {
                let t = Instant::now();
                if hold_old {
                    let next = read_file(file)?;
                    form = Some(next);
                } else {
                    form = None;
                    form = Some(read_file(file)?);
                }
                checkpoint(hold, "reload", json!({ "k": k + 1, "ms": ms_since(t) }));
            }
            drop(form);
        }
        _ => return Err(usage.into()),
    }
    Ok(())
}
