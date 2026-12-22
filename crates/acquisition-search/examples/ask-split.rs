//! Where an ask's time goes, since this machine has no profiler: over a
//! world `tools/ask-times.py` wrote, the mock account found as
//! `landed-tab.rs` finds it, its facts opened read-only (C124, the
//! read-only door: nothing migrates here, so a world an earlier build
//! wrote is migrated first, by `acq store status` under the mock), the pc
//! corpus loaded and the empty query answered at a limit of 10, as `acq
//! --json search --realm pc --limit 10` answers it. Printed as one JSON
//! object of milliseconds in buckets that share no time
//! (`acquisition_search::corpus::Split`, the load's own, then the
//! evaluation and the serialization), the whole from the account's
//! lookup to the answer's text, and the whole less their sum; then how
//! many item rows the store handed the load and how many locations it
//! derived, both nothing where an earlier run kept every location
//! (`acquisition_search::kept`), and how many locations it asked of the
//! kept file: the first run over a world derives and
//! keeps, and the next reads what it kept; and the most workers the
//! kept bytes were decoded on. A count after the directory is the
//! workers the load is given (`Corpus::load_split_with`), where it is
//! otherwise given what every load is. The
//! account's intent is opened through the same read-only door the facts
//! are (`Annotations::open_read_only_for`), so the rows the CLI's ask
//! would price by are the ones priced here, and whatever stands at its
//! path that the door refuses — a directory, a file it cannot read — is
//! that refusal; only where nothing is at the path is the ask made with
//! an empty intent in memory, as an account with none answers. A guide to where to cut, never a bar:
//! `tools/ask-times.py` times an ask whole.
//! Never in the gate; run alone on the machine (C185).
//!
//! ```sh
//! cargo run --release -p acquisition-search --example ask-split -- "$SCRATCH/store"
//! cargo run --release -p acquisition-search --example ask-split -- "$SCRATCH/store" 1
//! ```
// A measurement asks the crate as a caller does, outside the tests' door
// (the crate's `clippy.toml`).
#![allow(clippy::disallowed_methods)]

use std::time::{Duration, Instant};

use acquisition_search::answer::Membership;
use acquisition_search::corpus::Split;
use acquisition_search::{Corpus, Realm, Request};
use acquisition_store::{Annotations, Index, Store, annotations_path};
use serde_json::json;

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let usage = "usage: ask-split <store-dir> [workers]";
    let Some(dir) = std::env::args().nth(1) else {
        return Err(usage.into());
    };
    let workers: Option<usize> = match std::env::args().nth(2) {
        Some(count) => Some(count.parse().map_err(|_| usage)?),
        None => None,
    };
    let request: Request = serde_json::from_value(json!({
        "scope": { "realm": "pc" },
        "query": { "text": "" },
        "view": { "rows": { "limit": 10 } },
    }))?;
    let started = Instant::now();
    let mock = std::path::Path::new(&dir).join("mock");
    let index = Index::load(&mock)?;
    let [account] = index.entries() else {
        return Err(format!("{} does not hold one account", mock.display()).into());
    };
    let uuid = account.uuid.as_deref().ok_or("the account has no uuid")?;
    let store = Store::open_read_only(&account.facts_path(&mock))?;
    // in memory only where nothing is at the path; anything else there
    // is the read-only door's to open or refuse
    let intent = match std::fs::symlink_metadata(annotations_path(&mock, uuid)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Annotations::open_memory_for(uuid)?,
        _ => Annotations::open_read_only_for(&mock, uuid)?,
    };
    let mut split = Split::default();
    let realm = Realm::parse("pc")?;
    let corpus = match workers {
        Some(workers) => Corpus::load_split_with(
            &store,
            &intent,
            Some(&realm),
            Membership::Live,
            workers,
            &mut split,
        )?,
        None => Corpus::load_split(&store, &intent, Some(&realm), Membership::Live, &mut split)?,
    };
    let evaluating = Instant::now();
    let answered = acquisition_search::answer(&corpus, &request)?;
    let evaluate = evaluating.elapsed();
    let serializing = Instant::now();
    let text = serde_json::to_string_pretty(&answered)?;
    let serialize = serializing.elapsed();
    let whole = started.elapsed();
    if text.is_empty() {
        return Err("the answer serialized to nothing".into());
    }
    let Split {
        rows,
        derive,
        class,
        after_rows,
        pricing_read,
        pricing_resolve,
        pricing_put,
        kept_read,
        kept_decode,
        placing,
        kept_write,
        rows_read,
        locations_derived,
        holdings_asked,
        holdings_carried,
        holdings_repriced,
        workers,
    } = split;
    let buckets = [
        ("rows", rows),
        ("derive", derive),
        ("class_and_category", class),
        ("after_rows", after_rows),
        ("pricing_read", pricing_read),
        ("pricing_resolve", pricing_resolve),
        ("pricing_put", pricing_put),
        ("kept_read", kept_read),
        ("kept_decode", kept_decode),
        ("placing", placing),
        ("kept_write", kept_write),
        ("evaluate", evaluate),
        ("serialize", serialize),
    ];
    let sum: Duration = buckets.iter().map(|(_, d)| *d).sum();
    let mut out = serde_json::Map::new();
    for (name, d) in buckets {
        out.insert(name.into(), json!(ms(d)));
    }
    out.insert("whole".into(), json!(ms(whole)));
    out.insert("rest".into(), json!(ms(whole.saturating_sub(sum))));
    out.insert("rows_read".into(), json!(rows_read));
    out.insert("locations_derived".into(), json!(locations_derived));
    out.insert("holdings_asked".into(), json!(holdings_asked));
    // a load from nothing carries none and prices none again
    out.insert("holdings_carried".into(), json!(holdings_carried));
    out.insert("holdings_repriced".into(), json!(holdings_repriced));
    out.insert("workers".into(), json!(workers));
    println!("{}", serde_json::Value::Object(out));
    Ok(())
}
