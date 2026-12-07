//! A store of about the owner's size, written through the store's own
//! ingest, for the examples that time the engine over one (C185, a
//! measurement runs alone): 400 tabs of pc Standard and 44,000 rings,
//! spread unevenly so one tab holds the most.

use acquisition_store::{Endpoint, FactsWriter};
use serde_json::{Value, json};

pub const TABS: usize = 400;
pub const ITEMS: usize = 44_000;
/// The account the store records, which an intent file is opened for.
pub const ACCOUNT: &str = "u-cost";

/// A rare ring of level 84 with a life line and a resistance.
pub fn ring(id: &str, life: u64, res: u64) -> Value {
    json!({ "id": id, "name": "Doom Loop", "typeLine": "Two-Stone Ring",
            "baseType": "Two-Stone Ring", "rarity": "Rare", "frameTypeId": "Rare",
            "identified": true, "ilvl": 84, "x": 0, "y": 0,
            "explicitMods": [format!("+{life} to maximum Life"),
                             format!("+{res}% to Fire Resistance")] })
}

/// The `k`th ring of a generated store: its life and resistance spread
/// by `k`.
pub fn nth_ring(k: usize) -> Value {
    ring(
        &format!("i{k:06}"),
        (k * 37 % 120) as u64,
        (k * 13 % 50) as u64,
    )
}

/// A new store at `dir/facts.db` holding the account, the tabs and the
/// rings; refused where the directory already holds one.
pub fn store(dir: &str) -> Result<FactsWriter, Box<dyn std::error::Error>> {
    let path = std::path::Path::new(dir).join("facts.db");
    if path.exists() {
        return Err(format!("{} already holds a store", path.display()).into());
    }
    std::fs::create_dir_all(dir)?;
    let mut store = FactsWriter::open(&path)?;
    store.record(
        &Endpoint::Profile,
        &json!({}),
        200,
        &json!({ "uuid": ACCOUNT, "name": "Cost" }),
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
        let items: Vec<Value> = (0..share).map(|i| nth_ring(written + i)).collect();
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
    Ok(store)
}
