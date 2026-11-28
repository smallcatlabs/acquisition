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

use std::time::Instant;

use acquisition_search::{Corpus, Realm, Request};
use acquisition_store::{Annotations, Endpoint, Store};
use serde_json::{Value, json};

const TABS: usize = 400;
const ITEMS: usize = 44_000;

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// A rare ring of level 84 with a life line and a resistance.
fn ring(id: &str, life: u64, res: u64) -> Value {
    json!({ "id": id, "name": "Doom Loop", "typeLine": "Two-Stone Ring",
            "baseType": "Two-Stone Ring", "rarity": "Rare", "frameTypeId": "Rare",
            "identified": true, "ilvl": 84, "x": 0, "y": 0,
            "explicitMods": [format!("+{life} to maximum Life"),
                             format!("+{res}% to Fire Resistance")] })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Some(dir) = std::env::args().nth(1) else {
        return Err("usage: scoped-cost <a scratch directory>".into());
    };
    let path = std::path::Path::new(&dir).join("facts.db");
    if path.exists() {
        return Err(format!("{} already holds a store", path.display()).into());
    }
    std::fs::create_dir_all(&dir)?;
    let mut store = Store::open(&path)?;
    store.record(
        &Endpoint::Profile,
        &json!({}),
        200,
        &json!({ "uuid": "u-cost", "name": "Cost" }),
        1,
    )?;
    let tab_id = |n: usize| format!("t{n:03}");
    let tabs: Vec<Value> = (0..TABS)
        .map(|n| json!({ "id": tab_id(n), "name": format!("Tab {n}"), "type": "PremiumStash", "index": n }))
        .collect();
    store.record(
        &Endpoint::Stashes {
            realm: "pc".into(),
            league: "Standard".into(),
        },
        &json!({ "realm": "pc", "league": "Standard" }),
        200,
        &json!({ "stashes": tabs }),
        2,
    )?;
    // the items spread unevenly, so one tab holds the most: tab n holds a
    // share that grows with n, the rest of the 44,000 to the last
    let mut written = 0usize;
    for n in 0..TABS {
        let share = match n + 1 == TABS {
            true => ITEMS - written,
            false => (ITEMS * 2 * (n + 1)) / (TABS * (TABS + 1)),
        };
        let items: Vec<Value> = (0..share)
            .map(|i| {
                let k = written + i;
                ring(
                    &format!("i{k:06}"),
                    (k * 37 % 120) as u64,
                    (k * 13 % 50) as u64,
                )
            })
            .collect();
        written += share;
        store.record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: tab_id(n),
                sub: None,
            },
            &json!({ "realm": "pc", "league": "Standard", "id": tab_id(n) }),
            200,
            &json!({ "stash": { "id": tab_id(n), "name": format!("Tab {n}"),
                                "type": "PremiumStash", "items": items } }),
            10 + n as i64,
        )?;
    }
    let intent = Annotations::open_memory_for("u-cost")?;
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
