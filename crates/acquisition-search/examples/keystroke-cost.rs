//! What a keystroke of the read-only window costs in the engine, with no
//! window in it (`roadmap/briefs/desktop-window-design.md`, G1): over a
//! store of about the owner's size — `generated`'s 400 tabs and 44,000
//! rings, and 8 characters of 25 rings each, through the store's own
//! ingest — and one held corpus, under `pseudo.total_life>=70`, the
//! median of twenty of each part of an ask: the holder's check before
//! it (`Holder::corpus`, C98), the league's tabs and characters counted
//! (`HeldPlaces::asked`, one evaluation), the rows of the tab of most
//! items in view (a scope of that tab, C204, fifty rows) and the item of
//! its first row (`Corpus::shown`); then their sum. Refused where that
//! tab holds no match. Never in the gate; run alone on the machine
//! (C185): `cargo run --release -p acquisition-search --example
//! keystroke-cost -- <a scratch directory>`.
// A measurement asks the crate as a caller does, outside the tests' door
// (the crate's `clippy.toml`).
#![allow(clippy::disallowed_methods)]

#[path = "generated/mod.rs"]
mod generated;

use std::time::Instant;

use acquisition_search::answer::{Request, Scope};
use acquisition_search::places::{Asking, HeldPlaces, Reading};
use acquisition_search::{Holder, Realm};
use acquisition_store::{Annotations, Endpoint};
use serde_json::{Value, json};

const CHARACTERS: usize = 8;
const WORN: usize = 25;
const QUERY: &str = "pseudo.total_life>=70";
const ROWS: usize = 50;

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// The median of twenty runs of `run`, in milliseconds.
fn timed(
    mut run: impl FnMut() -> Result<(), Box<dyn std::error::Error>>,
) -> Result<f64, Box<dyn std::error::Error>> {
    let mut ms = Vec::new();
    for _ in 0..20 {
        let t = Instant::now();
        run()?;
        ms.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    Ok(median(ms))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Some(dir) = std::env::args().nth(1) else {
        return Err("usage: keystroke-cost <a scratch directory>".into());
    };
    let mut store = generated::store(&dir)?;
    let character = |n: usize| format!("Char{n}");
    let listed: Vec<Value> = (0..CHARACTERS)
        .map(|n| json!({ "id": format!("c{n}"), "name": character(n), "league": "Standard", "level": 90 }))
        .collect();
    store.record(
        &Endpoint::Characters { realm: "pc".into() },
        &json!({ "realm": "pc" }),
        200,
        &json!({ "characters": listed }),
        1_000,
    )?;
    for n in 0..CHARACTERS {
        let worn: Vec<Value> = (0..WORN)
            .map(|i| generated::nth_ring(generated::ITEMS + n * WORN + i))
            .collect();
        store.record(
            &Endpoint::Character {
                realm: "pc".into(),
                name: character(n),
            },
            &json!({ "realm": "pc", "name": character(n) }),
            200,
            &json!({ "character": { "id": format!("c{n}"), "name": character(n),
                                    "league": "Standard", "level": 90,
                                    "equipment": [], "inventory": worn } }),
            1_001 + n as i64,
        )?;
    }
    let intent = Annotations::open_memory_for(generated::ACCOUNT)?;
    let holder = Holder::new();
    let at = Reading {
        store: &store,
        intent: &intent,
        holder: &holder,
    };
    let now = acquisition_store::now();
    let held = HeldPlaces::read(at, "pc", "Standard", now)?;
    let live = Request {
        scope: Scope {
            realm: Some(Realm::parse("pc")?),
            ..Scope::default()
        },
        ..Request::default()
    };
    let corpus = holder.corpus(&live, &store, &intent)?;
    let asking = Asking {
        query: Some(QUERY.to_string()),
        ..Asking::default()
    };
    let league = held.asked(&corpus, &asking, now)?;
    let most = league
        .tabs
        .every()
        .into_iter()
        .max_by_key(|place| place.item_count())
        .ok_or("the league holds no tab")?;
    let rows: Request = serde_json::from_value(json!({
        "scope": { "realm": "pc", "places": [{ "kind": "stash", "id": most.id(), "league": "Standard" }] },
        "query": { "text": QUERY },
        "view": { "rows": { "limit": ROWS } },
    }))?;
    let answered = acquisition_search::answer(&corpus, &rows)?;
    let first = answered
        .rows
        .first()
        .ok_or("the tab of most items holds no match")?
        .id
        .clone();
    corpus
        .shown(&first, now)?
        .ok_or("the first row's item is not held")?;

    let check = timed(|| {
        holder.corpus(&live, &store, &intent)?;
        Ok(())
    })?;
    let counted = timed(|| {
        held.asked(&corpus, &asking, now)?;
        Ok(())
    })?;
    let in_view = timed(|| {
        acquisition_search::answer(&corpus, &rows)?;
        Ok(())
    })?;
    let item = timed(|| {
        corpus.shown(&first, now)?;
        Ok(())
    })?;
    println!(
        "{} items in {} tabs and {CHARACTERS} characters; `{QUERY}`, {} matches, {} in tab {} of {} items: \
         check {check:.2} ms, league counted {counted:.2} ms, {} rows in view {in_view:.2} ms, \
         shown item {item:.3} ms; a keystroke {:.2} ms (medians of 20)",
        corpus.items().len(),
        generated::TABS,
        league.tabs.query.as_ref().map_or(0, |q| q.total.matched),
        answered.total.matched,
        most.id(),
        most.item_count(),
        answered.rows.len(),
        check + counted + in_view + item,
    );
    Ok(())
}
