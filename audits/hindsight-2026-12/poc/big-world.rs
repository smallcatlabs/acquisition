//! INVESTIGATION ONLY (scratch copy): write a one-account mock world from a
//! JSONL of responses, through the store's own ingest.
use acquisition_store::index::account_path;
use acquisition_store::{Endpoint, Index, Store};
use serde_json::{Value, json};
use std::io::BufRead;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let (Some(dir), Some(jsonl)) = (args.next(), args.next()) else {
        return Err("usage: big-world <store-dir> <responses.jsonl>".into());
    };
    let mock = std::path::Path::new(&dir).join("mock");
    std::fs::create_dir_all(&mock)?;
    let at = acquisition_store::now();
    let (name, uuid) = ("Bench#0001", "00000000-0000-4000-8000-00000000be9c");
    let mut index = Index::load(&mock)?;
    index.record_login(name, uuid, false, at, &[])?;
    let mut store = Store::open(&account_path(&mock, name))?;
    store.record(&Endpoint::Profile, &json!({}), 200, &json!({"uuid": uuid, "name": name}), at)?;
    store.record(&Endpoint::Leagues, &json!({}), 200,
        &json!({"leagues": [{"id": "Standard", "realm": "pc"}]}), at)?;
    let params = json!({"realm": "pc", "league": "Standard"});
    let t0 = std::time::Instant::now();
    let mut n = 0u32;
    for line in std::io::BufReader::new(std::fs::File::open(&jsonl)?).lines() {
        let v: Value = serde_json::from_str(&line?)?;
        let endpoint = match v["kind"].as_str() {
            Some("stashes") => Endpoint::Stashes { realm: "pc".into(), league: "Standard".into() },
            Some("stash") => Endpoint::Stash {
                realm: "pc".into(), league: "Standard".into(),
                id: v["id"].as_str().unwrap().into(), sub: None,
            },
            other => return Err(format!("unknown kind {other:?}").into()),
        };
        store.record(&endpoint, &params, 200, &v["body"], at)?;
        n += 1;
    }
    eprintln!("{n} responses ingested in {:?}", t0.elapsed());
    println!("{}", mock.display());
    Ok(())
}
