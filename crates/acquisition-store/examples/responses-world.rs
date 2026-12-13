//! Write a one-account mock world from a file of responses, through the
//! store's own ingest, and print the provider directory it wrote: the
//! world `tools/ask-times.py` times its asks over, and the owner-shaped
//! worlds `audits/corpus-memory-2026-12/measure.py` makes. Each line of
//! the file is one response as GGG would give it, recorded in the file's
//! order and all at one time, so a world is what its file says and
//! nothing else: `{"kind": …, "params": {…}, "body": {…}}`, its kind and
//! params a job's (`Endpoint::from_job`: `leagues`, `characters`,
//! `character` with its `name`, `stashes`, `stash` with its `id` and a
//! substash's `sub`). A line with no `params` is pc Standard's:
//! `{"kind": "stashes", "body": {…}}` for the league's list of tabs and
//! `{"kind": "stash", "id": "…", "body": {…}}` for one tab. For reads:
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
    index.record_login(NAME, UUID, false, at)?;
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
    let started = Instant::now();
    let mut recorded = 0u32;
    for line in std::io::BufReader::new(std::fs::File::open(&responses)?).lines() {
        let response: Value = serde_json::from_str(&line?)?;
        let kind = response["kind"].as_str().unwrap_or_default();
        let params = match response.get("params") {
            Some(params) => params.clone(),
            None => {
                let mut params = json!({ "realm": "pc", "league": "Standard" });
                if let Some(id) = response["id"].as_str() {
                    params["id"] = json!(id);
                }
                params
            }
        };
        let Some(endpoint) = Endpoint::from_job(kind, &params) else {
            return Err(
                format!("a line names no response a job records: {kind:?} {params}").into(),
            );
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
