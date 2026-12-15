//! C204 (a scope may name places): what an answer scoped to one tab
//! costs beside the same rows asked by the tab's terms. Writes a store
//! of about the owner's size under the directory it is given — 400 tabs
//! of pc Standard and 44,000 rings, through the store's own ingest —
//! takes the tab of most items, asks its rows under
//! `pseudo.total_life>=70` with a limit of its items, once scoped to the
//! tab (`scope.places`) and once by its terms (`id:<tab>
//! league=Standard` before the query, over the realm), checks the two
//! hold one set of rows, and prints the median of twenty `answer` calls
//! each over the one corpus. Never in the gate; run alone on the
//! machine (C185): `cargo run --release -p acquisition-search --example
//! scoped-cost -- <a scratch directory>`.
// A measurement asks the crate as a caller does, outside the tests' door
// (the crate's `clippy.toml`).
#![allow(clippy::disallowed_methods)]

#[path = "generated/mod.rs"]
mod generated;

use std::time::Instant;

use acquisition_search::{Corpus, Realm, Request};
use acquisition_store::Annotations;
use serde_json::{Value, json};

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Some(dir) = std::env::args().nth(1) else {
        return Err("usage: scoped-cost <a scratch directory>".into());
    };
    let store = generated::store(&dir)?;
    let intent = Annotations::open_memory_for(generated::ACCOUNT)?;
    let corpus = Corpus::load(&store, &intent, Some(&Realm::parse("pc")?))?;
    let held = store.tabs("pc", "Standard")?;
    let most = held.iter().max_by_key(|t| t.item_count).ok_or("no tab")?;
    let limit = usize::try_from(most.item_count)?;
    let ask = |scope: Value, text: String| -> Result<Request, serde_json::Error> {
        serde_json::from_value(json!({
            "scope": scope,
            "query": { "text": text },
            "view": { "rows": { "limit": limit } },
        }))
    };
    let query = "pseudo.total_life>=70";
    let scoped = ask(
        json!({ "realm": "pc", "places": [{ "kind": "stash", "id": most.id, "league": "Standard" }] }),
        query.to_string(),
    )?;
    let by_terms = ask(
        json!({ "realm": "pc" }),
        format!("id:{} league=Standard {query}", most.id),
    )?;
    let rows = |request: &Request| -> Result<Vec<String>, Box<dyn std::error::Error>> {
        Ok(acquisition_search::answer(&corpus, request)?
            .rows
            .into_iter()
            .map(|r| r.id)
            .collect())
    };
    let (a, b) = (rows(&scoped)?, rows(&by_terms)?);
    if a != b {
        return Err("the scoped rows are not the rows its terms select".into());
    }
    let timed = |request: &Request| -> Result<f64, Box<dyn std::error::Error>> {
        let mut ms = Vec::new();
        for _ in 0..20 {
            let t = Instant::now();
            acquisition_search::answer(&corpus, request)?;
            ms.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        Ok(median(ms))
    };
    let (scoped_ms, terms_ms) = (timed(&scoped)?, timed(&by_terms)?);
    println!(
        "{} tabs, {} items; tab {} of {} items, {} rows under `{query}`: scoped {scoped_ms:.2} ms, by its terms {terms_ms:.2} ms (median of 20 each), {:.1}x",
        held.len(),
        corpus.items().len(),
        most.id,
        most.item_count,
        a.len(),
        terms_ms / scoped_ms
    );
    Ok(())
}
