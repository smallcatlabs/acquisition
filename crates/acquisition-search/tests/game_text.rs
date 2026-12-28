//! An item's text as the game writes it (`game_text.rs`): one item of each
//! kind as one golden, a text or a reason for each of the mock daemon's
//! items, and each reason there is none. What the format is was measured on
//! GGG's own texts (`examples/game-text-census.rs`), which are other
//! players' items and stay out of the tree: every body here is the mock's or
//! written for the test.

use acquisition_search::{Facts, Unwritten, class, derive, game_text};
use serde_json::{Value, json};

use crate::panel::{golden, mock_items};

/// The text of `body` in `realm`, as the window asks for it.
fn text_in(realm: &str, body: &Value) -> Option<Result<String, Unwritten>> {
    let facts = Facts {
        realm: realm.to_string(),
        ..Facts::default()
    };
    let body = body.to_string();
    let class = class::table().unwrap().classify(&derive(facts, &body));
    game_text(realm, &body, &class)
}

fn text(body: &Value) -> Result<String, Unwritten> {
    text_in("pc", body).expect("a pc item has a text or a reason")
}

/// A text as the golden shows it: a line for each of its lines, every one
/// held to end in CRLF, a row break inside one written `\n`, a space that
/// ends one `·` and a zero-width space `<zwsp>`.
fn visible(text: &str) -> String {
    text.split_inclusive("\r\n")
        .map(|line| {
            let line = line.strip_suffix("\r\n").expect("each line ends in CRLF");
            let line = line.replace('\n', "\\n").replace('\u{200b}', "<zwsp>");
            let kept = line.trim_end_matches(' ');
            format!("{kept}{}\n", "·".repeat(line.len() - kept.len()))
        })
        .collect()
}

fn property(name: &str, value: &str, style: i64) -> Value {
    json!({ "name": name, "values": [[value, style]], "displayMode": 0 })
}

fn level(n: &str) -> Value {
    json!([property("Level", n, 0)])
}

/// `more` over an identified item of `base` and `frame`, its rarity its
/// frame where `more` says none.
fn body(base: &str, frame: &str, more: Value) -> Value {
    let mut body = json!({ "name": "", "typeLine": base, "baseType": base,
        "frameTypeId": frame, "identified": true, "ilvl": 0 });
    if ["Normal", "Magic", "Rare", "Unique"].contains(&frame) {
        body["rarity"] = json!(frame);
    }
    for (key, value) in more.as_object().unwrap() {
        body[key] = value.clone();
    }
    body
}

/// Items of the kinds the mock daemon's lack, each with a part no other has.
fn kinds() -> Vec<(&'static str, Value)> {
    let line = |text: &str, flag: &str| json!({ "description": text, "flags": { flag: true } });
    vec![
        (
            "a weapon of linked sockets, its lines crafted and fractured",
            body(
                "Imperial Claw",
                "Rare",
                json!({
                    "name": "Storm Song", "ilvl": 84, "fractured": true,
                    "properties": [
                        { "name": "Claw", "values": [], "displayMode": 0 },
                        property("Quality", "+20%", 1),
                        { "name": "Elemental Damage", "values": [["3-5", 4], ["1-60", 6]], "displayMode": 0 },
                        { "name": "Weapon Range: {0} metres", "values": [["1.1", 0]], "displayMode": 3 },
                    ],
                    "requirements": [property("Level", "68", 0),
                        { "name": "Dex", "values": [["131", 0]], "displayMode": 1 }],
                    "sockets": [{ "group": 0, "sColour": "R" }, { "group": 0, "sColour": "G" },
                        { "group": 1, "sColour": "W" }],
                    "enchantMods": ["Two rows\nof one enchantment"],
                    "implicitMods": ["Grants 46 Life per Enemy Hit"],
                    "explicitMods": ["Adds 3 to 5 Fire Damage",
                        line("+25 to Dexterity", "crafted"),
                        line("+30% to Global Critical Strike Multiplier", "fractured")],
                    "veiledMods": ["Suffix05"], "veiled": true,
                    "crucibleMods": ["5% increased Attack Speed"],
                }),
            ),
        ),
        (
            "gloves of the Exarch and the Eater, scourged, corrupted and influenced",
            body(
                "Titan Gauntlets",
                "Rare",
                json!({
                    "name": "Dire Grip", "ilvl": 86, "searing": true, "tangled": true, "corrupted": true,
                    "influences": { "hunter": true, "shaper": true }, "shaper": true,
                    "scourged": { "tier": 1 }, "scourgeMods": ["-24 to maximum Life"],
                    "implicitMods": ["The Exarch's line", "The Eater's line"],
                    "explicitMods": ["+16% to [PlayerItemRarity|Item Rarity]"],
                }),
            ),
        ),
        (
            "a unique, foil, mirrored, split and unmodifiable, with a skill",
            body(
                "Sinner Tricorne",
                "SupporterFoil",
                json!({
                    "name": "Alpha's Howl", "rarity": "Unique", "ilvl": 70, "isRelic": true,
                    "foilVariation": 6, "duplicated": true, "split": true, "unmodifiable": true,
                    "synthesised": true,
                    "explicitMods": ["Grants Level 20 [Spirit::20|Spirit Burst] Skill", "Two rows\nof one line"],
                    "flavourText": ["Nature respects the strong \r", "And paints the snow red"],
                }),
            ),
        ),
        (
            "an unidentified unique",
            body(
                "Onyx Amulet",
                "Unique",
                json!({ "identified": false, "ilvl": 80,
                "requirements": level("20"), "implicitMods": ["+16 to all Attributes"] }),
            ),
        ),
        (
            "a flask",
            body(
                "Granite Flask",
                "Magic",
                json!({
                    "typeLine": "Chemist's Granite Flask of Armour", "ilvl": 60,
                    "properties": [{ "name": "Consumes {0} of {1} Charges on use",
                        "values": [["22", 1], ["60", 0]], "displayMode": 3 }],
                    "utilityMods": ["+1500 to Armour"], "requirements": level("27"),
                    "explicitMods": ["25% reduced Charges per use"],
                    "descrText": "Right click to drink.",
                }),
            ),
        ),
        (
            "a vaal gem",
            body(
                "Vaal Discipline",
                "Gem",
                json!({
                    "support": false, "corrupted": true,
                    "properties": [{ "name": "Aura, Vaal", "values": [], "displayMode": 0 }, property("Level", "1", 0)],
                    "requirements": level("24"),
                    "secDescrText": "Casts an aura.",
                    "explicitMods": ["Allies gain 60 additional Energy Shield"],
                    "hybrid": { "isVaalGem": true, "baseTypeName": "Discipline",
                        "properties": [property("Souls Per Use", "50", 0)],
                        "secDescrText": "Casts a temporary aura.",
                        "explicitMods": ["Base duration is 3.00 seconds"] },
                    "additionalProperties": [{ "name": "Experience", "values": [["1/118383", 0]], "displayMode": 2 }],
                    "nextLevelRequirements": level("27"),
                    "descrText": "Place into an item socket.",
                }),
            ),
        ),
        (
            "a stack of currency",
            body(
                "Chaos Orb",
                "Currency",
                json!({ "stackSize": 7, "maxStackSize": 20,
                "properties": [property("Stack Size", "7/20", 0)],
                "explicitMods": ["Reforges a rare item"],
                "descrText": "Right click this item.", "note": "~price 1 divine" }),
            ),
        ),
        (
            "a divination card",
            body(
                "The Doctor",
                "DivinationCard",
                json!({ "stackSize": 2,
                "properties": [property("Stack Size", "2/8", 0)],
                "explicitMods": ["<uniqueitem>{Headhunter}"],
                "flavourText": ["<size:27>{One row \r", "and another}"] }),
            ),
        ),
        (
            "a resonator with an unmet requirement",
            body(
                "Primitive Chaotic Resonator",
                "Currency",
                json!({ "stackSize": 1, "delve": true,
                "properties": [property("Stack Size", "1/10", 0),
                    { "name": "Requires {0} Socketed Fossil", "values": [["1", 2]], "displayMode": 3 }],
                "sockets": [{ "group": 0, "attr": "DV", "sColour": "DV" }] }),
            ),
        ),
        (
            "a logbook",
            body(
                "Expedition Logbook",
                "Normal",
                json!({ "ilvl": 47,
                "logbookMods": [{ "name": "Bluffs", "faction": { "id": "Faction3", "name": "Order of the Chalice" },
                    "mods": ["Area contains 26% increased number of Remnants"] }] }),
            ),
        ),
        (
            "a sanctum with rewards",
            body(
                "Sanctum Vaults Research",
                "Normal",
                json!({ "ilvl": 68,
                "properties": [{ "name": "Pacts", "values": [["Apex Pact", 23]], "displayMode": 0 }],
                "rewards": [{ "label": "Rewards on Floor Completion", "rewards": { "regret": 6, "gcp": 5 } }] }),
            ),
        ),
        (
            "a breachstone",
            body("Xoph's Breachstone", "Normal", json!({})),
        ),
    ]
}

/// The text of one item of each kind: the mock daemon's equipment, jewel,
/// map and uniques, and [`kinds`].
#[test]
fn the_texts_of_one_item_of_each_kind() {
    let mock = mock_items();
    let mut shown = String::new();
    let mut show = |kind: &str, body: &Value| {
        let text = text(body).unwrap_or_else(|why| panic!("{kind}: {why}"));
        shown.push_str(&format!("=== {kind}\n{}\n", visible(&text)));
    };
    for name in [
        "Empyrean Knot",
        "Ghoul Joy",
        "Dark Realm",
        "Doryani's Prototype",
    ] {
        let body = mock.iter().find(|body| body["name"] == name);
        show(&format!("the mock's {name}"), body.unwrap());
    }
    for (kind, body) in kinds() {
        show(kind, &body);
    }
    // what a regenerated golden must still say
    for fact in [
        // the item level closes a section, the sockets' row in a space
        "--------\nSockets: R-G W·\n--------\nItem Level: 84\n",
        // each row of an enchantment is marked; a fractured line is first
        "Two rows (enchant)\\nof one enchantment (enchant)\n",
        "+30% to Global Critical Strike Multiplier\nAdds 3 to 5 Fire Damage\n+25 to Dexterity\nVeiled Suffix\n",
        // the Eater's implicit first, and their two lines in Corrupted's section
        "The Eater's line\nThe Exarch's line\n",
        "--------\nCorrupted\nSearing Exarch Item\nEater of Worlds Item\n--------\n",
        "Grants Level 20 <zwsp>Spirit Burst Skill\n",
        "Foil Unique (Aureate)\n",
        "Rarity: Gem\nDiscipline\n",
        "Right click this item.\nShift click to unstack.\n--------\nNote: ~price 1 divine\n",
    ] {
        assert!(shown.contains(fact), "{fact}\nin\n{shown}");
    }
    golden(file!(), "kinds", &shown);
}

/// Every item of the mock daemon's world has its text, but for the items
/// whose base is no base of the game's, which have the reason.
#[test]
fn each_of_the_mock_items_has_a_text_or_a_reason() {
    for body in mock_items() {
        let made_up = body["typeLine"].as_str().unwrap().starts_with("Fake Item");
        match text(&body) {
            Ok(text) => assert!(!made_up && text.starts_with("Item Class: "), "{text}"),
            Err(why) => assert!(made_up && why == Unwritten::Class, "{body}: {why}"),
        }
    }
}

/// Where the body lacks what the game writes, or holds what no text of
/// the game's was seen with, there is a reason, in words a player reads,
/// and no text. A key that displays nothing is no reason.
#[test]
fn what_cannot_be_written_is_a_reason() {
    let ring = |more: Value| body("Coral Ring", "Rare", more);
    for (body, why) in [
        (
            body("Coral Forest Chart", "Magic", json!({})),
            "the game's text says which shape the chart is, and the item as stored does not",
        ),
        (
            body("Primitive Chaotic Resonator", "Currency", json!({})),
            "the game's text says how many sockets the resonator has, and the item as stored does not",
        ),
        (
            ring(json!({ "isRelic": true, "foilVariation": 99 })),
            "the game's text says which foil it is, and the item as stored does not",
        ),
        (
            ring(json!({ "omenMods": ["A line"] })),
            "the item has `omenMods`, and how the game's text writes it is not known",
        ),
        (
            ring(json!({ "builtInSupport": "Supported by Level 1 Immolate" })),
            "the item has `builtInSupport`, and how the game's text writes it is not known",
        ),
        (
            ring(json!({ "identified": false, "unidentifiedTier": 3 })),
            "the item has `unidentifiedTier`, and how the game's text writes it is not known",
        ),
        (
            ring(json!({ "forgemarked": true })),
            "the item has `forgemarked`, and how the game's text writes it is not known",
        ),
        (
            ring(json!({ "properties": [property("Quality", "+20%", 15)] })),
            "the item has a value of style 15, and how the game's text writes it is not known",
        ),
        (
            body("A base no table has", "Rare", json!({})),
            "the game's text begins with the item's class, which is not known for this item",
        ),
    ] {
        assert_eq!(text(&body).unwrap_err().to_string(), why);
    }
    let unread = text(&ring(json!({ "explicitMods": "no list" }))).unwrap_err();
    assert!(matches!(unread, Unwritten::Unread(_)), "{unread}");

    let plain = text(&ring(json!({}))).unwrap();
    let silent = json!({ "x": 3, "ultimatumMods": [{ "type": "A", "tier": 1 }], "stackSizeText": "10K",
        "aKeyAddedLater": true });
    assert_eq!(text(&ring(silent)).unwrap(), plain);
}

/// A poe2 item has no text and no reason: no pair covers one.
#[test]
fn a_poe2_item_has_none() {
    let ring = body("Coral Ring", "Rare", json!({}));
    assert_eq!(text_in("poe2", &ring), None);
    assert_eq!(text_in("xbox", &ring), text_in("pc", &ring));
}
