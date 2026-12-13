//! The deriver's census of a corpus, for the M2 differential
//! (`search/MEASUREMENTS.md`) and for what a league's items the shipped
//! tables do not read (#463).
//!
//! ```sh
//! # the M2 differential's input
//! cargo run -p acquisition-search --example derive-census < items.jsonl
//! # a store copy's live pc items, by league
//! cargo run -p acquisition-search --example derive-census -- --store copy.db
//! ```
//!
//! Items come in as JSON lines on stdin — `{"facts": {…}, "body": "…"}`,
//! the shape the store's read hands over (C103) — or from a store copy
//! through the read-only door (`Store::open_read_only`, C124: a read
//! never migrates), its live pc items (`Store::read_corpus`). Out comes
//! one JSON document: a row per (source, template) with its items, lines,
//! flags, numbers, whether the ranged rule takes it, whether it is
//! untranslated and its lines by their item's frame; what an item's lines
//! hold untranslated by kind; the shapes properties render to; and what
//! was unread by part, and the line flags unknown or unread. From a
//! store, one such census per league and one over them all.
//!
//! An untranslated line displays as no site stat by `show`'s own lookup
//! (`show::translated`): a source the site files under no stat category
//! is untranslated whatever its text. A crafted or fractured line is an
//! explicit line with that flag, looked up under `explicit`; `by_kind`
//! splits it out as `crafted` or `fractured` (crafted first where both).
//!
//! Driven by `search/item-facts/scripts/m2-differential.py`, which sets
//! the stdin form against the Python census over the same input. Never in
//! the gate: the input is a store copy, never the owner's store.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, BufRead, Write};
use std::time::{Duration, Instant};

use acquisition_search::show::translated;
use acquisition_search::{Facts, Item, Line, derive};
use acquisition_store::{RealmScope, Store};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Row {
    facts: Facts,
    body: String,
}

#[derive(Default)]
struct Tally {
    items: u64,
    lines: u64,
    numbers: u64,
    flags: BTreeMap<String, u64>,
    example: String,
    untranslated: bool,
    /// Lines by their item's `frameTypeId` (a gem's is `Gem`).
    frames: BTreeMap<String, u64>,
}

/// Lines of one kind (a source, or `crafted`/`fractured`), and what of
/// them is untranslated.
#[derive(Default)]
struct Kind {
    lines: u64,
    untranslated: u64,
    items_untranslated: u64,
    pairs_untranslated: BTreeSet<(String, String)>,
}

#[derive(Default)]
struct Census {
    rows: BTreeMap<(String, String), Tally>,
    ranged: BTreeSet<String>,
    unread: BTreeMap<(String, String), u64>,
    // a property's shape: its array and its text with every digit a `#`
    shapes: BTreeMap<(String, String), u64>,
    kinds: BTreeMap<String, Kind>,
    flags_unknown: BTreeMap<String, u64>,
    flags_unread: u64,
    items: u64,
    items_untranslated: u64,
    properties: u64,
    displayed: u64,
}

fn ranged(line: &Line) -> bool {
    line.slots().iter().any(|(word, _)| word == "low")
}

fn kind_of(line: &Line) -> &str {
    if line.source == "explicit" {
        for flag in ["crafted", "fractured"] {
            if line.flags.iter().any(|f| f == flag) {
                return flag;
            }
        }
    }
    &line.source
}

impl Census {
    fn add(&mut self, item: &Item) {
        self.items += 1;
        self.properties += item.properties.len() as u64;
        self.displayed += item.displayed().count() as u64;
        for p in &item.properties {
            let shape = p.text.replace(|c: char| c.is_ascii_digit(), "#");
            *self.shapes.entry((p.array.clone(), shape)).or_default() += 1;
        }
        let mut seen = BTreeSet::new();
        let mut untranslated_kinds = BTreeSet::new();
        for line in &item.lines {
            let key = (line.source.clone(), line.template.clone());
            let untranslated = !translated(line);
            let tally = self.rows.entry(key.clone()).or_default();
            tally.lines += 1;
            tally.numbers += line.numbers.len() as u64;
            tally.untranslated = untranslated;
            let frame = item.frame.clone().unwrap_or_default();
            *tally.frames.entry(frame).or_default() += 1;
            for flag in &line.flags {
                *tally.flags.entry(flag.clone()).or_default() += 1;
            }
            if tally.example.is_empty() {
                tally.example = line.text.clone();
            }
            if seen.insert(key.clone()) {
                tally.items += 1;
            }
            if ranged(line) {
                self.ranged.insert(line.template.clone());
            }
            for flag in &line.flags_unknown {
                *self.flags_unknown.entry(flag.clone()).or_default() += 1;
            }
            self.flags_unread += u64::from(line.flags_unread);
            let kind = self.kinds.entry(kind_of(line).to_string()).or_default();
            kind.lines += 1;
            if untranslated {
                kind.untranslated += 1;
                kind.pairs_untranslated.insert(key);
                untranslated_kinds.insert(kind_of(line).to_string());
            }
        }
        if !untranslated_kinds.is_empty() {
            self.items_untranslated += 1;
        }
        for kind in untranslated_kinds {
            self.kinds.entry(kind).or_default().items_untranslated += 1;
        }
        // one count per item and kind of problem: the index is detail
        let kinds: BTreeSet<(String, String)> = item
            .unread
            .iter()
            .map(|u| {
                let part = serde_json::to_string(&u.part).unwrap_or_default();
                let problem = u.problem.replace(|c: char| c.is_ascii_digit(), "");
                (part, problem)
            })
            .collect();
        for kind in kinds {
            *self.unread.entry(kind).or_default() += 1;
        }
    }

    fn into_json(self) -> Value {
        let ranged = self.ranged;
        let rows: Vec<_> = self
            .rows
            .into_iter()
            .map(|((source, template), t)| {
                json!({
                    "source": source,
                    "ranged": ranged.contains(&template),
                    "template": template,
                    "items": t.items,
                    "lines": t.lines,
                    "numbers": t.numbers,
                    "flags": t.flags,
                    "untranslated": t.untranslated,
                    "frames": t.frames,
                    "example": t.example,
                })
            })
            .collect();
        let unread: Vec<_> = self
            .unread
            .into_iter()
            .map(|((part, problem), items)| json!({"part": part, "problem": problem, "items": items}))
            .collect();
        let shapes: Vec<_> = self
            .shapes
            .into_iter()
            .map(|((array, shape), n)| json!({"array": array, "shape": shape, "properties": n}))
            .collect();
        let kinds: BTreeMap<_, _> = self
            .kinds
            .into_iter()
            .map(|(kind, k)| {
                (
                    kind,
                    json!({
                        "lines": k.lines,
                        "untranslated": k.untranslated,
                        "items_untranslated": k.items_untranslated,
                        "pairs_untranslated": k.pairs_untranslated.len(),
                    }),
                )
            })
            .collect();
        json!({
            "items": self.items,
            "items_untranslated": self.items_untranslated,
            "properties": self.properties,
            "displayed": self.displayed,
            "rows": rows,
            "by_kind": kinds,
            "flags_unknown": self.flags_unknown,
            "flags_unread": self.flags_unread,
            "property_shapes": shapes,
            "unread": unread,
        })
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let out = match (args.next().as_deref(), args.next()) {
        (None, _) => from_stdin()?,
        (Some("--store"), Some(path)) => from_store(&path)?,
        _ => {
            return Err(
                "usage: derive-census [--store <copy.db>] (else JSON lines on stdin)".into(),
            );
        }
    };
    let mut stdout = io::stdout().lock();
    serde_json::to_writer(&mut stdout, &out)?;
    stdout.write_all(b"\n")?;
    Ok(())
}

fn from_stdin() -> Result<Value, Box<dyn std::error::Error>> {
    let mut census = Census::default();
    let mut deriving = Duration::ZERO;
    for line in io::stdin().lock().lines() {
        let row: Row = serde_json::from_str(&line?)?;
        let started = Instant::now();
        let item = derive(row.facts, &row.body);
        deriving += started.elapsed();
        census.add(&item);
    }
    let mut out = census.into_json();
    out["derive_seconds"] = json!(deriving.as_secs_f64());
    Ok(out)
}

fn from_store(path: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let store = Store::open_read_only(std::path::Path::new(path))?;
    let mut all = Census::default();
    let mut leagues: BTreeMap<String, Census> = BTreeMap::new();
    store.read_corpus(RealmScope::One("pc"), |_, items| {
        for row in items {
            let row = row?;
            let facts = Facts {
                id: row.id,
                realm: row.realm,
                league: row.league,
                location_kind: row.location_kind,
                location_id: row.location_id,
                container: row.container,
                socketed_in: row.socketed_in,
                first_seen: row.first_seen,
                first_seen_age: None,
                last_seen: row.last_seen,
                last_seen_age: None,
                removed_at: row.removed_at,
                removed_at_age: None,
            };
            let item = derive(facts, &row.body);
            let league = item.facts.league.clone().unwrap_or_else(|| "(none)".into());
            leagues.entry(league).or_default().add(&item);
            all.add(&item);
        }
        Ok(())
    })?;
    let leagues: BTreeMap<_, _> = leagues
        .into_iter()
        .map(|(l, c)| (l, c.into_json()))
        .collect();
    Ok(json!({ "realm": "pc", "membership": "live", "leagues": leagues, "all": all.into_json() }))
}
