//! The panel (`panel.rs`): an item's displayed strings in the blocks and
//! order of GGG's item template. The table is held to the committed
//! extract of the template; each of the mock daemon's items, and a body
//! for each part they lack, shows every string it displays once; the
//! mock items' panels are one golden.

use std::collections::BTreeMap;

use acquisition_search::panel::{self, Block, NOT_DRAWN, Part, TABLE};
use acquisition_search::{Facts, Item, derive};
use serde_json::{Value, json};

#[path = "../../acquisition-client/tests/harness/diff.rs"]
mod diff;

/// The extract of the template (`search/trade-query/scripts/item-template.py`).
const EXTRACT: &str = include_str!("../../../search/trade-query/data/item-template-2026-09-12.txt");

/// The items a seat meets: the mock daemon's.
pub(crate) const MOCK_ITEMS: &str = include_str!("../../acquisition-daemon/src/mock-items.json");

fn facts(id: &str) -> Facts {
    Facts {
        id: id.into(),
        realm: "pc".into(),
        league: Some("Standard".into()),
        location_kind: "stash".into(),
        location_id: "tab1".into(),
        container: Some("items".into()),
        socketed_in: None,
        first_seen: 100,
        first_seen_age: None,
        last_seen: 200,
        last_seen_age: None,
        removed_at: None,
        removed_at_age: None,
    }
}

fn item(body: &Value) -> Item {
    derive(facts(body["id"].as_str().unwrap_or("i")), &body.to_string())
}

/// The panel as text: a block's lines, each `kind  text`, a row break
/// indented under its line, a space that ends a row written `·`, and
/// `--` between two blocks.
fn text(blocks: &[Block]) -> String {
    let row = |row: &str| {
        let kept = row.trim_end_matches(' ');
        format!("{kept}{}", "·".repeat(row.len() - kept.len()))
    };
    let lines: Vec<String> = blocks
        .iter()
        .map(|b| {
            b.lines
                .iter()
                .map(|l| {
                    let rows: Vec<String> = l.text.split('\n').map(row).collect();
                    format!("{:<14}{}", l.kind, rows.join("\n              "))
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
        .collect();
    lines.join("\n--\n")
}

/// The panel as (kind, text), block by block.
fn kinds(item: &Item) -> Vec<Vec<(String, String)>> {
    panel::panel(item)
        .into_iter()
        .map(|b| b.lines.into_iter().map(|l| (l.kind, l.text)).collect())
        .collect()
}

/// The mock daemon's items, each socketed item one of its own, in the
/// fixture's order.
pub(crate) fn mock_items() -> Vec<Value> {
    let fixture: BTreeMap<String, Vec<Value>> = serde_json::from_str(MOCK_ITEMS).unwrap();
    let mut items = Vec::new();
    for listed in fixture.values() {
        for body in listed {
            items.push(body.clone());
            for socketed in body["socketedItems"].as_array().into_iter().flatten() {
                items.push(socketed.clone());
            }
        }
    }
    items
}

/// A body for each part the table draws that the mock items lack: every
/// source the table names and one it does not, the properties of an
/// array it does not name, the texts, the note and each state's word.
fn every_part() -> Vec<Value> {
    let mut every = json!({
        "id": "every", "name": "Every Part", "typeLine": "Iron Ring", "baseType": "Iron Ring",
        "rarity": "Rare", "frameTypeId": "Rare", "identified": false, "unidentifiedTier": 3,
        "ilvl": 84, "duplicated": true, "split": true, "unmodifiable": true,
        "sanctified": true, "corrupted": true, "doubleCorrupted": true,
        "properties": [{"name": "Quality", "values": [["+20%", 1]], "displayMode": 0}],
        "additionalProperties": [{"name": "Experience", "values": [["1/100", 0]], "displayMode": 2}],
        "hybrid": {"isVaalGem": true,
                   "properties": [{"name": "Souls Per Use", "values": [["20", 0]], "displayMode": 0}],
                   "explicitMods": ["Base skill line"]},
        "prophecyText": "A prophecy's own text",
        "note": "~price 1 chaos"
    });
    for (key, line) in [
        ("utilityMods", "12% increased Movement Speed"),
        ("enchantMods", "Enchanted: 10% increased Damage"),
        ("runeMods", "+8% to Fire Resistance"),
        ("scourgeMods", "+30 to maximum Mana"),
        ("implicitMods", "+20 to maximum Life"),
        ("fracturedMods", "+40 to Strength"),
        ("explicitMods", "+75 to maximum Life"),
        ("bondedMods", "+5% to Chaos Resistance"),
        ("mutatedMods", "10% increased Attack Speed"),
        ("craftedMods", "+25 to maximum Energy Shield"),
        ("desecratedMods", "+12% to Cold Resistance"),
        ("veiledMods", "Suffix01"),
        ("pseudoMods", "+80 total maximum Life"),
        ("omenMods", "A source the template does not name"),
        ("cosmeticMods", "Has a Unique Effect"),
        ("crucibleMods", "5% increased Global Defences"),
    ] {
        every[key] = json!([line]);
    }
    let chaos = json!({
        "id": "chaos", "name": "", "typeLine": "Vaal Orb", "baseType": "Vaal Orb",
        "frameTypeId": "Currency", "identified": true, "unmodifiableExceptChaos": true
    });
    vec![every, chaos]
}

/// The strings `item` displays, but its header and its state: what its
/// panel must hold once each.
fn displayed(item: &Item) -> Vec<String> {
    let mut all: Vec<String> = item.properties.iter().map(|p| p.text.clone()).collect();
    all.extend(item.item_level.clone());
    all.extend(item.monster_level.clone());
    all.extend(item.requires.clone());
    all.extend(item.lines.iter().map(|l| l.text.clone()));
    all.extend(item.note.clone());
    for key in ["secDescrText", "flavourText", "prophecyText", "descrText"] {
        all.extend(item.texts.get(key).cloned());
    }
    all.sort();
    all
}

const STATE_KINDS: [&str; 6] = [
    "unidentified",
    "mirrored",
    "split",
    "unmodifiable",
    "sanctified",
    "corrupted",
];

/// The table is the extract's order: each part by GGG's key in the
/// extract's order, two in one section exactly where no separator stands
/// between them, and the keys not drawn `NOT_DRAWN` and no other.
#[test]
fn the_table_is_the_order_of_the_extract() {
    let mut lines = EXTRACT.lines();
    let first = lines.next().unwrap();
    assert!(first.starts_with("sha256 "), "{first}");
    let extract: Vec<&str> = lines.collect();
    let keys: Vec<&str> = extract
        .iter()
        .copied()
        .filter(|l| !l.starts_with("---"))
        .collect();
    let drawn: Vec<String> = TABLE
        .iter()
        .flat_map(|s| s.parts.iter().filter_map(Part::key))
        .collect();
    let mut not_drawn: Vec<&str> = keys
        .iter()
        .copied()
        .filter(|k| !drawn.iter().any(|d| d == k))
        .collect();
    let mut declined = NOT_DRAWN.to_vec();
    not_drawn.sort();
    declined.sort();
    assert_eq!(
        not_drawn, declined,
        "the keys of the extract the panel does not draw"
    );
    for key in &drawn {
        assert!(
            keys.contains(&key.as_str()),
            "{key} is drawn and no key of the extract"
        );
    }
    // the extract without the keys not drawn, a run of separators one:
    // a section that would hold none of them is none
    let mut kept: Vec<String> = Vec::new();
    for line in extract {
        if NOT_DRAWN.contains(&line) {
            continue;
        }
        let rule = line.starts_with("---");
        if rule && kept.last().is_some_and(|l| l.starts_with("---")) {
            assert!(
                line == "---" && kept.last().is_some_and(|l| l == "---"),
                "a separator guarded by keys beside another: {line}"
            );
            continue;
        }
        kept.push(line.to_string());
    }
    assert_eq!(panel::order(), kept);
}

/// Every string each item displays stands once on its panel, no other
/// line does but the state's words, no block is empty, and every part
/// of the table is drawn by one item at least.
#[test]
fn every_string_an_item_displays_stands_once() {
    let bodies: Vec<Value> = mock_items().into_iter().chain(every_part()).collect();
    let mut parts_drawn = vec![false; TABLE.iter().map(|s| s.parts.len()).sum()];
    for body in &bodies {
        let item = item(body);
        assert!(item.unread.is_empty(), "{}: {:?}", body["id"], item.unread);
        let blocks = panel::panel(&item);
        assert!(blocks.iter().all(|b| !b.lines.is_empty()), "{}", body["id"]);
        let mut shown: Vec<String> = blocks
            .iter()
            .flat_map(|b| &b.lines)
            .filter(|l| !STATE_KINDS.contains(&l.kind.as_str()))
            .map(|l| l.text.clone())
            .collect();
        shown.sort();
        assert_eq!(shown, displayed(&item), "{}", body["id"]);
        let parts = TABLE.iter().flat_map(|s| s.parts);
        for (at, part) in parts.enumerate() {
            parts_drawn[at] |= !part.drawn(&item).is_empty();
        }
    }
    let parts: Vec<&Part> = TABLE.iter().flat_map(|s| s.parts).collect();
    let never: Vec<&&Part> = parts
        .iter()
        .zip(&parts_drawn)
        .filter(|(_, drawn)| !**drawn)
        .map(|(p, _)| p)
        .collect();
    assert!(never.is_empty(), "parts no item drew: {never:?}");
}

/// A corpse's level is drawn as the trade site words it by the frame,
/// `Monster Level`, and any other item's `Item Level`: one row, which
/// `show` prints and a phrase is tested against too (#422).
#[test]
fn a_corpse_draws_its_level_as_the_site_words_it() {
    for (frame, said) in [
        ("Necropolis", "Monster Level: 76"),
        ("Rare", "Item Level: 76"),
    ] {
        let item = item(&json!({
            "id": "c", "typeLine": "Perfect Hound", "baseType": "Perfect Hound",
            "frameTypeId": frame, "identified": true, "ilvl": 76
        }));
        let drawn: Vec<String> = panel::panel(&item)
            .iter()
            .flat_map(|b| &b.lines)
            .filter(|l| l.kind == "item_level")
            .map(|l| l.text.clone())
            .collect();
        assert_eq!(drawn, [said], "{frame}");
        assert_eq!(item.item_level.as_deref(), Some(said), "{frame}");
    }
}

/// The mock items' panels, one golden; a unique's flavour follows its
/// explicit lines, and a gem's description its requirements.
#[test]
fn the_mock_items_panels() {
    let mut out = String::from(
        "# golden panel/mock_items: each mock item's panel (crates/acquisition-daemon/src/mock-items.json), \
         a line its kind and its text, a space that ends a row `·`, `--` between two blocks. Regenerate under \
         ACQ_UPDATE_FIXTURES=1 and read the diff.\n",
    );
    for body in mock_items() {
        let item = item(&body);
        let blocks = panel::panel(&item);
        let named: Vec<&str> = [&item.name, &item.typeline]
            .into_iter()
            .filter_map(|n| n.as_deref())
            .collect();
        out.push_str(&format!(
            "\n== {} · {} ({})\n{}\n",
            item.facts.id,
            named.join(" · "),
            item.frame.as_deref().unwrap_or("no frame"),
            text(&blocks)
        ));
        let kinds = kinds(&item);
        let block_of = |kind: &str| kinds.iter().position(|b| b.iter().any(|(k, _)| k == kind));
        if item.frame.as_deref() == Some("Unique") {
            let flavour = block_of("flavour").expect("a unique's flavour");
            let explicit = block_of("explicit").expect("a unique's explicit lines");
            assert!(flavour > explicit, "{}", item.facts.id);
        }
        if item.frame.as_deref() == Some("Gem") {
            let requirement = block_of("requirement").expect("a gem's requirements");
            assert_eq!(
                block_of("secDescr"),
                Some(requirement + 1),
                "{}",
                item.facts.id
            );
        }
    }
    golden(file!(), "mock_items", &out);
}

/// A property, a divider and a property: two blocks.
#[test]
fn a_divider_among_the_properties_draws_two_blocks() {
    let body = json!({ "id": "d", "typeLine": "Map", "identified": true, "properties": [
        {"name": "Map Tier", "values": [["16", 0]], "displayMode": 0},
        {"name": "", "values": [], "displayMode": 4},
        {"name": "Item Quantity", "values": [["+80%", 1]], "displayMode": 0},
        {"name": "", "values": [], "displayMode": "Divider"},
        {"name": "Item Rarity", "values": [["+40%", 1]], "displayMode": 0}
    ]});
    let lines = |texts: &[&str]| -> Vec<(String, String)> {
        texts
            .iter()
            .map(|t| ("property".to_string(), t.to_string()))
            .collect()
    };
    assert_eq!(
        kinds(&item(&body)),
        [
            lines(&["Map Tier: 16"]),
            lines(&["Item Quantity: +80%"]),
            lines(&["Item Rarity: +40%"])
        ]
    );
}

/// A source the table does not name stands last among the explicit
/// lines' block, its source its kind; an array of properties it does not
/// name stands after `additionalProperties`. The explicit and the bonded
/// lines are one block with the crafted after them, but where both draw.
#[test]
fn what_the_table_does_not_name_stands_at_its_place() {
    let body = json!({ "id": "o", "typeLine": "Ring", "identified": true,
        "explicitMods": ["+75 to maximum Life"], "craftedMods": ["+20 to Strength"],
        "pseudoMods": ["+75 total maximum Life"], "omenMods": ["An omen's line"],
        "additionalProperties": [{"name": "Experience", "values": [["1/100", 0]], "displayMode": 2}],
        "hybrid": {"properties": [{"name": "Souls Per Use", "values": [["20", 0]], "displayMode": 0}],
                   "explicitMods": ["Base skill line"]},
        "flavourText": ["A line\r", "and its second"] });
    let line = |kind: &str, text: &str| (kind.to_string(), text.to_string());
    assert_eq!(
        kinds(&item(&body)),
        [
            vec![
                line("explicit", "+75 to maximum Life"),
                line("crafted", "+20 to Strength"),
                line("pseudo", "+75 total maximum Life"),
                line("hybrid", "Base skill line"),
                line("omen", "An omen's line"),
            ],
            vec![
                line("property", "Experience: 1/100"),
                line("property", "Souls Per Use: 20"),
            ],
            vec![line("flavour", "A line\nand its second")],
        ]
    );
    // where the explicit and the bonded lines both draw, the rule between
    // them stands, and the unnamed sources stay last in the explicit
    // lines' block, before it
    let mut bonded = body.clone();
    bonded["bondedMods"] = json!(["+5% to Chaos Resistance"]);
    assert_eq!(
        kinds(&item(&bonded))[..2],
        [
            vec![
                line("explicit", "+75 to maximum Life"),
                line("hybrid", "Base skill line"),
                line("omen", "An omen's line"),
            ],
            vec![
                line("bonded", "+5% to Chaos Resistance"),
                line("crafted", "+20 to Strength"),
                line("pseudo", "+75 total maximum Life"),
            ],
        ]
    );
}

/// Each state draws its word at its place: unidentified in the explicit
/// lines' block, the rest in the block after it, in the template's
/// order; a flag the search could not read draws none.
#[test]
fn each_state_draws_its_word_and_an_unread_flag_none() {
    let word = |kind: &str, text: &str| (kind.to_string(), text.to_string());
    let body = json!({ "id": "s", "typeLine": "Ring", "identified": false,
        "explicitMods": ["+75 to maximum Life"], "duplicated": true, "split": true,
        "unmodifiable": true, "sanctified": true, "corrupted": true, "note": "a note" });
    assert_eq!(
        kinds(&item(&body)),
        [
            vec![
                word("explicit", "+75 to maximum Life"),
                word("unidentified", "Unidentified")
            ],
            vec![
                word("mirrored", "Mirrored"),
                word("split", "Split"),
                word("unmodifiable", "Unmodifiable"),
                word("sanctified", "Sanctified"),
                word("corrupted", "Corrupted"),
            ],
            vec![word("note", "a note")],
        ]
    );
    let twice = json!({ "id": "t", "typeLine": "Ring", "identified": false, "unidentifiedTier": 3,
        "corrupted": true, "doubleCorrupted": true, "unmodifiableExceptChaos": true });
    assert_eq!(
        kinds(&item(&twice)),
        [
            vec![word("unidentified", "Unidentified (Tier 3)")],
            vec![
                word(
                    "unmodifiable",
                    "Modifiable only with Chaos Orbs, Vaal Orbs, Delirium Orbs and Chisels"
                ),
                word("corrupted", "Twice Corrupted"),
            ],
        ]
    );
    // unread: neither a yes nor a no, so no word
    let unread = json!({ "id": "u", "typeLine": "Ring", "identified": "no", "corrupted": 1,
        "duplicated": "yes", "explicitMods": ["+75 to maximum Life"] });
    assert_eq!(
        kinds(&item(&unread)),
        [vec![word("explicit", "+75 to maximum Life")]]
    );
}

/// The golden `<stem>/<name>.txt` under `tests/goldens/` (`file` is the
/// test file's `file!()`), as the crates' goldens are (C122): compared,
/// or written under `ACQ_UPDATE_FIXTURES=1`.
pub(crate) fn golden(file: &str, name: &str, actual: &str) {
    let stem = std::path::Path::new(file)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap();
    let shown = format!("crates/acquisition-search/tests/goldens/{stem}/{name}.txt");
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/goldens")
        .join(stem)
        .join(format!("{name}.txt"));
    if std::env::var_os("ACQ_UPDATE_FIXTURES").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{shown}: {e}"));
    diff::same_text(
        &expected,
        actual,
        &shown,
        &format!(
            "ACQ_UPDATE_FIXTURES=1 cargo nextest run -p acquisition-search --test main {stem}"
        ),
    );
}
