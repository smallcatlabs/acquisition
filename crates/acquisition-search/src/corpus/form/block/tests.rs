//! A kept block against the oracle: what a body is written as comes back
//! as the items deriving gave it, over no tables and over tables that hold
//! its values already; every fault is a miss; and whatever decodes is
//! read whole through the handles and the document without a panic
//! (C47, malformed input is no panic).

use proptest::prelude::*;

use super::super::{Body, ClassN, HAS_RARE, Holder, Making, Number, TEXT, Tables, kept as kept_of};
use super::{Block, ListKind, decode, encode};
use crate::corpus::handle::BodyRef;
use crate::kept::Kept;

/// Items of one location with something in every field, and among them
/// an id of 64 hex digits, an item socketed in another, times a fixed
/// row spills, a league apart, small numbers that are narrow and some
/// that are not, and items not removed.
fn items() -> Vec<Kept> {
    let mut items = crate::kept::tests::kept();
    let hex = "0f".repeat(32);
    items[0].item.facts.id.clone_from(&hex);
    items[1].item.facts.socketed_in = Some(hex);
    items[2].item.facts.first_seen = -1;
    items[2].item.facts.last_seen = 5_000_000_000;
    items[3].item.facts.league = None;
    items[3].item.facts.removed_at = None;
    let narrow = &mut items[4].item;
    (narrow.unidentified_tier, narrow.stack, narrow.cell) = (None, None, None);
    narrow.facts.removed_at = None;
    items
}

/// A body of `items` made over no tables, and the making it was made
/// over.
fn made(items: &[Kept]) -> (Making, Option<Body>) {
    let mut making = Making::over(&Tables::default());
    let body = making.body(items);
    (making, body)
}

/// What `bytes` decode to, made a body over `over`: the tables the body
/// is then read over, and the body, none where it holds no items; none
/// at all where the bytes do not decode.
fn loaded(over: &Tables, bytes: &[u8]) -> Option<(Tables, Option<Body>)> {
    let mut block = Block::default();
    decode(bytes, &mut block)?;
    let mut making = Making::over(over);
    let body = making.body_of(&block);
    Some((making.tables()?, body))
}

/// The items a body holds, as the kept file once held them.
fn kept(tables: &Tables, body: Option<&Body>) -> Vec<Kept> {
    body.map_or_else(Vec::new, |body| {
        (0..body.fixed.len() as u32)
            .map(|row| kept_of(tables, body, row))
            .collect()
    })
}

/// The block `items` are written as.
fn bytes_of(items: &[Kept]) -> Vec<u8> {
    let (making, body) = made(items);
    encode(&making, body.as_ref())
}

#[test]
fn a_body_comes_back_from_its_block_as_deriving_gave_it() {
    let items = items();
    let (making, body) = made(&items);
    let bytes = encode(&making, body.as_ref());
    // the bytes are the body's, whatever they are read from: the making
    // a load wrote them from, or the tables a corpus holds
    let tables = making.tables().unwrap();
    assert_eq!(encode(&Making::over(&tables), body.as_ref()), bytes);
    // over no tables, every value is new
    let (fresh, back) = loaded(&Tables::default(), &bytes).unwrap();
    assert_eq!(kept(&fresh, back.as_ref()), items);
    // over the tables that wrote it, every value is found and none is
    // added
    let (carried, back) = loaded(&tables, &bytes).unwrap();
    assert_eq!(kept(&carried, back.as_ref()), items);
    assert_eq!(carried.segments.len(), tables.segments.len());
    // over tables holding some of its values under other numbers
    let mut other = items[3..].to_vec();
    other.reverse();
    let (making, _) = made(&other);
    let some = making.tables().unwrap();
    let (over_some, back) = loaded(&some, &bytes).unwrap();
    assert_eq!(kept(&over_some, back.as_ref()), items);
    // a location of no items is a block of none
    let none = encode(&Making::over(&Tables::default()), None);
    let (_, back) = loaded(&Tables::default(), &none).unwrap();
    assert!(back.is_none());
    // and a decoded block is written back as it was read
    let mut block = Block::default();
    decode(&bytes, &mut block).unwrap();
    assert_eq!(block.write(), bytes);
}

/// A line's numbers and its rows' come back bit for bit: a negative
/// zero, the infinities and a NaN with its payload, which `==` on a
/// number does not compare.
#[test]
fn a_number_comes_back_bit_for_bit() {
    let numbers = [
        0.0,
        -0.0,
        1.5,
        f64::MIN_POSITIVE,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::from_bits(0x7ff8_0000_0000_beef),
    ];
    let mut items = items();
    items.truncate(1);
    let line = &mut items[0].item.lines[0];
    line.numbers = numbers.iter().copied().map(Some).collect();
    line.rows[0].numbers = numbers.iter().rev().copied().map(Some).collect();
    let (tables, body) = loaded(&Tables::default(), &bytes_of(&items)).unwrap();
    let line = &kept(&tables, body.as_ref())[0].item.lines[0];
    let bits = |numbers: &[Option<f64>]| -> Vec<Option<u64>> {
        numbers.iter().map(|n| n.map(f64::to_bits)).collect()
    };
    let held = &items[0].item.lines[0];
    assert_eq!(bits(&line.numbers), bits(&held.numbers));
    assert_eq!(bits(&line.rows[0].numbers), bits(&held.rows[0].numbers));
}

#[test]
fn bytes_cut_short_or_run_long_are_a_miss() {
    let bytes = bytes_of(&items());
    let mut block = Block::default();
    for cut in 0..bytes.len() {
        assert_eq!(decode(&bytes[..cut], &mut block), None, "cut at {cut}");
    }
    let mut long = bytes;
    long.push(0);
    assert_eq!(decode(&long, &mut block), None);
    // a count of strings the bytes left could not hold
    assert_eq!(decode(&[1, 0xff, 0xff, 0x03], &mut block), None);
}

/// Each fault a block can carry, made in a block that decodes and
/// written: a miss, and the block untouched is not.
#[test]
fn each_fault_is_a_miss() {
    let bytes = bytes_of(&items());
    let read = || {
        let mut block = Block::default();
        decode(&bytes, &mut block).unwrap();
        block
    };
    let list_of =
        |block: &Block, kind: ListKind| block.kinds.iter().position(|k| *k == kind).unwrap() as u32;
    type Fault = Box<dyn Fn(&mut Block)>;
    let faults: Vec<(&str, Fault)> = vec![
        (
            "a text that is not UTF-8",
            Box::new(|b| b.strings[TEXT].text[0] = 0xff),
        ),
        (
            "a class past its table",
            Box::new(|b| b.fixed[0].class = ClassN::of(b.classes.len() as u32)),
        ),
        (
            "a rarity of no word the body places",
            Box::new(|b| b.fixed[0].rarity = b.words.len() as u8),
        ),
        (
            "a list of another kind than its reader's",
            Box::new(move |b| b.fixed[0].flags = super::number(list_of(b, ListKind::Texts) + 1)),
        ),
        (
            "a list shorter than its kind's",
            Box::new(move |b| {
                let at = list_of(b, ListKind::Words) as usize;
                b.kinds[at] = ListKind::Wide;
            }),
        ),
        (
            "a line naming a list of another kind",
            Box::new(move |b| {
                let texts = list_of(b, ListKind::Texts) + 1;
                b.lines.words[3] = texts;
            }),
        ),
        (
            "a holder past the items",
            Box::new(|b| b.rare[0].1.holder = Some(Holder::of(b.fixed.len() as u32))),
        ),
        (
            "removed rows out of order",
            Box::new(|b| b.removed.swap(0, 1)),
        ),
        (
            "a wide number's tag that is neither yes nor no",
            Box::new(move |b| {
                let at = list_of(b, ListKind::Wide) as usize;
                let start = at.checked_sub(1).map_or(0, |before| b.lists.ends[before]);
                b.lists.words[start as usize] = 2;
            }),
        ),
        (
            "a row that spills a time, and carries no spilled words",
            Box::new(|b| {
                let (_, rare) = b
                    .rare
                    .iter_mut()
                    .find(|(_, r)| r.spilled.is_some())
                    .unwrap();
                rare.spilled = None;
            }),
        ),
        (
            "a row that spills nothing, and carries spilled words",
            Box::new(|b| {
                let spilled = b.rare.iter().find_map(|(_, r)| r.spilled);
                let (_, rare) = b
                    .rare
                    .iter_mut()
                    .find(|(_, r)| r.spilled.is_none())
                    .unwrap();
                rare.spilled = spilled;
            }),
        ),
        (
            "a row that says it has what few items have, and has none",
            Box::new(|b| {
                let last = b.fixed.len() - 1;
                b.fixed[last].container ^= HAS_RARE;
                b.rare.retain(|(row, _)| *row as usize != last);
                b.fixed[last].container |= HAS_RARE;
            }),
        ),
    ];
    assert_eq!(read().write(), bytes);
    for (fault, make) in faults {
        let mut block = read();
        make(&mut block);
        let written = block.write();
        assert_ne!(written, bytes, "{fault}: made no change");
        assert_eq!(decode(&written, &mut Block::default()), None, "{fault}");
    }
}

/// Every reading of every item a body holds, through the handles and the
/// document: what a corpus's readers ask of a body.
fn read_whole(tables: &Tables, body: &Body) {
    for row in 0..body.fixed.len() as u32 {
        let item = BodyRef::bare(tables, body, row);
        let _ = item.document();
        let _ = item.id().text();
        let _ = (item.realm(), item.name(), item.typeline(), item.base());
        let _ = (item.rarity(), item.frame(), item.note());
        let _ = (item.ilvl(), item.stack(), item.reqlevel(), item.cell());
        let _ = (item.is_socketed(), item.removed(), item.flags().count());
        for property in item.properties().chain(item.properties_in("requirements")) {
            let _ = (property.array(), property.name(), property.text());
            let _ = property.values().count();
        }
        for line in item.lines() {
            let _ = (
                line.source(),
                line.template(),
                line.text(),
                line.flags_unread(),
            );
            let _ = (line.flags().count(), line.flags_unknown().count());
            let _ = (
                line.shown_rows().count(),
                line.names().count(),
                line.whole(),
            );
            let _ = line.rows().count();
        }
        if let Some(sockets) = item.sockets() {
            let _ = sockets.iter().count();
        }
        let _ = item.unread().count();
        let _ = item.displayed().count();
        let _ = kept_of(tables, body, row);
    }
}

/// `bytes` decoded, and where they decode, made a body and read whole.
fn decoded_and_read(bytes: &[u8]) {
    if let Some((tables, Some(body))) = loaded(&Tables::default(), bytes) {
        read_whole(&tables, &body);
    }
}

proptest! {
    /// C47: no bytes panic the decoder, and whatever decodes reads whole.
    #[test]
    fn any_bytes_decode_without_a_panic(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
        decoded_and_read(&bytes);
    }

    /// The same of a block with bytes changed: a miss, or a body that
    /// reads whole.
    #[test]
    fn a_block_with_bytes_changed_is_a_miss_or_reads_whole(
        changes in proptest::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..4),
    ) {
        let mut bytes = bytes_of(&items());
        for (at, to) in changes {
            let at = at.index(bytes.len());
            bytes[at] = to;
        }
        decoded_and_read(&bytes);
    }
}
