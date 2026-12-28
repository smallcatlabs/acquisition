//! What `game_text.rs` writes, held to GGG's own text byte for byte (#324).
//!
//! ```sh
//! cargo run -p acquisition-search --example game-text-census -- \
//!     search/*/raw/searches/*-fetch.json
//! ```
//!
//! Each file is a captured answer of the trade site's fetch. A listed item
//! carries the text the site's "Copy Item" gives, `extended.text` in
//! base64, beside its body: a pair. An item in several files is one, by its
//! id, its pair the last file's. Out comes a row per class GGG's text
//! names, its pairs and how many are equal, differ and have no text; then
//! what differs, grouped by the first line that does, and each reason there
//! is no text.
//!
//! The captures are other players' items and stay where they are (gitignored).
//! No item is named here: a line of an item's head past its class is said by
//! its place, and every digit is `#`. Never in the gate, which has no
//! captures.

use std::collections::BTreeMap;

use acquisition_search::{Facts, class, derive, game_text};
use anyhow::{Context as _, Result};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use regex::Regex;
use serde_json::Value;

#[derive(Default)]
struct Row {
    pairs: usize,
    equal: usize,
    differ: usize,
    no_text: usize,
}

fn main() -> Result<()> {
    let mut pairs: BTreeMap<String, (String, String)> = BTreeMap::new();
    let (mut files, mut read) = (0, 0);
    for path in std::env::args().skip(1) {
        files += 1;
        // a capture that holds no answer (an empty file, a refusal)
        let Ok(page) = serde_json::from_str::<Value>(&std::fs::read_to_string(&path)?) else {
            continue;
        };
        for listed in page["result"].as_array().into_iter().flatten() {
            let body = &listed["item"];
            let (Some(id), Some(text)) = (body["id"].as_str(), body["extended"]["text"].as_str())
            else {
                continue;
            };
            read += 1;
            let text = String::from_utf8(STANDARD.decode(text)?)
                .with_context(|| format!("{path}: a text that is no UTF-8"))?;
            pairs.insert(id.to_string(), (body.to_string(), text));
        }
    }
    println!(
        "{files} files, {read} listed items with a text, {} items",
        pairs.len()
    );

    let classes = class::table().map_err(|e| anyhow::anyhow!("{e}"))?;
    let digits = Regex::new(r"\d+")?;
    let tag = Regex::new(r"\[[^\[\]|]*\|([^\[\]]*)\]")?;
    let mut rows: BTreeMap<String, Row> = BTreeMap::new();
    let mut causes: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for (body, theirs) in pairs.values() {
        let named = theirs.lines().next().unwrap_or_default();
        let named = named.strip_prefix("Item Class: ").unwrap_or(named);
        let row = rows.entry(named.to_string()).or_default();
        row.pairs += 1;
        let facts = Facts {
            realm: "pc".to_string(),
            ..Facts::default()
        };
        let class = classes.classify(&derive(facts, body));
        let cause = match game_text("pc", body, &class) {
            Some(Ok(ours)) if ours == *theirs => {
                row.equal += 1;
                continue;
            }
            Some(Ok(ours)) => {
                row.differ += 1;
                if ours == tag.replace_all(theirs, "$1") {
                    "differs: GGG's text leaves markup unreduced, and is equal but for it"
                        .to_string()
                } else {
                    let (a, b) = first_differing(&ours, theirs);
                    digits
                        .replace_all(&format!("differs: ours {a}, GGG's {b}"), "#")
                        .to_string()
                }
            }
            Some(Err(why)) => {
                row.no_text += 1;
                format!("no text: {why}")
            }
            None => "no text for the realm".to_string(),
        };
        *causes
            .entry(cause)
            .or_default()
            .entry(named.to_string())
            .or_default() += 1;
    }

    println!(
        "\n{:<36}{:>6}{:>7}{:>8}{:>9}",
        "class", "pairs", "equal", "differ", "no text"
    );
    let mut all = Row::default();
    for (class, row) in &rows {
        println!(
            "{class:<36}{:>6}{:>7}{:>8}{:>9}",
            row.pairs, row.equal, row.differ, row.no_text
        );
        all.pairs += row.pairs;
        all.equal += row.equal;
        all.differ += row.differ;
        all.no_text += row.no_text;
    }
    println!(
        "{:<36}{:>6}{:>7}{:>8}{:>9}\n",
        "all", all.pairs, all.equal, all.differ, all.no_text
    );
    for (cause, of) in &causes {
        let of: Vec<String> = of
            .iter()
            .map(|(class, count)| format!("{count} {class}"))
            .collect();
        println!("{cause}\n    {}", of.join(", "));
    }
    Ok(())
}

/// The first line the two texts differ at, each side's as the report may
/// say it: a line of the head past the class by its place alone.
fn first_differing(ours: &str, theirs: &str) -> (String, String) {
    let (ours, theirs): (Vec<&str>, Vec<&str>) =
        (ours.split("\r\n").collect(), theirs.split("\r\n").collect());
    let at = (0..ours.len().max(theirs.len()))
        .find(|&at| ours.get(at) != theirs.get(at))
        .unwrap_or_default();
    let head = theirs
        .iter()
        .position(|line| *line == "--------")
        .unwrap_or(theirs.len());
    let said = |line: Option<&&str>| match line {
        _ if at > 0 && at < head => format!("line {} of the head", at + 1),
        Some(line) => format!("{line:?}"),
        None => "its end".to_string(),
    };
    (said(ours.get(at)), said(theirs.get(at)))
}
