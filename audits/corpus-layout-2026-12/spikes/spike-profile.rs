//! Spike (corpus-layout investigation, not for the tree): where a warm
//! ask's time goes. Opens a world as `corpus-bytes.rs` does, loads the pc
//! corpus through a holder, then per mode:
//!
//! - `loop <world> <ask> <secs> [places]`: answers the ask over and over
//!   for `secs` seconds, so `sample <pid>` sees one ask only; prints the
//!   pid before it starts and the count and mean after.
//! - `time <world> <ask|all> <runs> [places]`: median and range of `runs`
//!   answers after one untimed, by the crate's own worker rule, and on 1
//!   worker.
//! - `replica <world> <runs>`: times, outside the crate, copies of the
//!   serial work the answer does per match (`subject`'s coordinate set)
//!   and per item (the `0..n` scope, the `at` vector), to bound them.
//!
//! `places` scopes the ask to every place the corpus holds, each named
//! as a scope names one (`corpus-bytes.rs`, `scope_of`).

use std::collections::HashSet;
use std::time::{Duration, Instant};

use acquisition_search::answer::{Membership, answer_on};
use acquisition_search::{Corpus, Holder, Request};
use acquisition_store::{Annotations, Index, Store, annotations_path};
use serde_json::{Value, json};

type Failed = Box<dyn std::error::Error>;

const LIFE: &str = "\"# to maximum Life\"";

fn asks() -> Vec<(&'static str, Value)> {
    let rows =
        |text: &str| json!({ "query": { "text": text }, "view": { "rows": { "limit": 10 } } });
    vec![
        ("empty", rows("")),
        ("line", rows(&format!("{LIFE}>=90"))),
        ("total", rows("pseudo.total_ele_res>=80")),
        ("facts", rows("rarity=rare ilvl>=84")),
        ("pattern", rows("text~\"explo(de|sion)s?\"")),
        (
            "counted",
            json!({ "query": { "text": "" }, "view": { "counts": { "keys": ["class"] } } }),
        ),
        ("priced", rows("has:priced")),
        (
            "sorted",
            json!({ "query": { "text": format!("{LIFE}>=90") },
                    "view": { "rows": { "limit": 10, "sort": format!("line({LIFE}).arg1"), "desc": true } } }),
        ),
    ]
}

fn request(ask: &Value, places: Option<&[Value]>) -> Result<Request, Failed> {
    let mut r = ask.clone();
    r["scope"] = json!({ "realm": "pc", "membership": Membership::Live.as_str() });
    if let Some(places) = places {
        r["scope"]["places"] = json!(places);
    }
    Ok(serde_json::from_value(r)?)
}

fn every_place(corpus: &Corpus) -> Vec<Value> {
    let mut places = Vec::new();
    let mut seen: HashSet<(&str, &str, Option<&str>)> = HashSet::new();
    for h in corpus.items().iter() {
        let p = &h.place;
        if seen.insert((&p.kind, &p.id, p.league.as_deref())) {
            let mut place = json!({ "kind": p.kind, "id": p.id });
            if let Some(league) = &p.league
                && p.kind == "stash"
            {
                place["league"] = json!(league);
            }
            places.push(place);
        }
    }
    places
}

fn opened(dir: &str) -> Result<(std::path::PathBuf, Annotations), Failed> {
    let mock = std::path::Path::new(dir).join("mock");
    let index = Index::load(&mock)?;
    let [account] = index.entries() else {
        return Err(format!("{} does not hold one account", mock.display()).into());
    };
    let uuid = account.uuid.as_deref().ok_or("the account has no uuid")?;
    let intent = match std::fs::symlink_metadata(annotations_path(&mock, uuid)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Annotations::open_memory_for(uuid)?,
        _ => Annotations::open_read_only_for(&mock, uuid)?,
    };
    Ok((account.facts_path(&mock), intent))
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

fn spread(mut v: Vec<f64>) -> Value {
    v.sort_by(f64::total_cmp);
    json!({ "median": v[v.len() / 2], "min": v[0], "max": v[v.len() - 1], "runs": v.len() })
}

fn main() -> Result<(), Failed> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().ok_or("mode")?.as_str();
    let world = args.get(1).ok_or("world")?;
    let (path, intent) = opened(world)?;
    let store = Store::open_read_only(&path)?;
    let holder = Holder::new();
    let live = request(&json!({}), None)?;
    let t = Instant::now();
    let corpus = holder.corpus(&live, &store, &intent)?;
    eprintln!(
        "{}",
        json!({ "items": corpus.items().len(), "load_ms": ms(t.elapsed()) })
    );
    let scoped = args.iter().any(|a| a == "places");
    let places = scoped.then(|| every_place(&corpus));
    if let Some(p) = &places {
        eprintln!("{}", json!({ "places": p.len() }));
    }
    match mode {
        "loop" => {
            let name = args.get(2).ok_or("ask")?;
            let secs: f64 = args.get(3).ok_or("secs")?.parse()?;
            let ask = asks()
                .into_iter()
                .find(|(n, _)| n == name)
                .ok_or("no such ask")?
                .1;
            let r = request(&ask, places.as_deref())?;
            let matched = acquisition_search::answer(&corpus, &r)?.total.matched;
            println!("{}", json!({ "pid": std::process::id(), "ask": name, "matched": matched }));
            // give the sampler a moment to attach
            std::thread::sleep(Duration::from_millis(1500));
            println!("{}", json!({ "go": true }));
            let t = Instant::now();
            let mut n = 0usize;
            while t.elapsed().as_secs_f64() < secs {
                let m = acquisition_search::answer(&corpus, &r)?.total.matched;
                assert_eq!(m, matched);
                n += 1;
            }
            println!(
                "{}",
                json!({ "ask": name, "iterations": n, "mean_ms": ms(t.elapsed()) / n as f64 })
            );
        }
        "time" => {
            let which = args.get(2).ok_or("ask")?;
            let runs: usize = args.get(3).ok_or("runs")?.parse()?;
            for (name, ask) in asks() {
                if which != "all" && which != name {
                    continue;
                }
                let r = request(&ask, places.as_deref())?;
                for workers in [None, Some(1usize)] {
                    let go = || -> Result<usize, Failed> {
                        Ok(match workers {
                            None => acquisition_search::answer(&corpus, &r)?.total.matched,
                            Some(w) => {
                                answer_on(&corpus, &r, w, acquisition_store::now())?
                                    .total
                                    .matched
                            }
                        })
                    };
                    let matched = go()?;
                    let mut v = Vec::new();
                    for _ in 0..runs {
                        let t = Instant::now();
                        go()?;
                        v.push(ms(t.elapsed()));
                    }
                    println!(
                        "{}",
                        json!({ "ask": name, "workers": workers, "matched": matched, "scoped": scoped, "ms": spread(v) })
                    );
                }
            }
        }
        "replica" => {
            let runs: usize = args.get(2).ok_or("runs")?.parse()?;
            let items = corpus.items();
            let n = items.len();
            let mut coord = Vec::new();
            let mut at = Vec::new();
            let mut ref_set = Vec::new();
            let (mut headers, mut bytes, mut dense) = (Vec::new(), Vec::new(), Vec::new());
            let mut numbered: std::collections::HashMap<(&str, &str, &str, Option<&str>), u32> =
                std::collections::HashMap::new();
            let number_of: Vec<u32> = items
                .iter()
                .map(|h| {
                    let p = &h.place;
                    let next = numbered.len() as u32;
                    *numbered
                        .entry((&p.realm, &p.kind, &p.id, p.league.as_deref()))
                        .or_insert(next)
                })
                .collect();
            for _ in 0..runs {
                // `subject`: a set of owned 4-string coordinates, one built per match
                let t = Instant::now();
                let mut seen: HashSet<(String, String, String, Option<String>)> = HashSet::new();
                let mut kept = 0usize;
                for h in items.iter() {
                    let p = &h.place;
                    let league = (p.kind == "stash")
                        .then(|| p.league.as_deref().unwrap_or_default().to_string());
                    if seen.insert((p.realm.clone(), p.kind.clone(), p.id.clone(), league)) {
                        kept += 1;
                    }
                }
                coord.push(ms(t.elapsed()));
                assert!(kept > 0);
                // the same set keyed by borrowed texts
                let t = Instant::now();
                let mut seen: HashSet<(&str, &str, &str, Option<&str>)> = HashSet::new();
                for h in items.iter() {
                    let p = &h.place;
                    seen.insert((&p.realm, &p.kind, &p.id, p.league.as_deref()));
                }
                ref_set.push(ms(t.elapsed()));
                // reading what the set reads, hashing nothing: each text's
                // header (in the Held) and its first byte (on the heap)
                let t = Instant::now();
                let mut sum = 0usize;
                for h in items.iter() {
                    let p = &h.place;
                    sum += p.realm.len() + p.kind.len() + p.id.len();
                }
                headers.push(ms(t.elapsed()));
                let t = Instant::now();
                for h in items.iter() {
                    let p = &h.place;
                    sum += usize::from(p.realm.as_bytes().first().copied().unwrap_or(0))
                        + usize::from(p.kind.as_bytes().first().copied().unwrap_or(0))
                        + usize::from(p.id.as_bytes().first().copied().unwrap_or(0))
                        + usize::from(p.league.as_deref().and_then(|l| l.as_bytes().first().copied()).unwrap_or(0));
                }
                bytes.push(ms(t.elapsed()));
                // the same set over a dense place number: what a layout
                // that numbers places once would do (numbered here by a
                // map built outside the timing)
                let t = Instant::now();
                let mut seen_places = vec![false; numbered.len()];
                let mut distinct = 0usize;
                for &k in &number_of {
                    if !std::mem::replace(&mut seen_places[k as usize], true) {
                        distinct += 1;
                    }
                }
                dense.push(ms(t.elapsed()));
                assert!(sum > 0 && distinct == numbered.len());
                // the scope `0..n`, the `at` copy and one Vec<(usize, Vec<_>)> push each
                let t = Instant::now();
                let scope: Vec<usize> = (0..n).collect();
                let mut matches: Vec<(usize, Vec<u8>)> = Vec::new();
                for &i in &scope {
                    matches.push((i, Vec::new()));
                }
                let at2: Vec<usize> = matches.iter().map(|m| m.0).collect();
                let order: Vec<usize> = (0..matches.len()).collect();
                at.push(ms(t.elapsed()));
                assert_eq!(at2.len() + order.len(), 2 * n);
            }
            println!(
                "{}",
                json!({ "items": n, "places": numbered.len(), "subject_owned_coords": spread(coord), "borrowed_coords": spread(ref_set),
                        "read_headers": spread(headers), "read_first_bytes": spread(bytes), "dense_place_numbers": spread(dense),
                        "vectors": spread(at) })
            );
        }
        _ => return Err("mode: loop|time|replica".into()),
    }
    Ok(())
}
