//! An item as the game writes it on Ctrl+C: the text a player pastes into
//! Path of Building or a chat, and the trade site's "Copy Item" gives. A
//! pure function of the stored body and the item's class (`class.rs`).
//!
//! # As built
//!
//! Every fact below is read from pairs of GGG's own: each item of a
//! captured trade page stands beside its text (`extended.text`,
//! `search/DIGEST.md` S53). `examples/game-text-census.rs` writes each
//! captured body and compares it with that text, byte for byte. The pairs
//! are pc items, and the console realms' are written as they are; no pair is
//! of a poe2 item, so one has no text here ([`game_text`] gives none).
//!
//! - **The frame.** A line ends in CRLF, the last included. Sections are
//!   parted by a line of eight hyphens, and one with nothing in it is not
//!   there. A row break inside one modifier or one flavour text is the
//!   body's own, LF or CRLF.
//! - **The head**: `Item Class:`, `Rarity:` (a gem's, a currency's and a
//!   card's is its frame; a Viscera has no such line), the name where it
//!   has one, the type line. A gem of two skills is headed by the first.
//! - **The sections, in order**: properties, a flask's effects closing
//!   them; `Requirements:`; `Sockets:`, a group joined by hyphens and
//!   every group followed by a space; `Item Level:`, unless a property says
//!   it; `Monster Level:`; a gem's description; enchantments; scourge
//!   lines; implicits; each area of a logbook; each of a sanctum's
//!   rewards; explicits, the veiled ones last; a gem's second skill (its
//!   name, its properties, its description, its lines); `Unidentified`;
//!   additional properties; the next level's requirements; flavour; the
//!   help line, with `Shift click to unstack.` under it; `Mirrored`;
//!   `Split`; `Corrupted`; `Unmodifiable`; `Scourged`; `Foil Unique`; the
//!   influences; crucible lines; `Synthesised Item`; `Fractured Item`; the
//!   note, as the body has it.
//! - **The Exarch's and the Eater's lines open no section**: they close the
//!   one before them, whichever it is.
//! - **A kind of line is marked** by a word after each of its rows,
//!   ` (enchant)`, ` (scourge)`, ` (crucible)` and a logbook's
//!   ` (implicit)`. No other line is: not an implicit, and not a crafted or
//!   a fractured one.
//! - **The order within a section** is the body's, but that a fractured
//!   explicit and a vestigial implicit stand first, and that the two
//!   implicits of an item of both the Exarch and the Eater are turned
//!   round.
//! - **A value's mark** is by GGG's style of it: `(augmented)` for 1 and
//!   for the elements' 4 to 7, `(unmet)` for 2, none for those of `UNMARKED`.
//! - **Only a stack of more than one says how to unstack**, and a map
//!   fragment, whose frame is `Normal`, never does.
//! - **Markup is reduced** as it is everywhere (`derive.rs`), with a
//!   zero-width space before a skill's name. GGG's own text once left some
//!   tags as they were, and its newer texts leave none.
//!
//! **What the body does not carry is not made up.** Where the item shows
//! that the game writes a line the body lacks, or holds something no pair
//! has, there is a reason and no text ([`Unwritten`]). What the body gives
//! no sign of cannot be told: a unique's skin is one.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::Deserialize;
use serde_json::{Map, Value};

use crate::class::Classed;
use crate::derive::{placed, reduced};
use crate::properties::is_poe2;
use crate::trade::catalogue::FILTERS_JSON;

/// What the game's text sets before a skill's name in a line.
const SKILL_MARK: &str = "\u{200b}";

/// The value styles the pairs show with no mark.
const UNMARKED: [i64; 8] = [0, 10, 18, 19, 20, 21, 22, 23];

/// The influences, by GGG's key, in the order their lines stand.
const INFLUENCES: [(&str, &str); 6] = [
    ("shaper", "Shaper Item"),
    ("elder", "Elder Item"),
    ("crusader", "Crusader Item"),
    ("redeemer", "Redeemer Item"),
    ("hunter", "Hunter Item"),
    ("warlord", "Warlord Item"),
];

const BREACHSTONES: &str = "Breachstones";
const RESONATORS: &str = "Delve Stackable Socketable Currency";
const CHARTS: &str = "Chart";

/// Of the several classes the table lists some bases under
/// (`Classed::All`), the one the pairs show the game's text naming.
const PRINTED: [&str; 2] = [BREACHSTONES, RESONATORS];

/// Keys that end as a displayed array's or text's does, of which the
/// game's text says nothing.
const SILENT: [&str; 5] = [
    // ids of what the explicit lines say
    "ultimatumMods",
    "notableProperties",
    // the trade site's own sums, on a listed item alone
    "pseudoMods",
    // drawn on the icon
    "stackSizeText",
    "iconTierText",
];

/// Keys with no such ending that display something, and that no pair holds.
const UNSEEN: [&str; 10] = [
    "builtInSupport",
    "unmodifiableExceptChaos",
    "doubleCorrupted",
    "sanctified",
    "lockedToCharacter",
    "lockedToAccount",
    "foreseeing",
    "ruthless",
    // the tier of an unidentified item (N56), and a flag newer than the pairs (N63)
    "unidentifiedTier",
    "forgemarked",
];

/// Why an item's text cannot be written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unwritten {
    /// The stored body is not of the shape an item has.
    Unread(String),
    /// The class table does not say one class.
    Class,
    /// The game writes something the body does not say: what.
    Lacks(&'static str),
    /// The body holds something no pair has: a key of GGG's, in backquotes,
    /// or what of a property.
    Unseen(String),
}

impl std::fmt::Display for Unwritten {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Unwritten::Unread(e) => write!(f, "the item as stored could not be read: {e}"),
            Unwritten::Class => write!(
                f,
                "the game's text begins with the item's class, which is not known for this item"
            ),
            Unwritten::Lacks(what) => write!(
                f,
                "the game's text says {what}, and the item as stored does not"
            ),
            Unwritten::Unseen(key) => write!(
                f,
                "the item has {key}, and how the game's text writes it is not known"
            ),
        }
    }
}

impl std::error::Error for Unwritten {}

/// What of a stored body the text is written from.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Stored {
    name: Option<String>,
    type_line: String,
    rarity: Option<String>,
    frame_type_id: String,
    identified: bool,
    ilvl: Option<i64>,
    monster_level: Option<i64>,
    stack_size: Option<i64>,
    note: Option<String>,
    properties: Option<Vec<Property>>,
    requirements: Option<Vec<Property>>,
    additional_properties: Option<Vec<Property>>,
    next_level_requirements: Option<Vec<Property>>,
    sockets: Option<Vec<Socket>>,
    sec_descr_text: Option<String>,
    descr_text: Option<String>,
    flavour_text: Option<Vec<String>>,
    utility_mods: Option<Vec<Mod>>,
    enchant_mods: Option<Vec<Mod>>,
    scourge_mods: Option<Vec<Mod>>,
    implicit_mods: Option<Vec<Mod>>,
    explicit_mods: Option<Vec<Mod>>,
    veiled_mods: Option<Vec<Mod>>,
    crucible_mods: Option<Vec<Mod>>,
    logbook_mods: Option<Vec<Area>>,
    rewards: Option<Vec<Rewards>>,
    hybrid: Option<Hybrid>,
    influences: Option<BTreeMap<String, bool>>,
    foil_variation: Option<i64>,
    scourged: Option<Value>,
    #[serde(default)]
    duplicated: bool,
    #[serde(default)]
    split: bool,
    #[serde(default)]
    corrupted: bool,
    #[serde(default)]
    unmodifiable: bool,
    #[serde(default)]
    searing: bool,
    #[serde(default)]
    tangled: bool,
    #[serde(default)]
    is_relic: bool,
    #[serde(default)]
    synthesised: bool,
    #[serde(default)]
    fractured: bool,
    #[serde(flatten)]
    rest: Map<String, Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Property {
    name: String,
    #[serde(default)]
    values: Vec<(String, i64)>,
    display_mode: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Socket {
    group: i64,
    s_colour: String,
}

/// A modifier in both shapes a body gives one.
#[derive(Deserialize)]
#[serde(untagged)]
enum Mod {
    Text(String),
    Of {
        description: String,
        flags: Option<BTreeMap<String, bool>>,
    },
}

impl Mod {
    fn text(&self) -> &str {
        match self {
            Mod::Text(text)
            | Mod::Of {
                description: text, ..
            } => text,
        }
    }

    fn is(&self, flag: &str) -> bool {
        match self {
            Mod::Text(_) => false,
            Mod::Of { flags, .. } => flags
                .as_ref()
                .is_some_and(|flags| flags.get(flag) == Some(&true)),
        }
    }
}

#[derive(Deserialize)]
struct Area {
    name: String,
    faction: Faction,
    mods: Vec<Mod>,
}

#[derive(Deserialize)]
struct Faction {
    name: String,
}

#[derive(Deserialize)]
struct Rewards {
    label: String,
    /// How many of each currency, by the trade site's id.
    rewards: Map<String, Value>,
}

/// A gem's second skill.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Hybrid {
    base_type_name: String,
    properties: Option<Vec<Property>>,
    sec_descr_text: Option<String>,
    explicit_mods: Option<Vec<Mod>>,
}

/// The game's text of the item whose stored body is `body`, held in `realm`
/// and of `class`; or why there is none to give. None at all of a poe2
/// item, which no pair covers (the module doc).
pub fn game_text(realm: &str, body: &str, class: &Classed) -> Option<Result<String, Unwritten>> {
    (!is_poe2(realm)).then(|| {
        let stored: Stored =
            serde_json::from_str(body).map_err(|e| Unwritten::Unread(e.to_string()))?;
        written(stored, class)
    })
}

fn written(item: Stored, class: &Classed) -> Result<String, Unwritten> {
    let class = match class.names().as_slice() {
        [one] => *one,
        several => *several
            .iter()
            .find(|name| PRINTED.contains(name))
            .ok_or(Unwritten::Class)?,
    };
    if let Some(key) = item.rest.keys().find(|key| unseen(key)) {
        return Err(Unwritten::Unseen(format!("`{key}`")));
    }
    if class == CHARTS {
        return Err(Unwritten::Lacks("which shape the chart is"));
    }
    if class == RESONATORS && item.sockets.as_ref().is_none_or(Vec::is_empty) {
        return Err(Unwritten::Lacks("how many sockets the resonator has"));
    }

    let mut text = Sections::default();
    text.section(head(&item, class)?);
    let mut lines = properties(&item.properties)?;
    lines.extend(mods(&item.utility_mods));
    text.section(lines);
    text.titled("Requirements:", properties(&item.requirements)?);
    text.section(sockets(&item.sockets));
    let says_level = |p: &Property| p.name == "Item Level";
    if !item.properties.iter().flatten().any(says_level) {
        text.level("Item Level", item.ilvl);
    }
    text.level("Monster Level", item.monster_level);
    text.text(&item.sec_descr_text);
    text.section(marked(&item.enchant_mods, "enchant"));
    text.section(marked(&item.scourge_mods, "scourge"));
    text.section(implicits(&item));
    for area in item.logbook_mods.iter().flatten() {
        let mut lines = vec![shown(&area.name), shown(&area.faction.name)];
        lines.extend(area.mods.iter().map(|m| with_word(m, "implicit")));
        text.section(lines);
    }
    for of in item.rewards.iter().flatten() {
        text.section(vec![rewards(of)?]);
    }
    text.section(explicits(&item));
    if let Some(second) = &item.hybrid {
        text.section(vec![shown(&item.type_line)]);
        text.section(properties(&second.properties)?);
        text.text(&second.sec_descr_text);
        text.section(mods(&second.explicit_mods));
    }
    text.says(!item.identified, "Unidentified");
    text.section(properties(&item.additional_properties)?);
    text.titled(
        "Next-level requirements:",
        properties(&item.next_level_requirements)?,
    );
    text.text(&item.flavour_text.as_ref().map(|rows| rows.join("\n")));
    let mut help: Vec<String> = item.descr_text.iter().map(|t| shown(t)).collect();
    if item.stack_size.is_some_and(|n| n > 1) && item.frame_type_id != "Normal" {
        help.push("Shift click to unstack.".to_string());
    }
    text.section(help);
    text.says(item.duplicated, "Mirrored");
    text.says(item.split, "Split");
    text.says(item.corrupted, "Corrupted");
    text.closes(item.searing, "Searing Exarch Item");
    text.closes(item.tangled, "Eater of Worlds Item");
    text.says(item.unmodifiable, "Unmodifiable");
    text.says(item.scourged.is_some(), "Scourged");
    if item.is_relic {
        text.section(vec![foil(item.foil_variation)?]);
    }
    let influenced = |key: &str| {
        let influences = item.influences.as_ref();
        influences.is_some_and(|held| held.get(key) == Some(&true))
    };
    text.section(
        INFLUENCES
            .iter()
            .filter(|(key, _)| influenced(key))
            .map(|(_, line)| line.to_string())
            .collect(),
    );
    text.section(marked(&item.crucible_mods, "crucible"));
    text.says(item.synthesised, "Synthesised Item");
    text.says(item.fractured, "Fractured Item");
    text.section(item.note.iter().map(|n| format!("Note: {n}")).collect());
    Ok(text.0.join("--------\r\n"))
}

/// Whether a key [`Stored`] does not name displays something no pair holds.
fn unseen(key: &str) -> bool {
    let displays = ["Mods", "Text", "Properties", "Requirements", "Skills"]
        .iter()
        .any(|end| key.ends_with(end));
    (displays && !SILENT.contains(&key)) || UNSEEN.contains(&key)
}

/// The text's sections, each its lines with their ends.
#[derive(Default)]
struct Sections(Vec<String>);

impl Sections {
    fn section(&mut self, lines: Vec<String>) {
        if !lines.is_empty() {
            self.0
                .push(lines.iter().map(|line| format!("{line}\r\n")).collect());
        }
    }

    fn titled(&mut self, title: &str, mut lines: Vec<String>) {
        if !lines.is_empty() {
            lines.insert(0, title.to_string());
        }
        self.section(lines);
    }

    fn text(&mut self, text: &Option<String>) {
        let text = text.iter().filter(|text| !text.is_empty());
        self.section(text.map(|text| shown(text)).collect());
    }

    fn says(&mut self, is: bool, line: &str) {
        if is {
            self.section(vec![line.to_string()]);
        }
    }

    /// GGG gives 0 for a level the game does not show.
    fn level(&mut self, name: &str, level: Option<i64>) {
        let level = level.filter(|level| *level != 0);
        self.section(level.iter().map(|n| format!("{name}: {n}")).collect());
    }

    /// A line of the section before it.
    fn closes(&mut self, is: bool, line: &str) {
        if is && let Some(last) = self.0.last_mut() {
            last.push_str(line);
            last.push_str("\r\n");
        }
    }
}

fn shown(text: &str) -> String {
    reduced(text, SKILL_MARK)
}

fn head(item: &Stored, class: &str) -> Result<Vec<String>, Unwritten> {
    let mut lines = vec![format!("Item Class: {class}")];
    let rarity = match (item.frame_type_id.as_str(), item.rarity.as_deref()) {
        ("Viscera", _) => None,
        (frame @ ("Gem" | "Currency"), _) => Some(frame),
        ("DivinationCard", _) => Some("Divination Card"),
        (_, Some(rarity)) => Some(rarity),
        ("Normal", None) => Some("Normal"),
        (_, None) => return Err(Unwritten::Lacks("the item's rarity")),
    };
    lines.extend(rarity.map(|rarity| format!("Rarity: {rarity}")));
    let name = item.name.iter().filter(|name| !name.is_empty());
    lines.extend(name.map(|name| shown(name)));
    lines.push(shown(match &item.hybrid {
        Some(second) => &second.base_type_name,
        None => &item.type_line,
    }));
    Ok(lines)
}

fn properties(of: &Option<Vec<Property>>) -> Result<Vec<String>, Unwritten> {
    of.iter().flatten().map(property).collect()
}

fn property(p: &Property) -> Result<String, Unwritten> {
    let name = shown(&p.name);
    let values = p
        .values
        .iter()
        .map(|(value, style)| {
            let mark = match style {
                1 | 4..=7 => " (augmented)",
                2 => " (unmet)",
                style if UNMARKED.contains(style) => "",
                style => return Err(Unwritten::Unseen(format!("a value of style {style}"))),
            };
            Ok(format!("{}{mark}", shown(value)))
        })
        .collect::<Result<Vec<String>, Unwritten>>()?;
    match p.display_mode {
        3 => Ok(placed(&name, &values)),
        0..=2 if values.is_empty() => Ok(name),
        0..=2 if name.is_empty() => Ok(values.join(", ")),
        0..=2 => Ok(format!("{name}: {}", values.join(", "))),
        mode => Err(Unwritten::Unseen(format!(
            "a property of display mode {mode}"
        ))),
    }
}

fn sockets(of: &Option<Vec<Socket>>) -> Vec<String> {
    let sockets = of.as_deref().unwrap_or_default();
    if sockets.is_empty() {
        return Vec::new();
    }
    let groups: Vec<String> = sockets
        .chunk_by(|a, b| a.group == b.group)
        .map(|group| {
            // a resonator's `DV` is written `D`
            let colours: Vec<&str> = group
                .iter()
                .map(|s| s.s_colour.get(..1).unwrap_or_default())
                .collect();
            colours.join("-")
        })
        .collect();
    vec![format!("Sockets: {} ", groups.join(" "))]
}

fn mods(of: &Option<Vec<Mod>>) -> Vec<String> {
    of.iter().flatten().map(|m| shown(m.text())).collect()
}

fn marked(of: &Option<Vec<Mod>>, word: &str) -> Vec<String> {
    of.iter().flatten().map(|m| with_word(m, word)).collect()
}

/// The modifier with ` (word)` after each of its rows.
fn with_word(m: &Mod, word: &str) -> String {
    let text = shown(m.text());
    let rows: Vec<String> = text
        .split('\n')
        .map(|row| match row.strip_suffix('\r') {
            Some(row) => format!("{row} ({word})\r"),
            None => format!("{row} ({word})"),
        })
        .collect();
    rows.join("\n")
}

/// The lines of the mods, those with `flag` first.
fn flagged_first<'a>(mods: impl Iterator<Item = &'a Mod> + Clone, flag: &str) -> Vec<String> {
    let first = mods.clone().filter(|m| m.is(flag));
    let rest = mods.filter(|m| !m.is(flag));
    first.chain(rest).map(|m| shown(m.text())).collect()
}

fn implicits(item: &Stored) -> Vec<String> {
    let mods = item.implicit_mods.as_deref().unwrap_or_default();
    if item.searing && item.tangled {
        flagged_first(mods.iter().rev(), "vestigial")
    } else {
        flagged_first(mods.iter(), "vestigial")
    }
}

fn explicits(item: &Stored) -> Vec<String> {
    let mods = item.explicit_mods.as_deref().unwrap_or_default();
    let mut lines = flagged_first(mods.iter(), "fractured");
    // `Suffix05` and `Veiled Suffix`, the two spellings a store holds
    // (`derive.rs`), are one line
    lines.extend(item.veiled_mods.iter().flatten().map(|m| {
        let text = m.text().trim_end_matches(|c: char| c.is_ascii_digit());
        format!("Veiled {}", text.strip_prefix("Veiled ").unwrap_or(text))
    }));
    lines
}

fn rewards(of: &Rewards) -> Result<String, Unwritten> {
    let unnamed = Unwritten::Lacks("the names of the rewards");
    let currencies = acquisition_plan::currency::table().map_err(|_| unnamed.clone())?;
    let each = of
        .rewards
        .iter()
        .map(|(id, count)| {
            let currency = currencies.resolve(id).ok_or_else(|| unnamed.clone())?;
            Ok(format!("{count}x {}", currency.display))
        })
        .collect::<Result<Vec<String>, Unwritten>>()?;
    Ok(format!("{}: {}", of.label, each.join(", ")))
}

/// The names of the foil variations, as the trade site's own filter lists
/// them by number.
static FOILS: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
    let filters: Value = serde_json::from_str(FILTERS_JSON).unwrap_or_default();
    let list = |value: &Value| value.as_array().cloned().unwrap_or_default();
    list(&filters["result"])
        .iter()
        .flat_map(|group| list(&group["filters"]))
        .filter(|filter| filter["id"] == "foil_variation")
        .flat_map(|filter| list(&filter["option"]["options"]))
        .filter_map(|option| {
            let word = |key: &str| option[key].as_str().map(str::to_string);
            Some((word("id")?, word("text")?))
        })
        .collect()
});

fn foil(variation: Option<i64>) -> Result<String, Unwritten> {
    // the site's 0 is its own word for a foil of no variation
    match variation {
        None => Ok("Foil Unique".to_string()),
        Some(n) if n > 0 => FOILS
            .get(&n.to_string())
            .map(|name| format!("Foil Unique ({name})"))
            .ok_or(Unwritten::Lacks("which foil it is")),
        Some(_) => Err(Unwritten::Lacks("which foil it is")),
    }
}
