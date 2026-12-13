//! What reading the kept form costs beside deriving it (`kept.rs`): over
//! a world `tools/ask-times.py` wrote, opened as `ask-split.rs` opens it,
//! the pc corpus is loaded, each location's items are encoded as the kept
//! form holds them, and the bytes are decoded five times by the workers
//! asked for (one where none is), a worker taking the next location's
//! bytes. The first decode is the process's first, as a one-shot ask's
//! is, and is held equal to what was encoded once its time is taken; the
//! four after it are warm. Printed as one JSON object: the items, the
//! locations, the bytes, and the milliseconds, the first decode's apart;
//! the decoded items are dropped outside the time. A guide to what the
//! kept form's read will cost, never a bar. Never in the gate; run alone
//! on the machine (C185).
//!
//! ```sh
//! cargo run --release -p acquisition-search --example kept-decode -- <store-dir> [workers]
//! ```

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use acquisition_search::answer::Membership;
use acquisition_search::kept::{self, Kept};
use acquisition_search::{Corpus, Realm};
use acquisition_store::{Annotations, Index, Store};
use serde_json::json;

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// What one worker made: each location it took, by its place.
type Made = Result<Vec<(usize, Vec<Kept>)>, String>;

/// Every location's bytes decoded by `threads` workers, each taking the
/// next location: the time to the last worker's end, and what they made.
fn decoded(blobs: &[Vec<u8>], threads: usize) -> Result<(Duration, Vec<Vec<Kept>>), String> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut made = Vec::new();
        loop {
            let at = next.fetch_add(1, Ordering::Relaxed);
            let Some(blob) = blobs.get(at) else {
                return Ok(made);
            };
            let items =
                kept::decode(blob).ok_or_else(|| format!("location {at} does not decode"))?;
            made.push((at, items));
        }
    };
    let started = Instant::now();
    let made: Vec<Made> = if threads == 1 {
        vec![work()]
    } else {
        std::thread::scope(|s| {
            let workers: Vec<_> = (0..threads).map(|_| s.spawn(work)).collect();
            workers
                .into_iter()
                .map(|w| w.join().unwrap_or_else(|_| Err("a worker panicked".into())))
                .collect()
        })
    };
    let took = started.elapsed();
    let mut all: Vec<(usize, Vec<Kept>)> = Vec::new();
    for made in made {
        all.extend(made?);
    }
    all.sort_by_key(|(at, _)| *at);
    Ok((took, all.into_iter().map(|(_, items)| items).collect()))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Some(dir) = std::env::args().nth(1) else {
        return Err("usage: kept-decode <store-dir> [workers]".into());
    };
    let workers: usize = match std::env::args().nth(2) {
        Some(n) => n
            .parse()
            .ok()
            .filter(|n| *n > 0)
            .ok_or("workers is a count, 1 or more")?,
        None => 1,
    };
    let mock = std::path::Path::new(&dir).join("mock");
    let index = Index::load(&mock)?;
    let [account] = index.entries() else {
        return Err(format!("{} does not hold one account", mock.display()).into());
    };
    let uuid = account.uuid.as_deref().ok_or("the account has no uuid")?;
    let store = Store::open_read_only(&account.facts_path(&mock))?;
    let intent = Annotations::open_memory_for(uuid)?;
    let corpus = Corpus::load_of(
        &store,
        &intent,
        Some(&Realm::parse("pc")?),
        Membership::Live,
    )?;
    let mut by_location: BTreeMap<(String, String, Option<String>, String), Vec<Kept>> =
        BTreeMap::new();
    for held in corpus.items() {
        let item = held.document();
        let facts = &item.facts;
        by_location
            .entry((
                facts.realm.clone(),
                facts.location_kind.clone(),
                facts.league.clone(),
                facts.location_id.clone(),
            ))
            .or_default()
            .push(Kept::of(held));
    }
    let locations: Vec<Vec<Kept>> = by_location.into_values().collect();
    let encoding = Instant::now();
    let blobs: Vec<Vec<u8>> = locations.iter().map(|items| kept::encode(items)).collect();
    let encode = encoding.elapsed();
    let (first_took, first) = decoded(&blobs, workers)?;
    if first != locations {
        return Err("the bytes did not decode to what was encoded".into());
    }
    drop(first);
    let warm: Vec<f64> = (0..4)
        .map(|_| decoded(&blobs, workers).map(|(took, _)| ms(took)))
        .collect::<Result<_, _>>()?;
    let items = corpus.items().len();
    println!(
        "{}",
        json!({
            "items": items,
            "locations": blobs.len(),
            "bytes": blobs.iter().map(Vec::len).sum::<usize>(),
            "encode_ms": ms(encode),
            "workers": workers,
            "first_decode_ms": ms(first_took),
            "warm_decode_ms": warm,
            "first_us_per_item": ms(first_took) * 1000.0 / items.max(1) as f64,
        })
    );
    Ok(())
}
