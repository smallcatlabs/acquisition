//! What a held corpus costs and where its bytes go
//! (`roadmap/briefs/corpus-bytes.md`): one process does one thing over a
//! world, opened as `ask-split.rs` opens it (the mock account, its facts
//! read-only, its intent through the read-only door or empty in memory
//! where nothing is at its path), and prints JSON lines.
//! `audits/corpus-memory-2026-12/measure.py` drives it and reads the
//! process from outside; it allocates through the system's allocator and
//! counts nothing of its own (C213, one program declares an allocator).
//! Never in the gate; run alone on the machine (C185, a measurement runs
//! alone).
//!
//! ```sh
//! corpus-bytes <mode> <store-dir> [--hold] [--decode N] [--workers N] [--ask NAME|all]
//!              [--scopes N,N,…] [--runs N] [--loads N] [--landings N] [--responses FILE]
//!              [--answering | --idle]
//! ```
//!
//! Every mode prints a line `{"checkpoint": …, "pid": …}` where it
//! passes one, and under `--hold` then waits for a line on stdin (or its
//! end) before it goes on: the store and the intent open, the corpus
//! held, its index of ids made, each ask answered, each reload. The
//! modes:
//!
//! - `open`: the store and the intent opened, and the exit.
//! - `load`: then the pc corpus loaded, live, the kept file's decode on
//!   `--decode` workers where it is given; whether the load derived or
//!   read what was kept is its line's `locations_derived`. Every mode
//!   that loads so passes three checkpoints before its own work: `load`,
//!   the corpus held, and `ids`, after one `Corpus::held` of its first
//!   item, which makes the corpus's index of ids where the load did not
//!   (a live load makes it only where an item is socketed in another
//!   location's item; the line's `ms`, the call's time, says which), so
//!   the index is the difference of the two readings; then `shown`,
//!   after one `Corpus::shown` of that item, which adds what showing a
//!   first item makes beside the index. Then a line `gone`: the ids a live read leaves out, as the
//!   store's rows give them (`CorpusHeader::gone`), by kind, with their
//!   bytes, which the corpus keeps in its map of what left. Then a line
//!   `bytes`: what the corpus holds by bytes, each table and column by
//!   name, from their lengths (`Corpus::bytes`, the corpus layout's
//!   decision 9), and their total.
//! - `ask`: then the ask `--ask` names (default `empty`; `all` is the
//!   nine in turn), each once, on `--workers` workers through
//!   `answer::answer_on` where it is given and by the crate's own rule
//!   where not.
//! - `warm`: a holder (`Holder::corpus`) loads, then each of the nine
//!   asks `--runs` times (default 11) after one untimed, then `priced`
//!   so again over a scope that names places (C204): `scoped`, every
//!   location that holds an item, whose matches are the unscoped ask's,
//!   and `one`, the corpus's first item's location, each on `--workers`
//!   workers through `answer::answer_on` where it is given and by the
//!   crate's own rule where not, its line naming the count given; then
//!   the holder's check over the corpus it holds, as `keystroke-cost.rs`
//!   times it: each one's median and range in milliseconds.
//! - `sweep`: over scopes of the first tabs in the corpus's order that
//!   hold each count of `--scopes` (default 4000,8000,22000,44000,113000,
//!   1000000; a count past the corpus is left out, and the corpus whole
//!   is always one), each ask on 1, 2, 4, 8 and every core through
//!   `answer::answer_on`, `--runs` times after one untimed: its median
//!   and range. A tab is taken whole, so a scope's line carries the
//!   count asked (`asked`) and the items its places hold as the answer
//!   counts them (`items`).
//! - `reload`: a holder loads `--loads` times (default 40), membership
//!   `live` and `all` by turns, a checkpoint after each.
//! - `landing`: writes. A holder loads, then the first tab of the
//!   responses file `--responses` names is recorded again `--landings`
//!   times (default 200), short of its last item and whole by turns, as
//!   `landed-tab.rs` records it, each landing checked and a checkpoint
//!   after it. A landing is checked by the ids the body's item tree
//!   carries, each item and each gem socketed in it as the store's ingest
//!   lifts them: the corpus holds exactly those in the tab and, beside
//!   them, what it held outside the tab at the first load. The first
//!   tab is the file's first `stash` line with an item, at the
//!   coordinate its `params` name (pc Standard where it names none, as
//!   `responses-world` reads it). Under `--answering`, an ask (the one
//!   `--ask` names, `empty` where none) answers over the corpus held
//!   before each landing, again and again, from before the tab is recorded until after the
//!   checkpoint, which so reads the next corpus made with an ask still
//!   answering over the last (the design's decision 11). Under `--idle`
//!   the corpus before each landing is held as under `--answering`, and
//!   no ask answers over it: what two corpora hold, apart from what an
//!   ask allocates. The world is left holding what it held.
//! - `doubling`: writes; the worst made to happen (the corpus layout's decision
//!   10). A holder loads, then the first tab is recorded again and again,
//!   each time with a text on each of its items that no earlier landing
//!   and no other item carried (its `descrText`, a word of the landing's
//!   own and the item's and a filler sized so the tables double in about
//!   `--landings` landings), an ask (as under `landing`) answering over the corpus before it from
//!   before the tab is recorded until after the checkpoint, as
//!   `landing --answering` reads, or held idle as `landing --idle` holds
//!   it under `--idle`. It stops after the landing whose corpus
//!   is a whole load (`Corpus::tables_bytes`), so that landing is read
//!   with the doubled corpus still answering, and refuses where none
//!   comes in four times `--landings`. Each landing's line carries the
//!   tables' bytes and what they held at the last whole load. The tab is
//!   then recorded whole once more, unread, so the world is left holding
//!   what it held.
//!
//! The first eight asks are `tools/ask-times.py`'s (`ASKS`), each written
//! here as the request `acq --json search --realm pc --limit 10` sends
//! for its words: `empty`, `line`, `total`, `facts`, `pattern`,
//! `counted`, `priced`, `sorted`. The ninth, `named`, is every item
//! ordered by name (`--sort name`): the one order over every match the
//! eight do not hold, kept out of `ask-times.py` so its block of eight
//! stays comparable.
//!
//! The walk of a held item's fields, the vocabulary and what a layout
//! would save, which read the corpus's structs past its handles, are
//! `crates/acquisition-search/examples/corpus-bytes.rs` at `3eab1f2b5`.
// A measurement asks the crate as a caller does, outside the tests' door
// (the crate's `clippy.toml`).
#![allow(clippy::disallowed_methods)]

use std::collections::{BTreeMap, HashSet};
use std::io::{BufRead, Write};
use std::sync::Arc;
use std::time::Instant;

use acquisition_search::answer::{Membership, answer_on};
use acquisition_search::corpus::{ItemRef, Split};
use acquisition_search::{Corpus, Holder, Realm, Request};
use acquisition_store::{
    Annotations, Endpoint, FactsWriter, Index, RealmScope, Store, annotations_path,
};
use serde_json::{Value, json};

type Failed = Box<dyn std::error::Error>;

const LIFE: &str = "\"# to maximum Life\"";

// ---- the asks -----------------------------------------------------------------------------------

/// `tools/ask-times.py`'s eight asks, as the request `acq --json search
/// --realm pc --limit 10` sends for each one's words, then `named`, the
/// module doc's ninth.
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
        (
            "named",
            json!({ "query": { "text": "" }, "view": { "rows": { "limit": 10, "sort": "name" } } }),
        ),
    ]
}

fn request(
    ask: &Value,
    places: Option<&[Value]>,
    membership: Membership,
) -> Result<Request, Failed> {
    let mut r = ask.clone();
    r["scope"] = json!({ "realm": "pc", "membership": membership.as_str() });
    if let Some(places) = places {
        r["scope"]["places"] = json!(places);
    }
    Ok(serde_json::from_value(r)?)
}

/// The one ask a landing's answering names (`--ask`, `empty` where it
/// names none): `all` is no one ask.
fn answered(name: &str) -> Result<Value, Failed> {
    match name {
        "all" => Err("a landing answers one ask: name it".into()),
        name => Ok(chosen(name)?.remove(0).1),
    }
}

fn chosen(name: &str) -> Result<Vec<(&'static str, Value)>, Failed> {
    let all = asks();
    if name == "all" {
        return Ok(all);
    }
    let one: Vec<_> = all.into_iter().filter(|(n, _)| *n == name).collect();
    if one.is_empty() {
        let names: Vec<_> = asks().into_iter().map(|(n, _)| n).collect();
        return Err(format!(
            "no ask is named {name}: name one of {} or all",
            names.join(", ")
        )
        .into());
    }
    Ok(one)
}

fn ms_since(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

/// The median and the range of `times`.
fn spread(mut times: Vec<f64>) -> Value {
    times.sort_by(f64::total_cmp);
    let n = times.len();
    let median = if n % 2 == 1 {
        times[n / 2]
    } else {
        (times[n / 2 - 1] + times[n / 2]) / 2.0
    };
    json!({ "median": median, "min": times[0], "max": times[n - 1], "runs": n })
}

/// `runs` timed answers after one untimed, each on `workers` or by the
/// crate's rule: their spread and the count matched, the same each time.
fn timed(
    corpus: &Corpus,
    r: &Request,
    workers: Option<usize>,
    runs: usize,
) -> Result<(Value, usize), Failed> {
    let answer = |r: &Request| -> Result<usize, Failed> {
        Ok(match workers {
            Some(w) => {
                answer_on(corpus, r, w, acquisition_store::now())?
                    .total
                    .matched
            }
            None => acquisition_search::answer(corpus, r)?.total.matched,
        })
    };
    let matched = answer(r)?;
    let mut times = Vec::with_capacity(runs);
    for _ in 0..runs {
        let t = Instant::now();
        if answer(r)? != matched {
            return Err("two answers of one ask matched different counts".into());
        }
        times.push(ms_since(t));
    }
    Ok((spread(times), matched))
}

/// The places of a scope of at least `size` items: the first locations
/// in the corpus's order until their items reach it, each as a scope
/// names one; none where the size is the corpus whole. Beside them the
/// items the scope holds, as the answer counts them, never the count
/// asked for: a location is taken whole.
fn scope_of(corpus: &Corpus, size: usize) -> Result<(Option<Vec<Value>>, usize), Failed> {
    let items = corpus.items();
    if size >= items.len() {
        return Ok((None, items.len()));
    }
    let places = places_holding(items.take(size));
    let every = request(
        &json!({ "view": { "rows": { "limit": 0 } } }),
        Some(&places),
        Membership::Live,
    )?;
    let held = acquisition_search::answer(corpus, &every)?.total.matched;
    Ok((Some(places), held))
}

/// The location of each of `items`, each once in the order first met, as
/// a scope names it.
fn places_holding<'a>(items: impl IntoIterator<Item = ItemRef<'a>>) -> Vec<Value> {
    let mut places: Vec<Value> = Vec::new();
    let mut seen: HashSet<(&str, &str, Option<&str>)> = HashSet::new();
    for h in items {
        let p = h.place();
        if seen.insert((p.kind(), p.id(), p.league())) {
            let mut place = json!({ "kind": p.kind(), "id": p.id() });
            if let Some(league) = p.league()
                && p.kind() == "stash"
            {
                place["league"] = json!(league);
            }
            places.push(place);
        }
    }
    places
}

// ---- opening and the checkpoints ----------------------------------------------------------------

fn out(line: Value) {
    let mut stdout = std::io::stdout().lock();
    // a closed pipe ends the run where the next line is written
    let _ = writeln!(stdout, "{line}");
    let _ = stdout.flush();
}

/// A checkpoint: its line, then under `--hold` a line read from stdin.
fn checkpoint(hold: bool, name: &str, mut more: Value) {
    more["checkpoint"] = json!(name);
    more["pid"] = json!(std::process::id());
    out(more);
    if hold {
        let mut line = String::new();
        let _ = std::io::stdin().lock().read_line(&mut line);
    }
}

/// The account's facts path and its intent, as `ask-split.rs` finds them.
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

/// The `ids` checkpoint, after one `Corpus::held` of the corpus's first
/// item, which makes its index of ids where the load did not; then the
/// `shown` checkpoint, after one `Corpus::shown` of it, which adds what
/// showing an item first makes (the category tables), so neither is
/// counted as the other.
fn indexed(corpus: &Corpus, hold: bool) -> Result<(), Failed> {
    let first = corpus.items().next().map(|h| h.id().to_string());
    let t = Instant::now();
    let found = first.as_deref().is_some_and(|id| corpus.held(id).is_some());
    let items = corpus.items().len();
    checkpoint(
        hold,
        "ids",
        json!({ "ms": ms_since(t), "found": found, "items": items }),
    );
    let t = Instant::now();
    let shown = match first.as_deref() {
        Some(id) => corpus.shown(id, acquisition_store::now())?.is_some(),
        None => false,
    };
    checkpoint(
        hold,
        "shown",
        json!({ "ms": ms_since(t), "found": shown, "items": items }),
    );
    Ok(())
}

/// The ids a live read of pc leaves out, as the store's rows give them:
/// what the corpus keeps in its map of what left, counted by kind with
/// their bytes. Read after the checkpoints, so it is in none.
fn gone(store: &Store) -> Result<Value, Failed> {
    let mut kinds: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut distinct: HashSet<String> = HashSet::new();
    store.read_corpus(RealmScope::One("pc"), |header, _| {
        for g in &header.gone {
            let kind = kinds.entry(g.kind.clone()).or_default();
            kind.0 += 1;
            kind.1 += g.id.len();
            distinct.insert(g.id.clone());
        }
        Ok(())
    })?;
    let by_kind: BTreeMap<_, _> = kinds
        .into_iter()
        .map(|(k, (n, bytes))| (k, json!({ "ids": n, "id_bytes": bytes })))
        .collect();
    Ok(json!({ "gone": by_kind, "distinct": distinct.len() }))
}

/// What the corpus holds by bytes, each table and column by name, from
/// their lengths (`Corpus::bytes`, the corpus layout's decision 9), with
/// their sum: read after the checkpoints, so it is in none.
fn bytes(corpus: &Corpus) -> Value {
    let parts = corpus.bytes();
    let total: usize = parts.iter().map(|(_, n)| n).sum();
    let parts: serde_json::Map<String, Value> = parts
        .into_iter()
        .map(|(name, n)| (name.to_string(), json!(n)))
        .collect();
    json!({ "bytes": parts, "total": total, "items": corpus.len() })
}

fn loaded(
    store: &Store,
    intent: &Annotations,
    decode: Option<usize>,
) -> Result<(Corpus, Value), Failed> {
    let realm = Realm::parse("pc")?;
    let mut split = Split::default();
    let t = Instant::now();
    let corpus = match decode {
        Some(w) => {
            Corpus::load_split_with(store, intent, Some(&realm), Membership::Live, w, &mut split)?
        }
        None => Corpus::load_split(store, intent, Some(&realm), Membership::Live, &mut split)?,
    };
    let line = json!({ "items": corpus.items().len(), "load_ms": ms_since(t), "rows_read": split.rows_read,
                       "locations_derived": split.locations_derived, "holdings_asked": split.holdings_asked,
                       "decode_workers": split.workers });
    Ok((corpus, line))
}

struct Options {
    hold: bool,
    decode: Option<usize>,
    workers: Option<usize>,
    ask: String,
    scopes: Vec<usize>,
    runs: usize,
    loads: usize,
    landings: usize,
    responses: Option<String>,
    answering: bool,
    idle: bool,
}

fn options(mut args: impl Iterator<Item = String>) -> Result<Options, Failed> {
    let mut o = Options {
        hold: false,
        decode: None,
        workers: None,
        ask: "empty".into(),
        scopes: vec![4_000, 8_000, 22_000, 44_000, 113_000, 1_000_000],
        runs: 11,
        loads: 40,
        landings: 200,
        responses: None,
        answering: false,
        idle: false,
    };
    let count = |v: Option<String>, flag: &str| -> Result<usize, Failed> {
        v.and_then(|v| v.parse().ok())
            .filter(|&n: &usize| n > 0)
            .ok_or_else(|| format!("{flag} takes a count above zero").into())
    };
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--hold" => o.hold = true,
            "--answering" => o.answering = true,
            "--idle" => o.idle = true,
            "--decode" => o.decode = Some(count(args.next(), "--decode")?),
            "--workers" => o.workers = Some(count(args.next(), "--workers")?),
            "--runs" => o.runs = count(args.next(), "--runs")?,
            "--loads" => o.loads = count(args.next(), "--loads")?,
            "--landings" => o.landings = count(args.next(), "--landings")?,
            "--ask" => o.ask = args.next().ok_or("--ask takes an ask's name or all")?,
            "--responses" => o.responses = Some(args.next().ok_or("--responses takes a file")?),
            "--scopes" => {
                let list = args
                    .next()
                    .ok_or("--scopes takes counts, comma-separated")?;
                o.scopes = list
                    .split(',')
                    .map(|n| count(Some(n.to_string()), "--scopes"))
                    .collect::<Result<_, _>>()?;
            }
            other => return Err(format!("{other} is no option; the module doc lists them").into()),
        }
    }
    if o.answering && o.idle {
        return Err("--answering and --idle are two readings: name one".into());
    }
    Ok(o)
}

// ---- the modes ----------------------------------------------------------------------------------

fn main() -> Result<(), Failed> {
    let usage = "usage: corpus-bytes <open|load|ask|warm|sweep|reload|landing|doubling> <store-dir> [options]";
    let mut args = std::env::args().skip(1);
    let (Some(mode), Some(dir)) = (args.next(), args.next()) else {
        return Err(usage.into());
    };
    let o = options(args)?;
    let (path, intent) = opened(&dir)?;
    if mode == "landing" {
        return landing(&o, &path, &intent);
    }
    if mode == "doubling" {
        return doubling(&o, &path, &intent);
    }
    let store = Store::open_read_only(&path)?;
    checkpoint(o.hold, "open", json!({}));
    match mode.as_str() {
        "open" => {}
        "load" | "ask" | "sweep" => {
            let (corpus, line) = loaded(&store, &intent, o.decode)?;
            checkpoint(o.hold, "load", line);
            indexed(&corpus, o.hold)?;
            out(gone(&store)?);
            out(bytes(&corpus));
            match mode.as_str() {
                "ask" => {
                    for (name, ask) in chosen(&o.ask)? {
                        let r = request(&ask, None, Membership::Live)?;
                        let t = Instant::now();
                        let matched = match o.workers {
                            Some(w) => {
                                answer_on(&corpus, &r, w, acquisition_store::now())?
                                    .total
                                    .matched
                            }
                            None => acquisition_search::answer(&corpus, &r)?.total.matched,
                        };
                        let line = json!({ "ask": name, "ms": ms_since(t), "matched": matched,
                                           "workers": o.workers });
                        checkpoint(o.hold, &format!("ask:{name}"), line);
                    }
                }
                "sweep" => sweep(&corpus, &o)?,
                _ => {}
            }
        }
        "warm" => warm(&store, &intent, &o)?,
        "reload" => reload(&store, &intent, &o)?,
        _ => return Err(usage.into()),
    }
    Ok(())
}

fn live() -> Result<Request, Failed> {
    request(&json!({}), None, Membership::Live)
}

fn warm(store: &Store, intent: &Annotations, o: &Options) -> Result<(), Failed> {
    let holder = Holder::new();
    let live = live()?;
    let t = Instant::now();
    let corpus = holder.corpus(&live, store, intent)?;
    checkpoint(
        o.hold,
        "load",
        json!({ "items": corpus.items().len(), "load_ms": ms_since(t) }),
    );
    let mut priced = None;
    for (name, ask) in asks() {
        let r = request(&ask, None, Membership::Live)?;
        let (times, matched) = timed(&corpus, &r, o.workers, o.runs)?;
        out(json!({ "warm": name, "matched": matched, "workers": o.workers, "ms": times }));
        if name == "priced" {
            priced = Some((ask, matched));
        }
    }
    let (priced, unscoped) = priced.ok_or("the nine asks hold no `priced`")?;
    // a scope that names places (C204): every location that holds an
    // item, whose answer is the unscoped one's, then the first item's
    // location alone
    let every = places_holding(corpus.items());
    let one = places_holding(corpus.items().take(1));
    for (name, places) in [("scoped", every), ("one", one)] {
        let r = request(&priced, Some(&places), Membership::Live)?;
        let (times, matched) = timed(&corpus, &r, o.workers, o.runs)?;
        if name == "scoped" && matched != unscoped {
            return Err(format!(
                "`priced` over every location that holds an item matched {matched}, and over the corpus {unscoped}"
            )
            .into());
        }
        out(
            json!({ "warm": name, "matched": matched, "places": places.len(),
                    "workers": o.workers, "ms": times }),
        );
    }
    let mut times = Vec::with_capacity(o.runs);
    holder.corpus(&live, store, intent)?;
    for _ in 0..o.runs {
        let t = Instant::now();
        let again = holder.corpus(&live, store, intent)?;
        times.push(ms_since(t));
        if !Arc::ptr_eq(&again, &corpus) {
            return Err("the holder's check loaded again over a store that did not move".into());
        }
    }
    out(json!({ "warm": "check", "ms": spread(times) }));
    Ok(())
}

fn sweep(corpus: &Corpus, o: &Options) -> Result<(), Failed> {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut counts = vec![1, 2, 4, 8, cores];
    counts.sort_unstable();
    counts.dedup();
    let total = corpus.items().len();
    let mut sizes: Vec<usize> = o.scopes.iter().copied().filter(|&s| s < total).collect();
    sizes.push(total);
    for size in sizes {
        let (places, held) = scope_of(corpus, size)?;
        for (name, ask) in asks() {
            let r = request(&ask, places.as_deref(), Membership::Live)?;
            let mut matched = None;
            for &w in &counts {
                let (times, m) = timed(corpus, &r, Some(w), o.runs)?;
                if *matched.get_or_insert(m) != m {
                    return Err(format!(
                        "{name} over {held} items matched differently on {w} workers"
                    )
                    .into());
                }
                out(json!({ "sweep": name, "asked": size, "items": held,
                            "places": places.as_ref().map_or(0, Vec::len),
                            "workers": w, "matched": m, "ms": times }));
            }
        }
    }
    Ok(())
}

fn reload(store: &Store, intent: &Annotations, o: &Options) -> Result<(), Failed> {
    let holder = Holder::new();
    for n in 0..o.loads {
        let membership = if n % 2 == 0 {
            Membership::Live
        } else {
            Membership::All
        };
        let r = request(&json!({}), None, membership)?;
        let t = Instant::now();
        let items = holder.corpus(&r, store, intent)?.items().len();
        let line = json!({ "load": n + 1, "membership": membership.as_str(), "items": items,
                           "ms": ms_since(t) });
        checkpoint(o.hold, "reload", line);
    }
    Ok(())
}

/// The first tab of the responses that holds an item: where it is
/// recorded, the params it was written with, and its body, as
/// `responses-world` reads a line.
fn first_tab(responses: &str) -> Result<(Endpoint, Value, Value), Failed> {
    for line in std::io::BufReader::new(std::fs::File::open(responses)?).lines() {
        let mut response: Value = serde_json::from_str(&line?)?;
        let holds = response["body"]["stash"]["items"]
            .as_array()
            .is_some_and(|items| !items.is_empty());
        if response["kind"] != "stash" || !holds {
            continue;
        }
        let params = match response.get("params") {
            Some(params) => params.clone(),
            None => {
                let id = response["id"].as_str().ok_or("a stash line names no tab")?;
                json!({ "realm": "pc", "league": "Standard", "id": id })
            }
        };
        let endpoint =
            Endpoint::from_job("stash", &params).ok_or("a stash line's params name no tab")?;
        return Ok((endpoint, params, response["body"].take()));
    }
    Err("the responses hold no tab with an item".into())
}

/// The ids a tab's body puts in the corpus: each item and each gem
/// socketed in it, at any depth, as the store's ingest lifts them. A
/// granted skill is id-less and its host's, so it adds none; any other
/// id-less item the ingest refuses before a corpus is made.
fn ids(body: &Value) -> Result<HashSet<&str>, Failed> {
    fn tree<'a>(items: &'a [Value], ids: &mut HashSet<&'a str>) {
        for item in items {
            ids.extend(item["id"].as_str());
            if let Some(gems) = item["socketedItems"].as_array() {
                tree(gems, ids);
            }
        }
    }
    let items = body["stash"]["items"]
        .as_array()
        .ok_or("the tab's body lists no items")?;
    let mut ids = HashSet::new();
    tree(items, &mut ids);
    Ok(ids)
}

/// Tells the ask beside a landing to stop when dropped, so every way out
/// of the landing (its end, an error, a panic) ends the ask, and the
/// scope that joins it returns.
struct StopOnDrop<'a>(&'a std::sync::atomic::AtomicBool);

impl Drop for StopOnDrop<'_> {
    fn drop(&mut self) {
        self.0.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

fn landing(o: &Options, path: &std::path::Path, intent: &Annotations) -> Result<(), Failed> {
    let responses = o
        .responses
        .as_deref()
        .ok_or("landing takes --responses, the file the world was written from")?;
    let mut store = FactsWriter::open(path)?;
    checkpoint(o.hold, "open", json!({}));
    let (endpoint, params, whole) = first_tab(responses)?;
    let Endpoint::Stash {
        league, id, sub, ..
    } = &endpoint
    else {
        return Err("the first tab is no stash".into());
    };
    let (league, location) = (league.clone(), sub.clone().unwrap_or_else(|| id.clone()));
    let mut short = whole.clone();
    let items = short["stash"]["items"]
        .as_array_mut()
        .ok_or("the tab's body lists no items")?;
    if items.pop().is_none() {
        return Err("the tab holds no item to take away".into());
    }
    let holder = Holder::new();
    let live = live()?;
    let answering = request(&answered(&o.ask)?, None, Membership::Live)?;
    let t = Instant::now();
    let first = holder.corpus(&live, &store, intent)?;
    let held = first.items().len();
    let in_the_tab = |h: ItemRef<'_>| {
        let place = h.place();
        place.id() == location && place.league() == Some(league.as_str())
    };
    // what no landing touches, which each corpus after one holds beside the tab
    let outside = first.items().filter(|h| !in_the_tab(*h)).count();
    // the corpus held through the next landing, an ask answering over it
    // under `--answering`: none without either flag, so a landing alone
    // holds one corpus
    let mut prior = (o.answering || o.idle).then_some(first);
    checkpoint(
        o.hold,
        "load",
        json!({ "items": held, "load_ms": ms_since(t), "answering": o.answering,
                "idle": o.idle }),
    );
    // an even count, so the last landing is the tab whole
    for n in 0..o.landings.div_ceil(2) * 2 {
        let body = if n % 2 == 0 { &short } else { &whole };
        let tab = ids(body)?;
        let expected = outside + tab.len();
        let stop = std::sync::atomic::AtomicBool::new(false);
        let landed = std::thread::scope(|scope| -> Result<Option<(Arc<Corpus>, usize)>, Failed> {
            let stopping = StopOnDrop(&stop);
            // an ask over the corpus held before the landing, begun before
            // the tab is recorded and answering again until the reading
            let asking = prior.as_deref().filter(|_| o.answering).map(|prior| {
                let (began, begun) = std::sync::mpsc::channel();
                let (stop, answering) = (&stop, &answering);
                let asker = scope.spawn(move || -> Result<usize, String> {
                    let mut answered = 0;
                    let _ = began.send(());
                    while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                        acquisition_search::answer(prior, answering).map_err(|e| e.to_string())?;
                        answered += 1;
                    }
                    Ok(answered)
                });
                let _ = begun.recv();
                asker
            });
            store.record(&endpoint, &params, 200, body, acquisition_store::now())?;
            let t = Instant::now();
            let corpus = holder.corpus(&live, &store, intent)?;
            let ms = ms_since(t);
            let in_tab: HashSet<String> = corpus
                .items()
                .filter(|h| in_the_tab(*h))
                .map(|h| h.id().to_string())
                .collect();
            let in_tab: HashSet<&str> = in_tab.iter().map(String::as_str).collect();
            if in_tab != tab || corpus.items().len() != expected {
                return Err(format!(
                    "landing {n} gave a corpus that does not hold the tab as recorded"
                )
                .into());
            }
            let line = json!({ "landing": n + 1, "items": expected, "ms": ms,
                               "answering": asking.is_some(), "ask": asking.is_some().then_some(o.ask.as_str()),
                               "idle": prior.is_some() && asking.is_none() });
            if prior.is_none() {
                drop(corpus);
                checkpoint(o.hold, "landing", line);
                return Ok(None);
            }
            checkpoint(o.hold, "landing", line);
            drop(stopping);
            let answered = match asking.map(|asking| asking.join()) {
                None => 0,
                Some(Ok(Ok(answered))) => answered,
                Some(Ok(Err(e))) => return Err(e.into()),
                Some(Err(_)) => return Err("the ask beside the landing panicked".into()),
            };
            Ok(Some((corpus, answered)))
        })?;
        if let Some((corpus, answered)) = landed {
            out(json!({ "landing": n + 1, "answered_beside": answered }));
            prior = Some(corpus);
        }
    }
    Ok(())
}

/// `body` with a text of its own on each of its items, which no earlier
/// landing and no other item carried: its `descrText`, the landing's own
/// word and the item's (letters, so no template makes two texts one) and
/// `filler` bytes. Each item's is its own, so the tables hold every one
/// and grow by the tab's items' fillers, not one.
fn with_new_texts(body: &Value, n: usize, filler: usize) -> Result<Value, Failed> {
    fn letters(mut k: usize) -> String {
        let mut word = String::new();
        k += 1;
        while k > 0 {
            word.push(char::from(b'a' + (k % 26) as u8));
            k /= 26;
        }
        word
    }
    let landing = letters(n);
    let mut body = body.clone();
    let items = body["stash"]["items"]
        .as_array_mut()
        .ok_or("the tab's body lists no items")?;
    for (at, item) in items.iter_mut().enumerate() {
        item["descrText"] = json!(format!(
            "landing {landing} item {} {}",
            letters(at),
            "x".repeat(filler)
        ));
    }
    Ok(body)
}

fn doubling(o: &Options, path: &std::path::Path, intent: &Annotations) -> Result<(), Failed> {
    let responses = o
        .responses
        .as_deref()
        .ok_or("doubling takes --responses, the file the world was written from")?;
    let mut store = FactsWriter::open(path)?;
    checkpoint(o.hold, "open", json!({}));
    let (endpoint, params, whole) = first_tab(responses)?;
    let tab = whole["stash"]["items"].as_array().map_or(0, Vec::len);
    let holder = Holder::new();
    let live = live()?;
    let answering = request(&answered(&o.ask)?, None, Membership::Live)?;
    let t = Instant::now();
    let mut prior = holder.corpus(&live, &store, intent)?;
    let items = prior.items().len();
    let (tables, at_whole) = prior.tables_bytes();
    // the tables double where the landings add what they hold
    let landings = o.landings.max(1);
    let filler = (tables / landings / tab.max(1)).max(1);
    checkpoint(
        o.hold,
        "load",
        json!({ "items": items, "load_ms": ms_since(t), "tables": tables, "whole": at_whole,
                "filler": filler }),
    );
    let mut whole_at = None;
    for n in 0..landings * 4 {
        let body = with_new_texts(&whole, n, filler)?;
        let stop = std::sync::atomic::AtomicBool::new(false);
        let (corpus, answered) =
            std::thread::scope(|scope| -> Result<(Arc<Corpus>, usize), Failed> {
                let stopping = StopOnDrop(&stop);
                // under `--idle` the corpus before is held and no ask
                // answers over it
                let asker = (!o.idle).then(|| {
                    let (began, begun) = std::sync::mpsc::channel();
                    let (stop, answering, before) = (&stop, &answering, &*prior);
                    let asker = scope.spawn(move || -> Result<usize, String> {
                        let mut answered = 0;
                        let _ = began.send(());
                        while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                            acquisition_search::answer(before, answering)
                                .map_err(|e| e.to_string())?;
                            answered += 1;
                        }
                        Ok(answered)
                    });
                    let _ = begun.recv();
                    asker
                });
                store.record(&endpoint, &params, 200, &body, acquisition_store::now())?;
                let t = Instant::now();
                let corpus = holder.corpus(&live, &store, intent)?;
                let ms = ms_since(t);
                if corpus.items().len() != items {
                    return Err(format!("landing {n} gave a corpus of another count").into());
                }
                let (tables, at_whole) = corpus.tables_bytes();
                let line = json!({ "doubling": n + 1, "items": items, "ms": ms, "tables": tables,
                               "whole": at_whole, "answering": asker.is_some(),
                               "ask": asker.is_some().then_some(o.ask.as_str()),
                               "idle": asker.is_none() });
                checkpoint(o.hold, "doubling", line);
                drop(stopping);
                let answered = match asker.map(|asker| asker.join()) {
                    None => 0,
                    Some(Ok(Ok(answered))) => answered,
                    Some(Ok(Err(e))) => return Err(e.into()),
                    Some(Err(_)) => return Err("the ask beside the landing panicked".into()),
                };
                Ok((corpus, answered))
            })?;
        // a whole load's tables are what its lineage measures from
        let (tables, at_whole) = corpus.tables_bytes();
        let made_whole = tables == at_whole;
        out(json!({ "doubling": n + 1, "answered_beside": answered, "whole_load": made_whole }));
        prior = corpus;
        if made_whole {
            whole_at = Some(n + 1);
            break;
        }
    }
    drop(prior);
    store.record(&endpoint, &params, 200, &whole, acquisition_store::now())?;
    holder.corpus(&live, &store, intent)?;
    match whole_at {
        Some(n) => {
            out(json!({ "doubled_at": n }));
            Ok(())
        }
        None => Err(format!("no landing of {} made a whole load", landings * 4).into()),
    }
}
