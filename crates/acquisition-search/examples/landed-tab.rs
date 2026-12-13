//! What one landed tab costs a process that holds the corpus (C98, the
//! consumer holds the corpus and checks before every answer): over a
//! world `responses-world` wrote from a file of responses, a holder
//! loads the pc corpus, then the file's first tab is recorded again ten
//! times, one item short and whole by turns, and each time the holder is
//! asked for the corpus. Printed as one JSON line: the items held, the
//! load from nothing and each landing, in milliseconds. A landing is
//! refused where the corpus it gave does not hold the tab as recorded,
//! by the ids of its items, or holds another count beside it, so a
//! check that answered with the corpus it had is no landing. It
//! writes to the world it is given, and leaves it holding the items it
//! held: `tools/ask-times.py` runs it after the asks. It allocates
//! through the system's allocator, as the desktop window and the MCP
//! server do; `acq web` allocates through mimalloc (C213), which this
//! does not measure. Never in the gate; run alone on the machine (C185).
//!
//! ```sh
//! cargo run --release -p acquisition-search --example landed-tab -- <store-dir> <responses.jsonl>
//! ```

use std::collections::BTreeSet;
use std::io::BufRead;
use std::time::Instant;

use acquisition_search::answer::{Request, Scope};
use acquisition_search::{Holder, Realm};
use acquisition_store::{Annotations, Endpoint, FactsWriter, Index};
use serde_json::{Value, json};

/// Even, so the last landing is the tab whole.
const LANDINGS: usize = 10;

/// The first tab of the responses: its id and its body.
fn first_tab(responses: &str) -> Result<(String, Value), Box<dyn std::error::Error>> {
    for line in std::io::BufReader::new(std::fs::File::open(responses)?).lines() {
        let mut response: Value = serde_json::from_str(&line?)?;
        if response["kind"] == "stash"
            && let Some(id) = response["id"].as_str()
        {
            return Ok((id.to_string(), response["body"].take()));
        }
    }
    Err("the responses hold no tab".into())
}

/// The ids of the items a tab's body lists.
fn ids(body: &Value) -> Result<BTreeSet<&str>, Box<dyn std::error::Error>> {
    body["stash"]["items"]
        .as_array()
        .ok_or("the tab's body lists no items")?
        .iter()
        .map(|item| item["id"].as_str().ok_or("an item has no id".into()))
        .collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let (Some(dir), Some(responses)) = (args.next(), args.next()) else {
        return Err("usage: landed-tab <store-dir> <responses.jsonl>".into());
    };
    let mock = std::path::Path::new(&dir).join("mock");
    let index = Index::load(&mock)?;
    let [account] = index.entries() else {
        return Err(format!("{} does not hold one account", mock.display()).into());
    };
    let uuid = account.uuid.as_deref().ok_or("the account has no uuid")?;
    let mut store = FactsWriter::open(&account.facts_path(&mock))?;
    let intent = Annotations::open_memory_for(uuid)?;
    let (id, whole) = first_tab(&responses)?;
    let mut short = whole.clone();
    let items = short["stash"]["items"]
        .as_array_mut()
        .ok_or("the tab's body lists no items")?;
    if items.pop().is_none() {
        return Err("the tab holds no item to take away".into());
    }
    let endpoint = Endpoint::Stash {
        realm: "pc".into(),
        league: "Standard".into(),
        id: id.clone(),
        sub: None,
    };
    let params = json!({ "realm": "pc", "league": "Standard" });

    let holder = Holder::new();
    let live = Request {
        scope: Scope {
            realm: Some(Realm::parse("pc")?),
            ..Scope::default()
        },
        ..Request::default()
    };
    let started = Instant::now();
    let held = holder.corpus(&live, &store, &intent)?.items().len();
    let load = started.elapsed().as_secs_f64() * 1000.0;

    let mut landings = Vec::new();
    for round in 0..LANDINGS {
        let (body, expected) = match round % 2 {
            0 => (&short, held - 1),
            _ => (&whole, held),
        };
        store.record(&endpoint, &params, 200, body, acquisition_store::now())?;
        let started = Instant::now();
        let corpus = holder.corpus(&live, &store, &intent)?;
        landings.push(started.elapsed().as_secs_f64() * 1000.0);
        let in_tab: BTreeSet<String> = corpus
            .items()
            .filter(|held| held.place().id() == id)
            .map(|held| held.id().to_string())
            .collect();
        let in_tab: BTreeSet<&str> = in_tab.iter().map(String::as_str).collect();
        if in_tab != ids(body)? || corpus.items().len() != expected {
            return Err(format!(
                "landing {round} gave a corpus of {} items, {} of them in the tab, where the tab as recorded holds {} and makes {expected}",
                corpus.items().len(),
                in_tab.len(),
                ids(body)?.len()
            )
            .into());
        }
    }
    println!(
        "{}",
        json!({ "items": held, "load_ms": load, "landing_ms": landings })
    );
    Ok(())
}
