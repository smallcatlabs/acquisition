//! The kept form: the bytes a reader keeps of what it derived from a
//! location's rows, its codec, and the key the bytes are found by, so
//! that the next reader decodes them and derives nothing (C98: what is
//! kept is found only by a key equal to everything it was derived
//! from). `corpus.rs` reads through it (`gather_kept`); the store holds
//! the bytes and never reads them (`acquisition_store::derived`).
//!
//! - **Each type keeps itself, in the module that defines it.** A struct
//!   is kept by `keep_struct!`, which names every field once: the
//!   encoder destructures the struct with no `..` and the decoder builds
//!   it by a literal, so a field added to the struct fails to compile
//!   until it is kept. A fieldless enum is kept by `keep_enum!`, whose
//!   encoder is an exhaustive match. An enum that carries values writes
//!   its own two matches.
//! - **Nothing here is a format anyone else reads.** The bytes are found
//!   only by a key that includes this build's name
//!   (`ACQ_SEARCH_BUILD`), which digests these sources: a change to any
//!   encoder is another key, and the old bytes are never decoded. So
//!   there is no version, no field tag and no skipping.
//! - **Bytes that do not decode are a miss, never an error and never a
//!   panic** (C47, malformed input is no panic): every read answers
//!   `None` at the first thing it cannot read; a count that the bytes
//!   left could not hold is refused, and one they could reserves no more
//!   than `MOST_RESERVED` elements before any is read; no value is
//!   followed deeper than its type goes; and a decode that leaves bytes
//!   over is a miss too.
//!
//! The encoding: an unsigned integer is LEB128; a signed one is zigzag
//! over that; a float is its eight bytes, so every value, a NaN's payload
//! included, comes back bit for bit; a text is its length and its UTF-8;
//! an option is one byte and then its value; a sequence is its count and
//! then its elements.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError, mpsc};

use crate::category::Category;
use crate::class::Classed;
use crate::corpus::ItemRef;
use crate::derive::Item;
use acquisition_store::corpus::Holding;

/// What is kept of one held item: what was derived from its row and its
/// body. Its place, its price and whatever else a corpus makes from the
/// header it was read under are made again at every load, the reason a
/// place adds to the item's unread (`corpus::tab_type_unread`) among
/// them: a listing changes it and moves no item row.
#[derive(Debug, Clone, PartialEq)]
pub struct Kept {
    pub(crate) item: Item,
    pub(crate) class: Classed,
    pub(crate) category: Category,
    /// The body's raw note, which the listing state prices from.
    pub(crate) note: Option<String>,
    pub(crate) note_unread: bool,
}

keep_struct!(Kept {
    item,
    class,
    category,
    note,
    note_unread,
});

impl Kept {
    /// What a held item holds of these: the item without the reason its
    /// place added.
    pub fn of(held: ItemRef<'_>) -> Kept {
        held.kept()
    }
}

/// The kind the search keeps a location's items under, beside the facts
/// (`acquisition_store::derived`).
pub const KIND: &str = "search.items";

/// A location's slot: its kind and its coordinate, each text behind its
/// length, so no two locations share one. A tab's coordinate carries its
/// league and a character's does not (`corpus::coordinate`), so a
/// character that moves league keeps its slot, and what is kept of it
/// there is replaced. A slot only says where a location's bytes replace
/// its last; what they are found by is the key.
pub(crate) fn slot(at: &Holding) -> String {
    let text = |text: &str| format!("{}:{text}", text.len());
    let league = match at.kind.as_str() {
        "stash" => text(at.league.as_deref().unwrap_or_default()),
        _ => "-".to_string(),
    };
    format!("{}/{}/{league}/{}", at.kind, text(&at.realm), text(&at.id))
}

/// The key a location's bytes are kept under and found by: everything
/// they were derived from. This build (`ACQ_SEARCH_BUILD`, which digests
/// the deriver, the tables and this codec); the location's kind and
/// coordinate; its league, which a character's rows are joined to and do
/// not hold; and the store's digest of its live item rows
/// (`acquisition-store/src/digest.rs`). Stated whole, each part behind
/// its length, and compared whole. `None` where the digest is not
/// settled: no key, so nothing is found and nothing is kept, and the
/// location is derived.
pub(crate) fn key(at: &Holding) -> Option<Vec<u8>> {
    let digest = at.items_digest.as_deref()?;
    let mut w = Writer::new();
    w.run(env!("ACQ_SEARCH_BUILD").as_bytes());
    w.run(at.kind.as_bytes());
    w.run(at.realm.as_bytes());
    at.league.keep(&mut w);
    w.run(at.id.as_bytes());
    w.run(digest.as_bytes());
    Some(w.into_bytes())
}

/// A location's items as the bytes kept of them.
pub fn encode(items: &[Kept]) -> Vec<u8> {
    let mut w = Writer::new();
    w.unsigned(items.len() as u64);
    for item in items {
        item.keep(&mut w);
    }
    w.into_bytes()
}

/// The items the bytes hold, or `None` where they do not read as a
/// location's items, whole and nothing after: a miss. What [`encode`]
/// wrote reads back as it was; bytes it would not have written may read
/// as items too, which is why they are found by a key and never trusted
/// for themselves. Collected from `read_each`, the one reading of a
/// location's bytes.
pub fn decode(bytes: &[u8]) -> Option<Vec<Kept>> {
    let (full, last) = read_each(
        bytes,
        |n| (Vec::new(), Vec::with_capacity(n)),
        |(full, last): &mut (Vec<Vec<Kept>>, Vec<Kept>), kept| {
            if last.len() == last.capacity() {
                full.push(std::mem::replace(last, Vec::with_capacity(MOST_RESERVED)));
            }
            last.push(kept);
        },
    )?;
    if full.is_empty() {
        return Some(last);
    }
    // a place of more items than are reserved before one is read: read in
    // runs of that many, then moved into one vector of their count, never
    // grown by pushing (`transients.md`, L12)
    let mut all = Vec::with_capacity(full.iter().map(Vec::len).sum::<usize>() + last.len());
    full.into_iter().for_each(|run| all.extend(run));
    all.extend(last);
    Some(all)
}

/// A location's bytes read as a sequence of items: `start` is handed how
/// many the bytes say they hold, once that count is held to the bytes
/// left and capped at [`MOST_RESERVED`], which is as many as may be
/// reserved before any is read; and each item is handed to `each`, with
/// what `start` made, as it is read and before the next is. What was
/// made, where the bytes read as a location's items whole and nothing
/// after; `None`, a miss, where they end early, an item does not read or
/// bytes are left over, and what was made of them so far is dropped.
pub(crate) fn read_each<T>(
    bytes: &[u8],
    start: impl FnOnce(usize) -> T,
    mut each: impl FnMut(&mut T, Kept),
) -> Option<T> {
    let mut r = Reader::new(bytes);
    let count = r.count()?;
    let mut made = start(count.min(MOST_RESERVED));
    for _ in 0..count {
        each(&mut made, Kept::kept(&mut r)?);
    }
    r.is_spent().then_some(made)
}

/// What a load asked of the kept file, each place's bytes made into what
/// `make` makes of them and handed to `took` on the caller's thread as
/// it is made: `read` is handed a hit to call for each place among the
/// `places` asked that the kept file holds bytes for, a place at most
/// once, with bytes it lends for that call alone (`Store::kept`'s
/// callback), and `make` is handed the place and its bytes, on whichever
/// thread decodes them, and gives `None` where they do not read. `took`
/// is handed each hit's place and what was made of it, `None` where
/// `make` gave none, in the order they were made; a place no hit was
/// handed for is never handed to it. What is given is the workers that
/// decoded: none where nothing was asked, which reads nothing.
///
/// - **One worker** is the caller's thread: each hit is made as it is
///   handed, and nothing is copied or spawned.
/// - **More** are threads of a scope that ends with this call, as many
///   as `workers` asks and no more than the places asked. A hit's bytes
///   are copied out of the call that lends them and handed to whichever
///   worker is free while `read` goes on, through a queue of
///   `HELD_PER_WORKER` copies a worker, so that a read faster than the
///   decode waits rather than holds every location's bytes at once; a
///   copy is freed once decoded. What a worker made is handed back and
///   taken before the next hit is handed over, so no more than the
///   queue and the workers hold is made and not taken. `read` and `took`
///   stay on the caller's thread, and with them the store's connection.
/// - **A thread the system refuses** is no panic: the decode goes on
///   with the workers already spawned, and on the caller's thread where
///   there is none. A hit handed once every worker is gone, which a
///   worker's panic alone does, is decoded here, and that panic is the
///   caller's at the join, as a panic of the decoder on the caller's
///   thread is.
///
/// Each place's is made by `make` of its own place and its own bytes
/// alone, so what is made, place by place, is the same whatever the
/// workers and however they were scheduled; the order `took` is handed
/// them in is not. The count of workers is how many were spawned, which
/// a refused spawn lowers.
pub(crate) fn decode_each<T: Send>(
    places: usize,
    workers: usize,
    make: impl Fn(usize, &[u8]) -> Option<T> + Sync,
    read: impl FnOnce(&mut dyn FnMut(usize, &[u8])),
    mut took: impl FnMut(usize, Option<T>),
) -> usize {
    if places == 0 {
        return 0;
    }
    let workers = workers.clamp(1, places);
    if workers == 1 {
        read(&mut |place, bytes| took(place, make(place, bytes)));
        return 1;
    }
    let make = &make;
    std::thread::scope(|scope| {
        let (hand, handed) = mpsc::sync_channel::<(usize, Vec<u8>)>(workers * HELD_PER_WORKER);
        let (give, given) = mpsc::channel::<(usize, Option<T>, Vec<u8>)>();
        // each worker holds the receiving end, so that once every one is
        // gone a hand-over fails at once and never waits on a full queue
        let handed = Arc::new(Mutex::new(handed));
        let spawned: Vec<_> = (0..workers)
            .map_while(|_| {
                let handed = Arc::clone(&handed);
                let give = give.clone();
                std::thread::Builder::new()
                    .name("kept-decode".into())
                    .spawn_scoped(scope, move || decode_handed(&handed, make, &give))
                    .ok()
            })
            .collect();
        drop(handed);
        // the workers' ends alone: once every one is gone, nothing more
        // is given
        drop(give);
        if spawned.is_empty() {
            read(&mut |place, bytes| took(place, make(place, bytes)));
            return 1;
        }
        // the copies' buffers, each given back once decoded and filled
        // again: a load frees no copy until its end, so the allocator is
        // left no block of each location's size (`transients.md`, L11)
        let mut spare: Vec<Vec<u8>> = Vec::with_capacity(workers * (HELD_PER_WORKER + 1));
        read(&mut |place, bytes| {
            while let Ok((place, made, buffer)) = given.try_recv() {
                took(place, made);
                spare.push(buffer);
            }
            let mut copy = spare.pop().unwrap_or_default();
            copy.clear();
            copy.extend_from_slice(bytes);
            if let Err(mpsc::SendError((place, bytes))) = hand.send((place, copy)) {
                took(place, make(place, &bytes));
            }
        });
        // the queue's end: each worker's next take finds it empty and done
        drop(hand);
        while let Ok((place, made, _)) = given.recv() {
            took(place, made);
        }
        let used = spawned.len();
        for worker in spawned {
            if let Err(panicked) = worker.join() {
                std::panic::resume_unwind(panicked);
            }
        }
        used
    })
}

/// [`decode_each`], what was made gathered: for every place asked, in
/// order, what was made, where a hit was handed and its bytes read, a
/// hit of no items included; and a miss, `None`, where no hit was handed
/// or `make` gave none. Beside them, the workers that decoded.
#[cfg(test)]
pub(crate) fn decode_asked<T: Send>(
    places: usize,
    workers: usize,
    make: impl Fn(usize, &[u8]) -> Option<T> + Sync,
    read: impl FnOnce(&mut dyn FnMut(usize, &[u8])),
) -> (Vec<Option<T>>, usize) {
    let mut found: Vec<Option<T>> = (0..places).map(|_| None).collect();
    let used = decode_each(places, workers, make, read, |place, made| {
        found[place] = made;
    });
    (found, used)
}

/// The most workers a load decodes on, whatever the machine runs at
/// once; `examples/kept-decode.rs` times the decode at any count.
const MOST_WORKERS: usize = 8;

/// How many copies of a hit's bytes the hand-over holds a worker before
/// the read waits for one to be taken.
const HELD_PER_WORKER: usize = 2;

/// How many workers decode `places` places asked of the kept file
/// ([`decode_each`]): the lesser of the threads this machine runs at
/// once, [`MOST_WORKERS`] and the places, one where the machine's count
/// cannot be read, and none where nothing is asked. Every load takes
/// this but one a test or the measurement gives its own count
/// (`Corpus::load_split_with`).
pub(crate) fn workers_for(places: usize) -> usize {
    std::thread::available_parallelism()
        .map_or(1, std::num::NonZeroUsize::get)
        .min(MOST_WORKERS)
        .min(places)
}

/// A worker's part of [`decode_each`]: each copy it takes from the
/// hand-over, made and given back with its place, until the queue is
/// ended and empty.
fn decode_handed<T>(
    handed: &Mutex<mpsc::Receiver<(usize, Vec<u8>)>>,
    make: &impl Fn(usize, &[u8]) -> Option<T>,
    give: &mpsc::Sender<(usize, Option<T>, Vec<u8>)>,
) {
    loop {
        // the lock is held for the take alone, never the decode; a lock
        // another worker's panic left is still the queue
        let next = handed.lock().unwrap_or_else(PoisonError::into_inner).recv();
        let Ok((place, bytes)) = next else {
            return;
        };
        // the caller gone, there is no one to give it to
        let made = make(place, &bytes);
        if give.send((place, made, bytes)).is_err() {
            return;
        }
    }
}

/// The bytes being written.
#[derive(Default)]
pub(crate) struct Writer {
    bytes: Vec<u8>,
}

impl Writer {
    pub(crate) fn new() -> Writer {
        Writer::default()
    }

    pub(crate) fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    pub(crate) fn byte(&mut self, byte: u8) {
        self.bytes.push(byte);
    }

    /// An unsigned integer, seven bits to a byte, the low ones first.
    pub(crate) fn unsigned(&mut self, mut n: u64) {
        while n >= 0x80 {
            self.bytes.push((n as u8) | 0x80);
            n >>= 7;
        }
        self.bytes.push(n as u8);
    }

    /// A run of bytes behind its length.
    pub(crate) fn run(&mut self, bytes: &[u8]) {
        self.unsigned(bytes.len() as u64);
        self.bytes.extend_from_slice(bytes);
    }

    /// Bytes as they are, their count known to the reader.
    pub(crate) fn fixed(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }
}

/// The bytes being read: what is left of them.
pub(crate) struct Reader<'a> {
    rest: &'a [u8],
}

impl<'a> Reader<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Reader<'a> {
        Reader { rest: bytes }
    }

    /// How many bytes are left.
    pub(crate) fn rest(&self) -> usize {
        self.rest.len()
    }

    /// Whether every byte was read: a decode that leaves some is a miss.
    pub(crate) fn is_spent(&self) -> bool {
        self.rest.is_empty()
    }

    pub(crate) fn byte(&mut self) -> Option<u8> {
        let (first, rest) = self.rest.split_first()?;
        self.rest = rest;
        Some(*first)
    }

    /// The next byte, left where it is.
    pub(crate) fn peek(&self) -> Option<u8> {
        self.rest.first().copied()
    }

    pub(crate) fn unsigned(&mut self) -> Option<u64> {
        let mut n: u64 = 0;
        for shift in (0..64).step_by(7) {
            let byte = self.byte()?;
            let bits = u64::from(byte & 0x7f);
            // the tenth byte holds one bit: more is no u64
            if shift == 63 && bits > 1 {
                return None;
            }
            n |= bits << shift;
            if byte & 0x80 == 0 {
                return Some(n);
            }
        }
        None
    }

    /// A count of elements to come, refused where the bytes left could
    /// not hold that many.
    pub(crate) fn count(&mut self) -> Option<usize> {
        let count = usize::try_from(self.unsigned()?).ok()?;
        (count <= self.rest.len()).then_some(count)
    }

    pub(crate) fn run(&mut self) -> Option<&'a [u8]> {
        let len = self.count()?;
        self.fixed(len)
    }

    pub(crate) fn fixed(&mut self, len: usize) -> Option<&'a [u8]> {
        if len > self.rest.len() {
            return None;
        }
        let (run, rest) = self.rest.split_at(len);
        self.rest = rest;
        Some(run)
    }
}

/// A value the kept form holds: how it is written, and how it is read
/// back, `None` where the bytes are not one.
pub(crate) trait Keep: Sized {
    fn keep(&self, w: &mut Writer);
    fn kept(r: &mut Reader<'_>) -> Option<Self>;
}

impl Keep for bool {
    fn keep(&self, w: &mut Writer) {
        w.byte(u8::from(*self));
    }
    fn kept(r: &mut Reader<'_>) -> Option<bool> {
        match r.byte()? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
}

impl Keep for u64 {
    fn keep(&self, w: &mut Writer) {
        w.unsigned(*self);
    }
    fn kept(r: &mut Reader<'_>) -> Option<u64> {
        r.unsigned()
    }
}

impl Keep for usize {
    fn keep(&self, w: &mut Writer) {
        w.unsigned(*self as u64);
    }
    fn kept(r: &mut Reader<'_>) -> Option<usize> {
        usize::try_from(r.unsigned()?).ok()
    }
}

impl Keep for i64 {
    fn keep(&self, w: &mut Writer) {
        w.unsigned(((*self << 1) ^ (*self >> 63)) as u64);
    }
    fn kept(r: &mut Reader<'_>) -> Option<i64> {
        let n = r.unsigned()?;
        Some(((n >> 1) as i64) ^ -((n & 1) as i64))
    }
}

impl Keep for u128 {
    fn keep(&self, w: &mut Writer) {
        w.fixed(&self.to_le_bytes());
    }
    fn kept(r: &mut Reader<'_>) -> Option<u128> {
        Some(u128::from_le_bytes(r.fixed(16)?.try_into().ok()?))
    }
}

impl Keep for f64 {
    fn keep(&self, w: &mut Writer) {
        w.fixed(&self.to_bits().to_le_bytes());
    }
    fn kept(r: &mut Reader<'_>) -> Option<f64> {
        Some(f64::from_bits(u64::from_le_bytes(
            r.fixed(8)?.try_into().ok()?,
        )))
    }
}

impl Keep for String {
    fn keep(&self, w: &mut Writer) {
        w.run(self.as_bytes());
    }
    fn kept(r: &mut Reader<'_>) -> Option<String> {
        Some(std::str::from_utf8(r.run()?).ok()?.to_owned())
    }
}

impl<T: Keep> Keep for Option<T> {
    fn keep(&self, w: &mut Writer) {
        match self {
            None => w.byte(0),
            Some(value) => {
                w.byte(1);
                value.keep(w);
            }
        }
    }
    fn kept(r: &mut Reader<'_>) -> Option<Option<T>> {
        match r.byte()? {
            0 => Some(None),
            1 => Some(Some(T::kept(r)?)),
            _ => None,
        }
    }
}

impl<T: Keep> Keep for Box<T> {
    fn keep(&self, w: &mut Writer) {
        (**self).keep(w);
    }
    fn kept(r: &mut Reader<'_>) -> Option<Box<T>> {
        Some(Box::new(T::kept(r)?))
    }
}

/// The most elements a sequence reserves before it has read one: a
/// count is a claim until its elements are read, and an element can be
/// far larger in memory than the one byte a count is held to.
pub(crate) const MOST_RESERVED: usize = 256;

impl<T: Keep> Keep for Vec<T> {
    fn keep(&self, w: &mut Writer) {
        w.unsigned(self.len() as u64);
        for value in self {
            value.keep(w);
        }
    }
    fn kept(r: &mut Reader<'_>) -> Option<Vec<T>> {
        let count = r.count()?;
        let mut values = Vec::with_capacity(count.min(MOST_RESERVED));
        for _ in 0..count {
            values.push(T::kept(r)?);
        }
        Some(values)
    }
}

impl Keep for BTreeMap<String, String> {
    fn keep(&self, w: &mut Writer) {
        w.unsigned(self.len() as u64);
        for (key, value) in self {
            key.keep(w);
            value.keep(w);
        }
    }
    fn kept(r: &mut Reader<'_>) -> Option<BTreeMap<String, String>> {
        let count = r.count()?;
        let mut map = BTreeMap::new();
        for _ in 0..count {
            let key = String::kept(r)?;
            // a key twice is bytes no encoder wrote
            if map.insert(key, String::kept(r)?).is_some() {
                return None;
            }
        }
        Some(map)
    }
}

/// [`Keep`] for a struct, every field named once, in the order kept: the
/// encoder destructures with no `..` and the decoder builds by a
/// literal, so a field the list lacks fails to compile, twice.
macro_rules! keep_struct {
    ($name:ident { $($field:ident),+ $(,)? }) => {
        impl $crate::kept::Keep for $name {
            fn keep(&self, w: &mut $crate::kept::Writer) {
                let $name { $($field),+ } = self;
                $( $crate::kept::Keep::keep($field, w); )+
            }
            fn kept(r: &mut $crate::kept::Reader<'_>) -> Option<Self> {
                $( let $field = $crate::kept::Keep::kept(r)?; )+
                Some($name { $($field),+ })
            }
        }
    };
}
pub(crate) use keep_struct;

/// [`Keep`] for an enum of bare variants, each with its byte: the
/// encoder's match is exhaustive, so a variant the list lacks fails to
/// compile, and a byte given twice is an unreachable arm the lints
/// refuse.
macro_rules! keep_enum {
    ($name:ident { $($variant:ident = $tag:literal),+ $(,)? }) => {
        impl $crate::kept::Keep for $name {
            fn keep(&self, w: &mut $crate::kept::Writer) {
                w.byte(match self {
                    $( $name::$variant => $tag, )+
                });
            }
            fn kept(r: &mut $crate::kept::Reader<'_>) -> Option<Self> {
                Some(match r.byte()? {
                    $( $tag => $name::$variant, )+
                    _ => return None,
                })
            }
        }
    };
}
pub(crate) use keep_enum;

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::BTreeMap;

    use proptest::prelude::*;

    use super::{Keep, Kept, Reader, Writer, decode, decode_asked, encode};
    use crate::category::Category;
    use crate::class::{ClassGap, Classed};
    use crate::defences::PercentileGap;
    use crate::derive::{Cell, Facts, Item, Line, Part, Piece, Property, Row, Socket, Unread};
    use crate::price::{PriceGap, SiteGap};
    use crate::totals::TotalGap;

    /// The key is everything a location's bytes were derived from: this
    /// build's name is in it, each part of the location moves it, and a
    /// location whose digest is not settled has none. A league that is
    /// none is not the league named nothing, and a part's end is not its
    /// neighbour's start.
    #[test]
    fn the_key_names_the_build_and_moves_with_each_part_of_the_location() {
        use acquisition_store::corpus::Holding;
        let at = |kind: &str, realm: &str, league: Option<&str>, id: &str, digest: Option<&str>| {
            Holding {
                kind: kind.into(),
                id: id.into(),
                realm: realm.into(),
                league: league.map(str::to_string),
                items_digest: digest.map(str::to_string),
            }
        };
        let base = at("character", "pc", Some("Standard"), "c1", Some("d1"));
        let key = super::key(&base).unwrap();
        let build = env!("ACQ_SEARCH_BUILD").as_bytes();
        assert!(!build.is_empty() && key.windows(build.len()).any(|w| w == build));
        let others = [
            at("stash", "pc", Some("Standard"), "c1", Some("d1")),
            at("character", "xbox", Some("Standard"), "c1", Some("d1")),
            at("character", "pc", Some("Hardcore"), "c1", Some("d1")),
            at("character", "pc", None, "c1", Some("d1")),
            at("character", "pc", Some(""), "c1", Some("d1")),
            at("character", "pc", Some("Standard"), "c2", Some("d1")),
            at("character", "pc", Some("Standard"), "c1", Some("d2")),
            at("character", "pc", Some("Standardc"), "1", Some("d1")),
            at("character", "pc", Some("Standard"), "c1d", Some("1")),
        ];
        let mut keys: Vec<Vec<u8>> = others.iter().map(|at| super::key(at).unwrap()).collect();
        keys.push(key);
        let distinct: std::collections::BTreeSet<&Vec<u8>> = keys.iter().collect();
        assert_eq!(distinct.len(), keys.len());
        assert_eq!(
            super::key(&at("character", "pc", Some("Standard"), "c1", None)),
            None
        );
        // a character has one slot whatever its league; a tab's league is
        // part of where it is
        assert_eq!(super::slot(&base), super::slot(&others[2]));
        assert_ne!(
            super::slot(&at("stash", "pc", Some("Standard"), "t1", None)),
            super::slot(&at("stash", "pc", Some("Hardcore"), "t1", None))
        );
    }

    fn written<T: Keep>(value: &T) -> Vec<u8> {
        let mut w = Writer::new();
        value.keep(&mut w);
        w.into_bytes()
    }

    /// The value read back from all of `bytes`, and nothing left over.
    fn read<T: Keep>(bytes: &[u8]) -> Option<T> {
        let mut r = Reader::new(bytes);
        let value = T::kept(&mut r)?;
        r.is_spent().then_some(value)
    }

    fn comes_back<T: Keep + PartialEq + std::fmt::Debug>(value: T) {
        assert_eq!(read::<T>(&written(&value)), Some(value));
    }

    /// Every part an unread names. The match fails to compile at a
    /// variant added to `Part`, which is then listed here beside it.
    fn parts() -> Vec<Part> {
        fn listed(part: &Part) {
            match part {
                Part::Body
                | Part::Field(_)
                | Part::Properties(_)
                | Part::Lines(_)
                | Part::Flags(_)
                | Part::Numbers(_)
                | Part::Sockets
                | Part::SocketGroup
                | Part::SocketColour
                | Part::Class(_)
                | Part::Total(_)
                | Part::Price(_)
                | Part::TabType
                | Part::Colour
                | Part::Percentile(_)
                | Part::Weight
                | Part::Site(_) => {}
            }
        }
        let mut parts = vec![
            Part::Body,
            Part::Field("frameTypeId".into()),
            Part::Properties("properties".into()),
            Part::Lines("explicitMods".into()),
            Part::Flags("explicitMods".into()),
            Part::Numbers("explicitMods".into()),
            Part::Sockets,
            Part::SocketGroup,
            Part::SocketColour,
            Part::Total(TotalGap::NoDefinitionForRealm),
            Part::TabType,
            Part::Colour,
            Part::Weight,
        ];
        parts.extend(
            [
                ClassGap::NotInTable,
                ClassGap::Several,
                ClassGap::NoTableForRealm,
                ClassGap::NoBase,
            ]
            .map(Part::Class),
        );
        parts.extend(
            [
                PriceGap::Unresolved,
                PriceGap::NoteUnread,
                PriceGap::Uncovered,
                PriceGap::NumberUnread,
            ]
            .map(Part::Price),
        );
        parts.extend(
            [
                SiteGap::Realm,
                SiteGap::Stack,
                SiteGap::StackUnread,
                SiteGap::StackClassUnread,
                SiteGap::NoteUnread,
                SiteGap::NoteRatio,
                SiteGap::NoteSkip,
                SiteGap::TabRatio,
                SiteGap::TabSkip,
                SiteGap::TabInvalid,
                SiteGap::Substash,
                SiteGap::Uncovered,
            ]
            .map(Part::Site),
        );
        parts.extend(
            [
                PercentileGap::NoTableForRealm,
                PercentileGap::NoBase,
                PercentileGap::BaseNotInTable,
                PercentileGap::BaseHeldMoreThanOnce,
                PercentileGap::BaseDefenceNotDisplayed,
                PercentileGap::TwinOfNeitherMark,
                PercentileGap::TwinOfBothMarks,
                PercentileGap::TwinInAnotherArray,
                PercentileGap::NoRoll,
                PercentileGap::MinimumIsMaximum,
                PercentileGap::SeveralValues,
            ]
            .map(Part::Percentile),
        );
        parts.iter().for_each(listed);
        parts
    }

    fn unread(part: Part) -> Unread {
        Unread {
            part,
            problem: "it was no string".into(),
            line: Some(3),
            name: Some("Quality".into()),
            socket: None,
        }
    }

    /// Every way the class table answers. The match fails to compile at
    /// a variant added to `Classed`.
    fn classes() -> Vec<Classed> {
        fn listed(class: &Classed) {
            match class {
                Classed::Is(_)
                | Classed::All(_)
                | Classed::Among { .. }
                | Classed::Open(_)
                | Classed::BaseUnread
                | Classed::FrameUnread { .. }
                | Classed::BestiaryUnread { .. } => {}
            }
        }
        let candidates = vec!["Breachstones".to_string(), "Misc Map Items".to_string()];
        let classes = vec![
            Classed::Is("Body Armours".into()),
            Classed::All(candidates.clone()),
            Classed::Among {
                candidates: candidates.clone(),
                why: unread(Part::Class(ClassGap::Several)),
            },
            Classed::Open(unread(Part::Class(ClassGap::NotInTable))),
            Classed::BaseUnread,
            Classed::FrameUnread {
                candidates: candidates.clone(),
            },
            Classed::BestiaryUnread {
                candidates,
                otherwise: Box::new(Classed::Is("Stackable Currency".into())),
            },
        ];
        classes.iter().for_each(listed);
        classes
    }

    /// An item with something in every field, and every part unread.
    fn item(id: &str) -> Item {
        Item {
            facts: Facts {
                id: id.into(),
                realm: "pc".into(),
                league: Some("Standard".into()),
                location_kind: "stash".into(),
                location_id: "t1".into(),
                container: Some("items".into()),
                socketed_in: None,
                first_seen: 1_700_000_000,
                first_seen_age: None,
                last_seen: 1_700_000_500,
                last_seen_age: Some("2m ago".into()),
                removed_at: Some(-5),
                removed_at_age: None,
            },
            name: Some("Kraken Shell — «näme»".into()),
            typeline: Some("Vaal Regalia".into()),
            base: Some("Vaal Regalia".into()),
            rarity: Some("rare".into()),
            frame: Some("2".into()),
            ilvl: Some(86),
            item_level: Some("86".into()),
            stack: None,
            reqlevel: Some(68),
            note: Some("~price 1 chaos".into()),
            descr: None,
            texts: BTreeMap::from([
                ("flavour".to_string(), "a line\nand another".to_string()),
                ("sec".to_string(), String::new()),
            ]),
            monster_level: None,
            unidentified_tier: Some(2),
            icon: Some("https://web.poecdn.com/image/a.png".into()),
            flags: vec!["corrupted".into(), "identified".into()],
            properties: vec![Property {
                array: "properties".into(),
                name: "Quality".into(),
                values: vec!["+20%".into()],
                text: "Quality: +20%".into(),
                pieces: vec![
                    Piece {
                        text: "Quality: ".into(),
                        value: None,
                    },
                    Piece {
                        text: "+20%".into(),
                        value: Some(0),
                    },
                ],
                divided: true,
            }],
            requirements: Vec::new(),
            requires: Some("Level 68, 194 Int".into()),
            lines: vec![Line {
                source: "explicitMods".into(),
                flags: vec!["crafted".into()],
                flags_unread: true,
                flags_unknown: vec!["veiled?".into()],
                template: "+# to maximum Life".into(),
                numbers: vec![Some(90.0), None, Some(-0.5)],
                text: "+90 to maximum Life".into(),
                rows: vec![Row {
                    template: "#% increased Energy Shield".into(),
                    numbers: vec![Some(1.5)],
                    first: Some(1),
                }],
            }],
            sockets: Some(vec![Socket {
                group: Some(0),
                colour: Some("R".into()),
                colour_unread: false,
                kind: None,
            }]),
            cell: Some(Cell { x: 3, y: 11 }),
            unread: parts().into_iter().map(unread).collect(),
        }
    }

    /// Items of every class, each with something in every field and
    /// every part unread.
    pub(crate) fn kept() -> Vec<Kept> {
        classes()
            .into_iter()
            .enumerate()
            .map(|(at, class)| Kept {
                item: item(&format!("i{at}")),
                class,
                category: Category::none(),
                note: (at % 2 == 0).then(|| "~b/o 2 divine".to_string()),
                note_unread: at % 3 == 0,
            })
            .collect()
    }

    #[test]
    fn an_integer_comes_back_at_every_width() {
        for n in [
            0,
            1,
            127,
            128,
            16_383,
            16_384,
            u64::from(u32::MAX),
            u64::MAX,
        ] {
            comes_back(n);
        }
        for n in [0, 1, -1, 63, 64, -64, -65, i64::MAX, i64::MIN] {
            comes_back(n);
        }
        comes_back(usize::MAX);
        comes_back(u128::MAX);
        comes_back(1u128 << 100);
        // seven bits to a byte, and a small signed one in one byte
        assert_eq!(written(&127u64).len(), 1);
        assert_eq!(written(&128u64).len(), 2);
        assert_eq!(written(&-1i64).len(), 1);
        assert_eq!(written(&u64::MAX).len(), 10);
    }

    #[test]
    fn a_float_comes_back_bit_for_bit() {
        for f in [
            0.0,
            -0.0,
            1.5,
            f64::MIN_POSITIVE,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::from_bits(0x7ff8_0000_0000_beef),
        ] {
            let back: f64 = read(&written(&f)).unwrap();
            assert_eq!(back.to_bits(), f.to_bits());
        }
    }

    #[test]
    fn an_unsigned_that_is_no_u64_is_refused() {
        let mut most = vec![0xff; 9];
        most.push(0x01);
        assert_eq!(read::<u64>(&most), Some(u64::MAX));
        // a tenth byte with more than the one bit left
        let mut over = vec![0xff; 9];
        over.push(0x02);
        assert_eq!(read::<u64>(&over), None);
        // an eleventh byte
        let mut long = vec![0x80; 10];
        long.push(0x00);
        assert_eq!(read::<u64>(&long), None);
        // one that never ends
        assert_eq!(read::<u64>(&[0x80, 0x80]), None);
        assert_eq!(read::<u64>(&[]), None);
    }

    #[test]
    fn a_count_past_the_bytes_left_is_refused_before_anything_is_made() {
        // a sequence that says it holds 2^40 texts, in six bytes
        let bytes = written(&(1u64 << 40));
        assert_eq!(read::<Vec<String>>(&bytes), None);
        assert_eq!(read::<String>(&bytes), None);
        assert_eq!(read::<BTreeMap<String, String>>(&bytes), None);
        assert_eq!(decode(&bytes), None);
    }

    #[test]
    fn a_byte_no_encoder_writes_is_refused() {
        assert_eq!(read::<bool>(&[2]), None);
        assert_eq!(read::<Option<bool>>(&[2, 1]), None);
        assert_eq!(read::<Part>(&[200]), None);
        assert_eq!(read::<Classed>(&[200]), None);
        assert_eq!(read::<ClassGap>(&[200]), None);
        // a text that is no UTF-8
        assert_eq!(read::<String>(&[2, 0xff, 0xfe]), None);
        // a map with one key twice
        let mut w = Writer::new();
        w.unsigned(2);
        for _ in 0..2 {
            "k".to_string().keep(&mut w);
            "v".to_string().keep(&mut w);
        }
        assert_eq!(read::<BTreeMap<String, String>>(&w.into_bytes()), None);
    }

    /// The classifier wraps a beast's class once. Bytes that open the
    /// wrapper inside itself are a miss at the second, however many
    /// follow: none is followed down.
    #[test]
    fn a_class_wrapped_in_itself_is_refused_at_the_second_wrapper() {
        // `06 00`: the bestiary wrapper with no candidates, then its
        // `otherwise`
        let nested: Vec<u8> = [6u8, 0].repeat(1_000_000);
        assert_eq!(read::<Classed>(&nested), None);
        let mut twice = vec![6, 0, 6, 0];
        twice.extend(written(&Classed::BaseUnread));
        assert_eq!(read::<Classed>(&twice), None);
    }

    #[test]
    fn every_part_and_every_class_comes_back() {
        for part in parts() {
            comes_back(unread(part));
        }
        for class in classes() {
            comes_back(class);
        }
    }

    #[test]
    fn a_locations_items_come_back_as_they_were_kept() {
        let kept = kept();
        assert_eq!(decode(&encode(&kept)), Some(kept));
        assert_eq!(decode(&encode(&[])), Some(Vec::new()));
    }

    #[test]
    fn bytes_cut_short_or_run_long_are_a_miss() {
        let bytes = encode(&kept());
        for cut in 0..bytes.len() {
            assert_eq!(decode(&bytes[..cut]), None, "cut at {cut}");
        }
        let mut long = bytes;
        long.push(0);
        assert_eq!(decode(&long), None);
    }

    /// What [`decode_asked`] gives over `places` places at `workers`,
    /// handed `hits` in their order.
    fn asked(
        places: usize,
        workers: usize,
        hits: &[(usize, Vec<u8>)],
    ) -> (Vec<Option<Vec<Kept>>>, usize) {
        made(places, workers, hits, |_, bytes| decode(bytes))
    }

    /// What [`decode_asked`] gives over `places` places at `workers`,
    /// handed `hits` in their order, each place's bytes made by `make`.
    fn made<T: Send>(
        places: usize,
        workers: usize,
        hits: &[(usize, Vec<u8>)],
        make: impl Fn(usize, &[u8]) -> Option<T> + Sync,
    ) -> (Vec<Option<T>>, usize) {
        decode_asked(places, workers, make, |hit| {
            for (place, bytes) in hits {
                hit(*place, bytes);
            }
        })
    }

    /// The counts every case is held at: the caller's thread alone, a
    /// few workers, the most a load is given, and more than any case
    /// asks places.
    const COUNTS: [usize; 5] = [1, 2, 3, 8, 13];

    /// The workers a load of `places` places at `workers` uses, where the
    /// system refuses no thread.
    fn used(places: usize, workers: usize) -> usize {
        if places == 0 {
            0
        } else {
            workers.clamp(1, places)
        }
    }

    /// Three places asked and only the middle handed, its bytes holding
    /// no items: a miss, no items, a miss, at every count. A place
    /// handed nothing is not a place of no items.
    #[test]
    fn a_place_handed_nothing_is_a_miss_and_one_handed_no_items_is_none() {
        let hits = [(1, encode(&[]))];
        for workers in COUNTS {
            assert_eq!(
                asked(3, workers, &hits),
                (vec![None, Some(Vec::new()), None], used(3, workers)),
                "at {workers} workers"
            );
        }
    }

    /// Bytes that do not decode are a miss at their own place, and the
    /// places beside them read as their own bytes say, at every count.
    #[test]
    fn a_hit_that_does_not_decode_is_a_miss_at_its_own_place() {
        let kept = kept();
        let mut garbled = encode(&kept);
        garbled.push(0);
        let hits = [(0, encode(&kept)), (1, garbled), (2, encode(&kept[..1]))];
        for workers in COUNTS {
            assert_eq!(
                asked(3, workers, &hits),
                (
                    vec![Some(kept.clone()), None, Some(kept[..1].to_vec())],
                    used(3, workers)
                ),
                "at {workers} workers"
            );
        }
    }

    /// Nothing asked gives nothing, reads nothing and uses no worker,
    /// whatever count it is given.
    #[test]
    fn nothing_asked_gives_nothing() {
        for workers in COUNTS {
            let mut read = false;
            let decoded = decode_asked(0, workers, |_, bytes| decode(bytes), |_| read = true);
            assert_eq!(decoded, (Vec::new(), 0), "at {workers} workers");
            assert!(!read, "nothing was asked, and the kept file was read");
        }
    }

    /// What a place may be handed: a location's items, the first `n` of
    /// [`kept`]'s; bytes of no shape, which nearly never decode; or a
    /// location's bytes cut short, which never do.
    fn block(all: std::sync::Arc<Vec<Kept>>) -> impl Strategy<Value = Vec<u8>> {
        let len = all.len();
        let cut = std::sync::Arc::clone(&all);
        prop_oneof![
            (0..=len).prop_map(move |n| encode(&all[..n])),
            proptest::collection::vec(any::<u8>(), 0..48),
            (1..=len, any::<prop::sample::Index>()).prop_map(move |(n, at)| {
                let bytes = encode(&cut[..n]);
                bytes[..at.index(bytes.len())].to_vec()
            }),
        ]
    }

    /// Places asked, each handed a block or nothing, the hits in any
    /// order, each place once.
    fn hits() -> impl Strategy<Value = (usize, Vec<(usize, Vec<u8>)>)> {
        let all = std::sync::Arc::new(kept());
        proptest::collection::vec(proptest::option::of(block(all)), 0..10).prop_flat_map(|placed| {
            let places = placed.len();
            let hits: Vec<(usize, Vec<u8>)> = placed
                .into_iter()
                .enumerate()
                .filter_map(|(place, bytes)| Some((place, bytes?)))
                .collect();
            (Just(places), Just(hits).prop_shuffle())
        })
    }

    proptest! {
        // a case spawns up to its count of threads: kept few
        #![proptest_config(ProptestConfig::with_cases(64))]

        /// At any count, the places asked come back as one worker gives
        /// them, each place's its own bytes' decode or a miss where it was
        /// handed none, whatever the order the hits are handed in; and
        /// what a place's bytes are made into is made knowing that place.
        #[test]
        fn every_count_gives_what_one_worker_gives((places, hits) in hits(), workers in 1usize..12) {
            let one = asked(places, 1, &hits);
            let mut each: Vec<Option<Vec<Kept>>> = (0..places).map(|_| None).collect();
            for (place, bytes) in &hits {
                each[*place] = decode(bytes);
            }
            prop_assert_eq!(&one, &(each, used(places, 1)));
            prop_assert_eq!(asked(places, workers, &hits), (one.0, used(places, workers)));
            let (told, _) = made(places, workers, &hits, |place, _| Some(place));
            let handed: Vec<Option<usize>> = (0..places)
                .map(|place| hits.iter().any(|(at, _)| *at == place).then_some(place))
                .collect();
            prop_assert_eq!(told, handed);
        }
    }

    proptest! {
        /// C47: no bytes panic the decoder, whatever they are.
        #[test]
        fn any_bytes_decode_without_a_panic(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
            let _ = decode(&bytes);
        }

        /// The same of kept bytes with one byte changed: a miss or other
        /// items, never a panic.
        #[test]
        fn kept_bytes_with_a_byte_changed_decode_without_a_panic(at in any::<prop::sample::Index>(), to in any::<u8>()) {
            let mut bytes = encode(&kept());
            let at = at.index(bytes.len());
            bytes[at] = to;
            let _ = decode(&bytes);
        }
    }
}
