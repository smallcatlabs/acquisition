//! Write a one-account mock world from a file of responses, through the
//! store's own ingest, and print the provider directory it wrote: the
//! world `tools/ask-times.py` times its asks over. Each line of the file
//! is one response as GGG would give it, `{"kind": "stashes", "body":
//! {…}}` for the league's list of tabs and `{"kind": "stash", "id": "…",
//! "body": {…}}` for one tab, all of pc Standard and all recorded at one
//! time, so a world is what its file says and nothing else. For reads:
//! run `acq` over it with `ACQ_PROVIDER=mock`, `ACQ_STORE_DIR=<dir>` and
//! `ACQ_NO_SPAWN=1` (the mock-session skill). Never in the gate.
//!
//! ```sh
//! cargo run --release -p acquisition-store --example responses-world -- <store-dir> <responses.jsonl>
//! ```

use std::io::BufRead;
use std::time::Instant;

use acquisition_store::{Endpoint, FactsWriter, Index};
use serde_json::{Value, json};

/// The account every such world holds.
const NAME: &str = "Bench#0001";
const UUID: &str = "00000000-0000-4000-8000-00000000be9c";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let (Some(dir), Some(responses)) = (args.next(), args.next()) else {
        return Err("usage: responses-world <store-dir> <responses.jsonl>".into());
    };
    let mock = std::path::Path::new(&dir).join("mock");
    if mock.exists() {
        return Err(format!("{} already holds a mock world", dir).into());
    }
    std::fs::create_dir_all(&mock)?;
    let at = acquisition_store::now();
    let mut index = Index::load(&mock)?;
    index.record_login(NAME, UUID, false, at, &[])?;
    let facts = index
        .by_id(UUID)
        .ok_or("the index just written names no entry for the account")?
        .facts_path(&mock);
    let mut store = FactsWriter::open(&facts)?;
    store.record(
        &Endpoint::Profile,
        &json!({}),
        200,
        &json!({ "uuid": UUID, "name": NAME }),
        at,
    )?;
    store.record(
        &Endpoint::Leagues,
        &json!({}),
        200,
        &json!({ "leagues": [{ "id": "Standard", "realm": "pc" }] }),
        at,
    )?;
    let (realm, league) = ("pc".to_string(), "Standard".to_string());
    let params = json!({ "realm": realm, "league": league });
    let started = Instant::now();
    let mut recorded = 0u32;
    for line in std::io::BufReader::new(std::fs::File::open(&responses)?).lines() {
        let response: Value = serde_json::from_str(&line?)?;
        let endpoint = match (response["kind"].as_str(), response["id"].as_str()) {
            (Some("stashes"), _) => Endpoint::Stashes {
                realm: realm.clone(),
                league: league.clone(),
            },
            (Some("stash"), Some(id)) => Endpoint::Stash {
                realm: realm.clone(),
                league: league.clone(),
                id: id.to_string(),
                sub: None,
            },
            (kind, _) => {
                return Err(format!(
                    "a line is neither a stashes nor a stash with an id: {kind:?}"
                )
                .into());
            }
        };
        store.record(&endpoint, &params, 200, &response["body"], at)?;
        recorded += 1;
    }
    eprintln!(
        "{recorded} responses recorded in {:.1} s",
        started.elapsed().as_secs_f64()
    );
    println!("{}", mock.display());
    Ok(())
}
