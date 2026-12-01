//! The panel: an item's displayed strings in the blocks and the order
//! of GGG's own item template, the one the trade site draws an item in.
//! The desktop window's card is the panel of the item picked. A function of the item alone, as
//! derived ([`mod@crate::derive`]): no store, no clock, no table read at
//! run time.
//!
//! - **The order is an extract, committed.** The template lives in the
//!   page bundle the owner saved (`search/trade-query/MANIFEST.md`),
//!   which stays local (C79, a surface is read by the method its row
//!   records); `search/trade-query/scripts/item-template.py` writes its
//!   order, names alone, to `search/trade-query/data/
//!   item-template-2026-09-12.txt`. [`TABLE`] is that order as this
//!   crate draws it, and `tests/panel.rs` holds the one to the other:
//!   each part by GGG's key in the extract's order, two parts in one
//!   [`Section`] exactly where no separator stands between them, and the
//!   keys not drawn [`NOT_DRAWN`], no more and no fewer, so a later
//!   capture's new key fails that test until it is drawn or declined.
//! - **A rule stands between two blocks that draw.** GGG's page sets a
//!   separator's flag where a key after it stands and something drawn
//!   stands before it, so a section that draws nothing draws no rule and
//!   no empty block. One section [`Section::joins`] the one before it: the
//!   separator between the explicit and the bonded lines is guarded by
//!   those two keys alone, so the two sections are one block unless
//!   both of those draw.
//! - **A divider in a property array** ([`Property::divided`]) starts a
//!   block, as the template draws a separator for it.
//! - **Nothing an item displays is left off** (C90: every `…Mods` array
//!   is a source of lines). A line whose source the table lacks stands
//!   last among the lines of the explicit lines' block, its source its
//!   kind: after the pseudo lines where the explicit and the bonded
//!   lines are one block, and after the explicit lines where the rule
//!   between them stands. A property whose array the table lacks stands after
//!   `additionalProperties`. A vaal gem's base skill is both (`hybrid`).
//! - **The state's words** ([`State`]) are the site's English, each read
//!   from the bundle where its page's function sets it beside the
//!   template: an item not identified, mirrored (`duplicated`), split,
//!   unmodifiable, sanctified, corrupted. A word stands where the item
//!   says the yes, and an unread flag says no word (C93): the search
//!   does not know it.
//!
//! [`Property::divided`]: crate::derive::Property::divided

use serde::Serialize;

use crate::derive::{Item, Part as Unreadable};

/// One section of [`TABLE`]: parts drawn in order, one block unless a
/// divider among them starts another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Section {
    pub parts: &'static [Part],
    /// The separator before it stands only where the last part of the
    /// section before and this one's first both draw; else the two are
    /// one block.
    pub joins: bool,
}

/// A part of the panel, and what it draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// An array's properties, by GGG's key.
    Properties(&'static str),
    /// The properties of every array the table does not name.
    OtherProperties,
    /// A source's lines, by its word (`explicit`: GGG's `explicitMods`).
    Lines(&'static str),
    /// The lines of every source the table does not name.
    OtherLines,
    MonsterLevel,
    ItemLevel,
    /// The requirements' row.
    Requirements,
    /// A text by GGG's key ([`Item::texts`]).
    Text(&'static str),
    /// A word the item's state says.
    Word(State),
    Note,
}

/// An item's state, as the site says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Unidentified,
    Mirrored,
    Split,
    Unmodifiable,
    Sanctified,
    Corrupted,
}

const fn section(parts: &'static [Part]) -> Section {
    Section {
        parts,
        joins: false,
    }
}

use Part::*;

/// The panel's order: the extract's, its separators each a section's
/// start (the module doc).
pub const TABLE: &[Section] = &[
    section(&[Properties("properties"), Lines("utility")]),
    section(&[MonsterLevel, ItemLevel, Requirements]),
    section(&[Text("secDescrText")]),
    section(&[Lines("enchant")]),
    section(&[Lines("rune")]),
    section(&[Lines("scourge")]),
    section(&[Lines("implicit")]),
    section(&[Lines("fractured"), Lines("explicit")]),
    Section {
        parts: &[
            Lines("bonded"),
            Lines("mutated"),
            Lines("crafted"),
            Lines("desecrated"),
            Lines("veiled"),
            Lines("pseudo"),
            OtherLines,
            Word(State::Unidentified),
        ],
        joins: true,
    },
    section(&[
        Word(State::Mirrored),
        Word(State::Split),
        Word(State::Unmodifiable),
        Word(State::Sanctified),
        Word(State::Corrupted),
    ]),
    section(&[Lines("cosmetic")]),
    section(&[Lines("crucible")]),
    section(&[Properties("additionalProperties"), OtherProperties]),
    section(&[Text("flavourText")]),
    section(&[Text("prophecyText")]),
    section(&[Text("descrText")]),
    section(&[Note]),
];

/// The template's keys the panel does not draw, by GGG's key: each
/// declined, and a key of a later capture that is neither drawn nor
/// here fails `tests/panel.rs`.
pub const NOT_DRAWN: &[&str] = &[
    "gemSockets",
    "hybrid",
    "builtInSupport",
    "logbookMods",
    "rewards",
    "grantedSkills",
    "ultimatumMods",
    "notableProperties",
    "crucible",
    "nextLevelRequirements",
    "lockedToCharacterText",
    "flavourTextNote",
    "foreseeing",
    "incubatedItem",
    "scourged",
    "lockedToAccountText",
];

/// One block of a panel: lines drawn with no rule between them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Block {
    pub lines: Vec<Drawn>,
}

/// One line of a panel: its kind, the word a page colours by, and its
/// text, a row break where the item's has one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Drawn {
    pub kind: String,
    pub text: String,
}

impl Part {
    /// GGG's key in the template, as the extract writes it; none for the
    /// parts that hold what the table does not name.
    pub fn key(&self) -> Option<String> {
        Some(match self {
            Properties(array) => array.to_string(),
            Lines(source) => format!("{source}Mods"),
            MonsterLevel => "monsterLevel".to_string(),
            ItemLevel => "itemLevel".to_string(),
            Requirements => "requirements".to_string(),
            Text(key) => key.to_string(),
            Word(state) => state.key().to_string(),
            Note => "note".to_string(),
            OtherProperties | OtherLines => return None,
        })
    }

    /// What the part draws of `item`, in order.
    pub fn drawn(&self, item: &Item) -> Vec<Drawn> {
        self.draw(item).into_iter().map(|(_, line)| line).collect()
    }

    /// What the part draws of `item`, in order, each line with whether a
    /// divider stands before it.
    fn draw(&self, item: &Item) -> Vec<(bool, Drawn)> {
        let line = |kind: &str, text: &str| {
            (
                false,
                Drawn {
                    kind: kind.to_string(),
                    text: text.to_string(),
                },
            )
        };
        let one = |kind: &str, text: &Option<String>| {
            text.iter().map(|text| line(kind, text)).collect::<Vec<_>>()
        };
        let named = |array: &str| PROPERTY_ARRAYS.contains(&array);
        match self {
            Properties(array) => properties(item, |a| a == *array),
            OtherProperties => properties(item, |a| !named(a)),
            Lines(source) => lines(item, |s| s == *source),
            OtherLines => lines(item, |s| !SOURCES.contains(&s)),
            MonsterLevel => one("monster_level", &item.monster_level),
            ItemLevel => one("item_level", &item.item_level),
            Requirements => one("requirement", &item.requires),
            Text(key) => one(
                key.strip_suffix("Text").unwrap_or(key),
                &item.texts.get(*key).cloned(),
            ),
            Word(state) => one(state.kind(), &state.word(item)),
            Note => one("note", &item.note),
        }
    }
}

/// The arrays the table names.
const PROPERTY_ARRAYS: &[&str] = &["properties", "additionalProperties"];

/// The sources the table names, by their word.
const SOURCES: &[&str] = &[
    "utility",
    "enchant",
    "rune",
    "scourge",
    "implicit",
    "fractured",
    "explicit",
    "bonded",
    "mutated",
    "crafted",
    "desecrated",
    "veiled",
    "pseudo",
    "cosmetic",
    "crucible",
];

fn properties(item: &Item, of: impl Fn(&str) -> bool) -> Vec<(bool, Drawn)> {
    item.properties
        .iter()
        .filter(|p| of(&p.array))
        .map(|p| {
            (
                p.divided,
                Drawn {
                    kind: "property".to_string(),
                    text: p.text.clone(),
                },
            )
        })
        .collect()
}

fn lines(item: &Item, of: impl Fn(&str) -> bool) -> Vec<(bool, Drawn)> {
    item.lines
        .iter()
        .filter(|l| of(&l.source))
        .map(|l| {
            (
                false,
                Drawn {
                    kind: l.source.clone(),
                    text: l.text.clone(),
                },
            )
        })
        .collect()
}

impl State {
    /// GGG's key for the word, as the template draws it.
    pub fn key(&self) -> &'static str {
        match self {
            State::Unidentified => "unidentifiedText",
            State::Mirrored => "duplicatedText",
            State::Split => "split",
            State::Unmodifiable => "unmodifiableText",
            State::Sanctified => "sanctified",
            State::Corrupted => "corruptedText",
        }
    }

    /// The kind its line is drawn as.
    pub fn kind(&self) -> &'static str {
        match self {
            State::Unidentified => "unidentified",
            State::Mirrored => "mirrored",
            State::Split => "split",
            State::Unmodifiable => "unmodifiable",
            State::Sanctified => "sanctified",
            State::Corrupted => "corrupted",
        }
    }

    /// The site's word for the state where the item says it, as the
    /// page's function sets it: none where it does not, or where the
    /// search could not read whether it does.
    pub fn word(&self, item: &Item) -> Option<String> {
        let yes = |flag: &str| item.flags.iter().any(|f| f == flag);
        let word = match self {
            // the page says it of an item whose `identified` is no yes
            State::Unidentified => {
                let unread = item
                    .unread_in(&Unreadable::Field("identified".to_string()))
                    .next()
                    .is_some();
                if yes("identified") || unread {
                    return None;
                }
                return Some(match item.unidentified_tier {
                    Some(tier) => format!("Unidentified (Tier {tier})"),
                    None => "Unidentified".to_string(),
                });
            }
            State::Mirrored if yes("duplicated") => "Mirrored",
            State::Split if yes("split") => "Split",
            State::Unmodifiable if yes("unmodifiableExceptChaos") => {
                "Modifiable only with Chaos Orbs, Vaal Orbs, Delirium Orbs and Chisels"
            }
            State::Unmodifiable if yes("unmodifiable") => "Unmodifiable",
            State::Sanctified if yes("sanctified") => "Sanctified",
            State::Corrupted if yes("corrupted") && yes("doubleCorrupted") => "Twice Corrupted",
            State::Corrupted if yes("corrupted") => "Corrupted",
            _ => return None,
        };
        Some(word.to_string())
    }
}

/// The table as the extract's lines after its first: each part's key,
/// `---` where a section starts, and `--- <a> <b>` where one joins the
/// section before (the module doc).
pub fn order() -> Vec<String> {
    let mut lines = Vec::new();
    let mut last = None;
    for (at, section) in TABLE.iter().enumerate() {
        if at > 0 {
            let first = section.parts.iter().find_map(Part::key);
            lines.push(match (section.joins, &last, first) {
                (true, Some(last), Some(first)) => format!("--- {last} {first}"),
                _ => "---".to_string(),
            });
        }
        for key in section.parts.iter().filter_map(Part::key) {
            lines.push(key.clone());
            last = Some(key);
        }
    }
    lines
}

/// The panel of `item`: its blocks in [`TABLE`]'s order, none empty,
/// each line a kind and a text (the module doc).
pub fn panel(item: &Item) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut block = Vec::new();
    let mut close = |block: &mut Vec<Drawn>| {
        if !block.is_empty() {
            blocks.push(Block {
                lines: std::mem::take(block),
            });
        }
    };
    // whether the part drawn last drew a line
    let mut drew = false;
    for section in TABLE {
        let drawn: Vec<Vec<(bool, Drawn)>> = section.parts.iter().map(|p| p.draw(item)).collect();
        let first = drawn.first().is_some_and(|d| !d.is_empty());
        let rule = !section.joins || (drew && first);
        // the unnamed sources' lines are the explicit lines' block's: where
        // a rule parts a joining section from it, they stay before the rule
        let mut drawn: Vec<(Part, Vec<(bool, Drawn)>)> =
            section.parts.iter().copied().zip(drawn).collect();
        if section.joins && rule {
            for (part, lines) in &mut drawn {
                if *part == OtherLines {
                    block.extend(std::mem::take(lines).into_iter().map(|(_, line)| line));
                }
            }
        }
        if rule {
            close(&mut block);
        }
        for (_, part) in drawn {
            drew = !part.is_empty();
            for (divided, line) in part {
                if divided {
                    close(&mut block);
                }
                block.push(line);
            }
        }
    }
    close(&mut block);
    blocks
}
