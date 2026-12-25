//! The forms table (C113, C106; `search/TRADE-PLAN.md` at `77666ea4`, "The
//! choice before 7e"): the other displays of a stat the trade site files
//! under one id, read by the translation alone.
//!
//! - **The vocabulary is walked** and every form the game, a rule or a row
//!   makes that is itself a text the site lists is refused by name in the
//!   table — no more and no fewer. No text a rule meets carries both words
//!   of a pair. The rules stand for the texts the export joins
//!   nowhere, and what they reach and refuse there is pinned here.
//! - **The loader refuses what a reviewer would**, by the row it names.
//! - **The captures hold the table**: every line the site filed under an
//!   id the translation runs, in every listing it sent, is met by that
//!   id's presence term, but where the id's clause is ambiguous by a
//!   refusal, its form left to the site.

use crate::common;

use std::collections::{BTreeMap, BTreeSet};

use acquisition_search::trade::forms::{
    self, FORMS_TOML, FORMS_VERSION, FormsError, FormsTable, GAME_FORMS_TOML,
};
use acquisition_search::trade::stats;
use acquisition_search::trade::translate::Status;
use acquisition_search::{Request, Translation, decode_json, translate};
use common::*;
use serde_json::{Value, json};

const BODIES: &str = include_str!("../../../search/pseudo-stats/data/bodies.json");
/// The texts the PoE1 export at its pin leaves unjoined though one of its
/// strings, markup reduced, is the text (`tools/trade-forms-table.py`,
/// rule 5).
const UNJOINED: &str = include_str!("../../../search/repoe/data/trade-unjoined.toml");

/// The choice before 7e: the shipped table loads at its version and the
/// stat table's date; over the texts as the site spells them, one with a
/// ` (Local)` apart from the same text without, the game's forms reach
/// 2,711, and the rules the texts the export joins nowhere — the opposite
/// words 596, `#% chance to` 22, `have #% chance to` 189, `have a` 22 —
/// and the rows 13; and the refusals are exactly what that finds: 6
/// forms of the game's that are listed texts, 1 a row's, 5 by `have #%
/// chance to` and 2 by `have a`, none by `#% chance to` and no text a rule
/// meets with both words of a pair.
#[test]
fn the_choice_before_7e_every_collision_is_refused_by_name() {
    let stats = stats::table().unwrap();
    let table = forms::table().unwrap();
    assert_eq!(table.version(), FORMS_VERSION);
    // the table with no refusal, so each text has every form made of it
    let unrefused = FORMS_TOML.split("\n[[refused]]").next().unwrap();
    let every = FormsTable::parse(unrefused, GAME_FORMS_TOML, stats).unwrap();
    let written = |text: &'static str| text.strip_suffix(" (Local)").unwrap_or(text);
    let texts: BTreeSet<&str> = stats
        .entries()
        .flat_map(|(_, _, texts)| texts.iter().map(String::as_str))
        .collect();
    let mut listed: BTreeMap<String, &str> = BTreeMap::new();
    for text in &texts {
        listed.entry(forms::key(written(text))).or_insert(text);
    }
    let hand: Value = toml::from_str(FORMS_TOML).unwrap();
    let rows = |table: &str| hand[table].as_array().unwrap();
    let both = |text: &str| {
        let words: BTreeSet<&str> = text.split(|c: char| !c.is_alphanumeric()).collect();
        rows("opposite").iter().any(|pair| {
            let mut pair = pair["words"].as_array().unwrap().iter();
            pair.all(|word| words.contains(word.as_str().unwrap()))
        })
    };
    let mut reach: BTreeMap<String, usize> = BTreeMap::new();
    let mut must: BTreeSet<(String, String, String)> = BTreeSet::new();
    for text in &texts {
        let forms = every.of(text).known;
        let rules: BTreeSet<&str> = forms.iter().map(|form| form.by.as_str()).collect();
        assert!(!(rules.contains("opposite") && both(text)), "{text}");
        for rule in rules {
            *reach.entry(rule.to_string()).or_default() += 1;
        }
        for form in &forms {
            let at = forms::key(&form.text);
            if at != forms::key(written(text))
                && let Some(other) = listed.get(&at)
            {
                must.insert((text.to_string(), form.by.clone(), other.to_string()));
            }
        }
    }
    assert_eq!(
        reach,
        [
            ("opposite", 596),
            ("chance", 22),
            ("have", 189),
            ("have_a", 22),
            ("game", 2711),
            ("form", 13)
        ]
        .map(|(rule, n)| (rule.to_string(), n))
        .into()
    );
    let of = |row: &Value, key: &str| row[key].as_str().unwrap().to_string();
    let refused: BTreeSet<(String, String, String)> = rows("refused")
        .iter()
        .map(|r| (of(r, "text"), of(r, "rule"), of(r, "form")))
        .collect();
    assert_eq!(refused.len(), rows("refused").len(), "a refusal twice");
    let unnamed: Vec<_> = must.difference(&refused).collect();
    let stale: Vec<_> = refused.difference(&must).collect();
    assert!(
        unnamed.is_empty() && stale.is_empty(),
        "collisions the table does not refuse: {unnamed:#?}\nrefusals no collision asks: {stale:#?}"
    );
    let by_rule = |rule: &str| refused.iter().filter(|(_, r, _)| r == rule).count();
    assert_eq!(
        ["game", "form", "have", "have_a", "chance", "opposite"].map(by_rule),
        [6, 1, 5, 2, 0, 0]
    );
}

/// The loader refuses each defect by the row it names.
#[test]
fn the_forms_table_loader_refuses_what_a_reviewer_would() {
    let stats = stats::table().unwrap();
    let head = "version = 1\nstats = \"2026-11-17\"\nsource = \"s\"\n";
    // a game file joining nothing, so a hand row stands alone
    const GAME: &str =
        "version = 1\nstats = \"2026-11-17\"\nsource = \"s\"\ngenerated_by = \"g\"\n";
    let parse = |body: &str| FormsTable::parse(&format!("{head}{body}"), GAME, stats);
    assert!(parse("").is_ok());
    assert!(matches!(
        FormsTable::parse(
            &FORMS_TOML.replacen("version = 1", "version = 2", 1),
            GAME_FORMS_TOML,
            stats
        ),
        Err(FormsError::Version { found: 2, .. })
    ));
    assert!(matches!(
        FormsTable::parse(
            &FORMS_TOML.replacen("stats = \"2026-11-17\"", "stats = \"2026-09-13\"", 1),
            GAME_FORMS_TOML,
            stats
        ),
        Err(FormsError::Stats { .. })
    ));
    assert!(matches!(
        FormsTable::parse(
            "version = 1\nstats = \"2026-11-17\"\nsource = \" \"\n",
            GAME,
            stats
        ),
        Err(FormsError::NoSource)
    ));
    let pair = |words: &str| parse(&format!("[[opposite]]\nwords = {words}\n"));
    assert!(matches!(pair("[\"increased\"]"), Err(FormsError::Pair(_))));
    assert!(matches!(
        pair("[\"in creased\", \"x\"]"),
        Err(FormsError::Pair(_))
    ));
    assert!(matches!(
        parse(
            "[[opposite]]\nwords = [\"more\", \"less\"]\n[[opposite]]\nwords = [\"less\", \"fewer\"]\n"
        ),
        Err(FormsError::Pair(_))
    ));
    let elision = |body: &str| parse(&format!("[[elision]]\n{body}\n"));
    assert!(matches!(
        elision("key = \"x\"\ndrop = \"chance to \"\nnumber = 100"),
        Err(FormsError::Elision(_))
    ));
    assert!(matches!(
        elision("key = \"x\"\ndrop = \"#% chance to \"\nat = \"end\"\nnumber = 100"),
        Err(FormsError::Elision(_))
    ));
    assert!(matches!(
        elision("key = \"opposite\"\ndrop = \"#% chance to \"\nnumber = 100"),
        Err(FormsError::Elision(_))
    ));
    let form = |text: &str, form: &str, kind: &str, more: &str| {
        parse(&format!(
            "[[form]]\ntext = {text:?}\nform = {form:?}\nkind = {kind:?}\n{more}\n"
        ))
    };
    let pierce = "Projectiles Pierce # additional Targets";
    assert!(
        form(
            pierce,
            "Projectiles Pierce an additional Target",
            "numberless",
            "number = 1"
        )
        .is_ok()
    );
    assert!(matches!(
        form("No such text", "x", "other", ""),
        Err(FormsError::NotListed(_))
    ));
    assert!(matches!(
        form(
            pierce,
            "Projectiles Pierce # additional targets",
            "other",
            ""
        ),
        Err(FormsError::Form {
            why: "is its own text",
            ..
        })
    ));
    assert!(matches!(
        form(pierce, "x", "odd", ""),
        Err(FormsError::Form { .. })
    ));
    assert!(matches!(
        form(pierce, "x", "other", "number = 1"),
        Err(FormsError::Form { .. })
    ));
    assert!(matches!(
        form(
            pierce,
            "Projectiles Pierce an additional Target",
            "plural",
            ""
        ),
        Err(FormsError::Form { .. })
    ));
    let twice = format!(
        "[[form]]\ntext = {pierce:?}\nform = \"A\"\nkind = \"other\"\n[[form]]\ntext = {pierce:?}\nform = \"a\"\nkind = \"other\"\n"
    );
    assert!(matches!(
        parse(&twice),
        Err(FormsError::Form {
            why: "is given twice",
            ..
        })
    ));
    let refused = |rule: &str, form: Option<&str>| {
        let form = form.map_or(String::new(), |f| format!("form = {f:?}\n"));
        parse(&format!(
            "[[elision]]\nkey = \"chance\"\ndrop = \"#% chance to \"\nat = \"start\"\nnumber = 100\n[[refused]]\ntext = \"#% chance to Curse Enemies with Enfeeble on Hit\"\nrule = {rule:?}\n{form}"
        ))
    };
    assert!(refused("chance", Some("Curse Enemies with Enfeeble on Hit")).is_ok());
    assert!(matches!(
        refused("nothing", Some("Curse Enemies with Enfeeble on Hit")),
        Err(FormsError::Refused { .. })
    ));
    assert!(matches!(
        refused("chance", None),
        Err(FormsError::Refused { .. })
    ));
    assert!(matches!(
        refused("opposite", Some("Curse Enemies with Enfeeble on Hit")),
        Err(FormsError::Refused { .. })
    ));
    assert!(matches!(
        refused("chance", Some("No such text")),
        Err(FormsError::NotListed(_))
    ));
}

/// The game's forms first, the rules beside (the owner): a text the export
/// joins takes its forms and no rule — `#% chance to Suppress Spell Damage`
/// has none, where the brief's elision would have named `Suppress Spell
/// Damage`, a display the game never shows — and a text it joins nowhere
/// takes the rules; a row the export already gives is refused, and so is a
/// game file of another version.
#[test]
fn the_game_s_forms_stand_where_the_export_joins_and_the_rules_where_it_does_not() {
    let stats = stats::table().unwrap();
    let table = forms::table().unwrap();
    let texts = |site: &str| -> Vec<(String, &'static str)> {
        table
            .of(site)
            .known
            .into_iter()
            .map(|f| (f.text, f.kind.word()))
            .collect()
    };
    assert_eq!(texts("+#% chance to Suppress Spell Damage"), []);
    assert_eq!(
        texts("#% chance to Trigger Commandment of Ire when Hit"),
        [(
            "Trigger Commandment of Ire when Hit".to_string(),
            "numberless"
        )]
    );
    assert_eq!(
        texts("#% increased Physical Damage"),
        [
            ("No Physical Damage".to_string(), "numberless"),
            ("#% reduced Physical Damage".to_string(), "opposite")
        ]
    );
    // the same text, joined nowhere, takes the rules
    let bare = "version = 1\nstats = \"2026-11-17\"\nsource = \"s\"\ngenerated_by = \"g\"\n";
    let rules = FormsTable::parse(FORMS_TOML, bare, stats).unwrap();
    let ruled: Vec<String> = rules
        .of("+#% chance to Suppress Spell Damage")
        .known
        .into_iter()
        .map(|f| f.text)
        .collect();
    assert_eq!(ruled, ["Suppress Spell Damage"]);
    // a row the export gives is refused
    let row = format!(
        "{}\n[[form]]\ntext = \"#% increased Physical Damage\"\nform = \"No Physical Damage\"\nkind = \"numberless\"\n",
        FORMS_TOML.split("\n[[form]]").next().unwrap()
    );
    assert!(matches!(
        FormsTable::parse(&row, GAME_FORMS_TOML, stats),
        Err(FormsError::Form {
            why: "is one the game's forms give",
            ..
        })
    ));
    assert!(matches!(
        FormsTable::parse(
            FORMS_TOML,
            &GAME_FORMS_TOML.replacen("version = 1", "version = 2", 1),
            stats
        ),
        Err(FormsError::Version { found: 2, .. })
    ));
    let joined = |text: &str, forms: &str| {
        FormsTable::parse(
            FORMS_TOML.split("\n[[form]]").next().unwrap(),
            &format!("{bare}[[text]]\ntext = \"{text}\"\nforms = {forms}\n"),
            stats,
        )
    };
    assert!(joined("Has # Abyssal Sockets", "[]").is_ok());
    // a plural writes its numbers where its text does: a digit where the
    // text has a `#` is its number (T42 in
    // docs/design/trade-ground-truth.md), and a `#` where the text writes
    // a digit is no plural of it
    let abyssal = joined(
        "Has # Abyssal Sockets",
        "[{ form = \"Has 1 Abyssal Socket\", kind = \"plural\" }]",
    )
    .unwrap();
    assert_eq!(
        abyssal
            .of("Has # Abyssal Sockets")
            .known
            .into_iter()
            .map(|f| (f.text, f.kind.word()))
            .collect::<Vec<_>>(),
        [("Has 1 Abyssal Socket".to_string(), "plural")]
    );
    assert!(matches!(
        joined(
            "Has 1 Socket",
            "[{ form = \"Has # Sockets\", kind = \"plural\" }]"
        ),
        Err(FormsError::Form {
            why: "is plural and does not write its numbers where its text does",
            ..
        })
    ));
    // which forms are the text at another number, so a bound sums them
    // (`tools/trade-forms-table.py`, rule 3), each as the shipped table has
    // it: a word's plural however spelled, one article the form adds (T45
    // in docs/design/trade-ground-truth.md), and neither an article where
    // the form has a `#` nor a digit of the text's own opened
    for (text, form, kind) in [
        ("Has # Abyssal Sockets", "Has 1 Abyssal Socket", "plural"),
        (
            "Map has # additional random Suffix",
            "Map has # additional random Suffixes",
            "plural",
        ),
        (
            "Map has # additional random Prefix",
            "Map has # additional random Prefixes",
            "plural",
        ),
        (
            "The first # Mana Burn applied to you has no effect",
            "The first # Mana Burn applied to you have no effect",
            "plural",
        ),
        (
            "Leftmost # Magic Utility Flask constantly applies its Flask Effect to you",
            "Leftmost # Magic Utility Flasks constantly apply their Flask Effects to you",
            "plural",
        ),
        (
            "Rightmost # Magic Utility Flask constantly applies its Flask Effect to you",
            "Rightmost # Magic Utility Flasks constantly apply their Flask Effects to you",
            "plural",
        ),
        (
            "# Added Passive Skills are Jewel Sockets",
            "1 Added Passive Skill is a Jewel Socket",
            "plural",
        ),
        // `-ses` is a word in `-se` and its `s`
        (
            "Dash has +# Cooldown Use",
            "Dash has # Cooldown Uses",
            "plural",
        ),
        (
            "Volatile Dead Consumes up to # additional corpse",
            "Volatile Dead Consumes up to # additional corpses",
            "plural",
        ),
        (
            "Area contains an additional Vivid Harvest Boss",
            "Area contains # additional Vivid Harvest Bosses",
            "other",
        ),
        (
            "Area contains an additional Wild Harvest Boss",
            "Area contains # additional Wild Harvest Bosses",
            "other",
        ),
        (
            "Area contains an additional Primal Harvest Boss",
            "Area contains # additional Primal Harvest Bosses",
            "other",
        ),
        (
            "Area contains an additional Scourge Boss",
            "Area contains # additional Scourge Bosses",
            "other",
        ),
        (
            "Area contains an Invasion Boss",
            "Area contains # Invasion Bosses",
            "other",
        ),
        (
            "Area contains a Breach",
            "Area contains # Breaches",
            "other",
        ),
        (
            "Area contains a Strongbox",
            "Area contains # Strongboxes",
            "other",
        ),
        (
            "Area contains a Rogue Exile",
            "Area contains # Rogue Exiles",
            "other",
        ),
        (
            "Can have a up to 1 Implicit Modifier while Item has this Modifier",
            "Can have up to # Implicit Modifiers while Item has this Modifier",
            "other",
        ),
        ("Has 1 Socket", "Has # Sockets", "other"),
    ] {
        assert!(
            texts(text).contains(&(form.to_string(), kind)),
            "{form:?} is no {kind} of {text:?}: {:?}",
            texts(text)
        );
    }
    assert!(matches!(
        FormsTable::parse(
            FORMS_TOML.split("\n[[form]]").next().unwrap(),
            &format!("{bare}[[text]]\ntext = \"No such text\"\nforms = []\n"),
            stats
        ),
        Err(FormsError::NotListed(_))
    ));
}

/// The captures hold the table: over every listing the site sent (the
/// sittings' and the owner's census, each search's items a corpus of
/// their own), every one of the 24,451 lines under an id of the six hash
/// categories is met by the id's presence term, translated alone — 23,685
/// — but 55 under an id the translation leaves unsupported (an id of two
/// texts; y18's among them), 8 under an id whose clause is ambiguous by a
/// refusal, its form left to the site (the Staves, Legacy and Global
/// Critical Strike Chance suffixes, two Shocks within `1.5 metres`, and
/// y07's Global Critical Strike Chance), and 703 that predate the game at
/// 3.30's tables: the lines taken before the patch (`captured_before_330`)
/// under the 98 stats whose site text moved between the captures of
/// 2026-09-12 and 2026-11-17, counted apart and never held. x01 and x03's
/// twenty Blight-ravaged maps are met, since a written digit is a number of
/// the line. A line under a text the export leaves unjoined is held like
/// any other, and one no form meets is counted apart by its stat, none
/// today.
#[test]
fn the_choice_before_7e_every_captured_line_is_met_by_its_ids_presence() {
    let bodies: Value = serde_json::from_str(BODIES).unwrap();
    let mut presence: BTreeMap<String, Translation> = BTreeMap::new();
    let (mut lines, mut met, mut unsupported, mut refused) = (0, 0, 0, 0);
    let mut faults: Vec<String> = Vec::new();
    // the stats 3.30 reworded: their captured lines show a wording no
    // translation gives, counted apart and never held
    let moved_at_330 = stats_moved_at_330();
    let (mut moved, mut moved_ids) = (0, BTreeSet::new());
    // the texts the export leaves unjoined: their forms are the hand
    // rules', so a captured line met by none of them is counted apart,
    // never held
    let unjoined: Value = toml::from_str(UNJOINED).unwrap();
    let unjoined: BTreeSet<&str> = unjoined["texts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t.as_str().unwrap())
        .collect();
    assert_eq!(unjoined.len(), 6, "the texts the export leaves unjoined");
    let (mut gap, mut gap_ids) = (0, BTreeSet::new());
    let table = stats::table().unwrap();
    for group in ["searches", "census"] {
        for (name, items) in bodies[group].as_object().unwrap() {
            let items = items.as_array().unwrap();
            // each item under its index, every line's id by the items it is on
            let mut on: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
            let mut by_league: BTreeMap<String, Vec<Value>> = BTreeMap::new();
            for (i, item) in items.iter().enumerate() {
                for (key, mods) in item.as_object().unwrap() {
                    if !key.ends_with("Mods") {
                        continue;
                    }
                    for m in mods.as_array().unwrap() {
                        let Some(id) = m["hash"].as_str().and_then(|h| h.strip_prefix("stat."))
                        else {
                            continue;
                        };
                        if stats::HASH_CATEGORIES.contains(&id.split('.').next().unwrap()) {
                            lines += 1;
                            on.entry(id.to_string()).or_default().insert(i);
                        }
                    }
                }
                let mut body = item.clone();
                body["id"] = json!(i.to_string());
                body["x"] = json!(i);
                body["y"] = json!(0);
                let league = item["league"].as_str().unwrap().to_string();
                by_league.entry(league).or_default().push(body);
            }
            let mut s = store();
            for (league, bodies) in by_league {
                list_tabs(&mut s, "pc", &league, json!([tab("t", "Fetched")]), 10);
                fetch_tab(&mut s, "pc", &league, "t", "Fetched", bodies, 20);
            }
            let corpus = load(&s, Some("pc"));
            for (id, holding) in on {
                let t = presence.entry(id.clone()).or_insert_with(|| {
                    let q = json!({ "query": { "stats": [{ "type": "and", "filters": [{ "id": id }] }] } });
                    translate(&decode_json(&q).unwrap()).unwrap()
                });
                // a line per item the id is on, however many it carries
                let count = |items: &BTreeSet<usize>| -> usize {
                    items
                        .iter()
                        .map(|&i| lines_of(&items_of(&bodies, group, name)[i], &id))
                        .sum()
                };
                if moved_at_330.contains(&id) && captured_before_330(name) {
                    moved += count(&holding);
                    moved_ids.insert(id);
                    continue;
                }
                if !t.remainder.is_empty() {
                    unsupported += count(&holding);
                    continue;
                }
                let matched = matching(&corpus, &t.text);
                let (hit, missed): (BTreeSet<usize>, BTreeSet<usize>) =
                    holding.iter().partition(|i| matched.contains(i));
                met += count(&hit);
                if missed.is_empty() {
                    continue;
                }
                let clause = &t.clauses.iter().find(|c| c.at == "stats.0.0").unwrap();
                if clause.status == Status::Ambiguous
                    && clause.rows.iter().any(|r| r == "stat.text.refused")
                {
                    refused += count(&missed);
                } else if table.texts(&id).is_some_and(|texts| {
                    texts
                        .iter()
                        .any(|t| unjoined.contains(t.trim_end_matches(" (Local)")))
                }) {
                    gap += count(&missed);
                    gap_ids.insert(id.clone());
                } else {
                    faults.push(format!("{name} {id} items {missed:?}: `{}`", t.text));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    assert_eq!(moved_ids.len(), 98, "the stats 3.30 moved: {moved_ids:?}");
    assert_eq!(
        gap_ids.len(),
        0,
        "the stats the export leaves unjoined: {gap_ids:?}"
    );
    assert_eq!(
        (lines, moved, gap, met, unsupported, refused),
        (25_384, 703, 0, 24_616, 55, 10)
    );
}

fn items_of<'a>(bodies: &'a Value, group: &str, name: &str) -> &'a [Value] {
    bodies[group][name].as_array().unwrap()
}

/// How many of an item's lines the site filed under an id.
fn lines_of(item: &Value, id: &str) -> usize {
    let hash = format!("stat.{id}");
    item.as_object()
        .unwrap()
        .iter()
        .filter(|(k, _)| k.ends_with("Mods"))
        .flat_map(|(_, mods)| mods.as_array().unwrap())
        .filter(|m| m["hash"].as_str() == Some(hash.as_str()))
        .count()
}

/// The indices of the items a text matches.
fn matching(corpus: &acquisition_search::Corpus, text: &str) -> BTreeSet<usize> {
    let request: Request = serde_json::from_value(
        json!({ "query": { "text": text }, "view": { "rows": { "limit": 1000 } } }),
    )
    .unwrap();
    as_json(&answered(corpus, &request).unwrap_or_else(|e| panic!("{text}: {e}")))["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap().parse().unwrap())
        .collect()
}
