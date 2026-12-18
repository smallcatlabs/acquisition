//! Generators for the generated properties (`generated_*.rs`): queries as
//! a tree of this file's own, so that a rewrite is made on the tree and
//! only text crosses the crate's boundary, and item bodies with holes —
//! something the deriver cannot read — that a completion fills.
//!
//! The generators reach the computed values: `pseudo.total_res` over
//! resistance lines of three templates and two weights, `pseudo.dps` and
//! `pseudo.pdps` over a `properties` array — as comparisons, `has:`,
//! probes and sorts in the one composition — and the array's own holes:
//! no array, an element that is no property, a property whose values
//! cannot be read, and a value the fields cannot read as a number.
//!
//! They reach the sockets (C101): `sockets`, `links` and
//! `sockets.<word>` as comparisons, `has:` and sorts, `linked( … )` as
//! a group of socket words' and size counts in the one composition — and the
//! collection's own holes: no array, an element that is no socket, a
//! socket whose colour could not be read (an `attr` and no `sColour`),
//! and one whose group could not.
//!
//! They reach the price (C81, C100): the fixture's tab is
//! public and carries the owner's row, a note is a game price, a bulk
//! ratio, a `~skip`, a word that is no price, or a hole — a note that is no
//! string, which the store carries as unread and the listing state leaves
//! unresolved — and `has:priced`, `price.amount`, `price.currency`,
//! `price.lot` join the composition as comparisons, `has:`, probes and
//! sorts. So does `site` (C117), as a value, `has:` and a probe: the tab
//! is public and its name no price, so an item there is `search`, or
//! undecided where its note is a hole, a ratio or a `~skip` — the last
//! two by the rule, on an item with nothing unread, as the percentile is
//! ([`TermKind::Ruled`]) — and `site=none` asks a value no generated item
//! has.
//!
//! They reach the readings of other totals (C101):
//! `pseudo.count_ele_res` and `pseudo.total_all_ele_res` over the same
//! resistance lines, three templates feeding the three totals each reads
//! — the cold and the fire line one apiece, the all-elemental line every
//! one — as comparisons, `has:`, probes and sorts. A count stays when
//! every occurrence is written twice, and a least doubles as a total
//! does.
//!
//! They reach a mod displayed over several rows (C90):
//! Thread of Hope's three, its resistance the second, and a mod of two
//! rows, life and cold resistance, each with a number — so that a row's
//! first number is not its mod's — named by a row and by the whole text,
//! and the first row's number may be one the search does not read.
//! [`Body::rows_apart`] writes every such mod as its rows, each a line:
//! what a term that names a row, a sum of one and a total are to answer
//! alike.
//!
//! They reach the bases, the ranged family and the percentile (C94, C101,
//! C106): an item's base — a ring, a sword, two body armours, or a
//! `baseType` that is no string — so that `class` and `category` vary and
//! may be open, as terms, `has:`, probes and a count's keys; the ranged
//! family, the plain, the attacks' and the spells' totals of cold damage
//! over the unsuffixed line and the spells' own, with and without a slot
//! word, the plain and the spells' reading what the item is; the two
//! arrays no total reads, `crucibleMods` and `utilityMods`, with their
//! holes; and the base defence percentile over a displayed `Armour` and
//! `Energy Shield`, the lines the defence table names — a twin text, a
//! text only a local stat displays, the enchant — and the two marks that
//! say whose an implicit twin is, each a yes, a no or neither. The
//! percentile is the one value a rule leaves open on an item with nothing
//! unread (J33), which [`TermKind::Ruled`] says of its terms.
//!
//! Nothing here reads the crate's tree, binder or evaluator: a query is
//! rendered to text and asked, and a body enters through `FactsWriter::record`;
//! a row enters through the pricing area's one write.
//!
//! [`cases`] and [`config`], how a generated property runs, are the shape
//! two copies take: `acquisition-daemon/src/tests/generated.rs` and
//! `acquisition-client/src/tests/generated.rs`, kept as copies because a
//! test module is no other crate's to link and a shared test-support
//! crate would be a new dependency edge, none ruled. A change of the
//! shape here is made in both.

use std::collections::{BTreeSet, HashMap};

use acquisition_plan::price::{Buyout, Price, PriceTarget, set_buyout};
use acquisition_search::{Corpus, Request};

use super::answer;
use acquisition_store::{Annotations, Endpoint, FactsWriter, Provenance};
use proptest::prelude::*;
use serde_json::{Map, Value, json};

pub type Ids = BTreeSet<String>;

// ---- the templates every generator shares -------------------------------------------------

pub const LIFE: &str = "# to maximum Life";
pub const COLD: &str = "#% to Cold Resistance";
pub const ADDS: &str = "Adds # to # Cold Damage";
pub const FROZEN: &str = "Cannot be Frozen";
pub const SPIRIT: &str = "# to Spirit";
/// A line whose numbers are decimals: tenths, from the same small range.
pub const LEECH: &str = "#% of Damage Leeched as Life";
/// Two more rows of `pseudo.total_res` beside `COLD`'s: one at weight 1,
/// one at weight 3, so the total sums several templates by weight.
pub const FIRE: &str = "#% to Fire Resistance";
pub const ALL_RES: &str = "#% to all Elemental Resistances";
/// A mod of two rows by its whole text, as a query writes it: the row
/// break `\n` inside the quotes.
pub const LIFE_COLD: &str = "# to maximum Life\\n#% to Cold Resistance";
/// A row of Thread of Hope's mod that carries no number.
pub const PASSAGE: &str = "Passage";
/// The spells' own ranged line: a row of the spells' total that reads
/// nothing of the item, beside `ADDS`, whose row there does (J7, J30).
pub const ADDS_SPELLS: &str = "Adds # to # Cold Damage to Spells";
/// A twin text of the defence table: a local stat and a global one both
/// display it (J8).
pub const ARMOUR: &str = "# to Armour";

/// The bases an item is of: a ring, a weapon, a body armour ranging one
/// defence (armour 19 to 27) and one ranging two (armour 27 to 38,
/// energy shield 9 to 13).
pub const BASES: [&str; 4] = ["Iron Ring", "Rusted Sword", "Plate Vest", "Chainmail Vest"];

/// Values and bounds share one small range, so that a bound lands
/// immediately below, at and above a value, zero and negatives included
/// (the outside agent's transformation 9).
const LOW: i32 = -3;
const HIGH: i32 = 12;

// ---- a line's group -------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum G {
    Leaf(String),
    And(Vec<G>),
    Or(Vec<G>),
    Not(Box<G>),
}

fn quoted(template: &str) -> String {
    format!("\"{template}\"")
}

fn template_leaf() -> BoxedStrategy<String> {
    prop_oneof![
        2 => proptest::sample::select(vec![
            LIFE, COLD, ADDS, FROZEN, SPIRIT, FIRE, ALL_RES, LIFE_COLD, ADDS_SPELLS, ARMOUR,
        ])
        .prop_map(quoted),
        // a quoted string with no `#` is a phrase: a row that carries no
        // number is named by `template=`
        1 => Just(format!("template=\"{PASSAGE}\"")),
        3 => proptest::sample::select(vec![
            "template:life",
            "template:resistance",
            "template:cold",
            "template:fire",
            "template:Frozen",
            "template:spirit",
            "template:nothing",
            "template:leeched",
            "template:armour",
            // a word no line has whole and some have part of: the zero
            // block's suggestions
            "template:lifes",
            "template~\"life|resistance\"",
            "template~\"^adds\"",
            "template~\"nothing\"",
        ])
        .prop_map(str::to_string),
    ]
    .boxed()
}

/// A bound as typed: a whole number of the range, or — one time in four —
/// tenths, which is what a sum of decimal lines is compared with.
fn bound() -> BoxedStrategy<String> {
    prop_oneof![
        3 => (LOW..=HIGH).prop_map(|n| n.to_string()),
        1 => (LOW * 3..=HIGH * 3).prop_map(tenths),
    ]
    .boxed()
}

fn tenths(n: i32) -> String {
    let sign = if n < 0 { "-" } else { "" };
    format!("{sign}{}.{}", n.abs() / 10, n.abs() % 10)
}

fn restriction_leaf() -> BoxedStrategy<String> {
    proptest::sample::select(vec![
        "source=explicit",
        "source=implicit",
        "source=hybrid",
        "source:plicit",
        "source=crucible",
        "source=utility",
        "is:crafted",
        "is:fractured",
    ])
    .prop_map(str::to_string)
    .boxed()
}

fn comparison_leaf() -> BoxedStrategy<String> {
    (
        prop_oneof![
            16 => Just("arg1"),
            1 => Just("arg2"),
            1 => Just("low"),
            1 => Just("high"),
            1 => Just("avg"),
            1 => Just("arg3"),
        ],
        proptest::sample::select(vec![">=", ">", "<=", "<", "="]),
        LOW..=HIGH,
    )
        .prop_map(|(slot, op, n)| format!("{slot}{op}{n}"))
        .boxed()
}

fn g_leaf() -> BoxedStrategy<G> {
    prop_oneof![
        4 => template_leaf(),
        3 => restriction_leaf(),
        4 => comparison_leaf(),
        1 => proptest::sample::select(vec!["true()", "false()"]).prop_map(str::to_string),
    ]
    .prop_map(G::Leaf)
    .boxed()
}

/// A template and a comparison on a slot it has — nine times in ten: the
/// tenth names a slot it may lack, which is an authoring error however the
/// group is parenthesised.
fn template_and_comparison() -> BoxedStrategy<(String, String)> {
    let fitting = proptest::sample::select(vec![
        (LIFE, "arg1"),
        (COLD, "arg1"),
        (SPIRIT, "arg1"),
        (ADDS, "arg1"),
        (ADDS, "arg2"),
        (ADDS, "low"),
        (ADDS, "high"),
        (ADDS, "avg"),
        (LEECH, "arg1"),
        (FIRE, "arg1"),
        (ALL_RES, "arg1"),
        (LIFE_COLD, "arg1"),
        (LIFE_COLD, "arg2"),
        (ADDS_SPELLS, "low"),
        (ADDS_SPELLS, "high"),
        (ARMOUR, "arg1"),
    ])
    .prop_map(|(template, slot)| (quoted(template), slot));
    let worded = (
        proptest::sample::select(vec![
            "template:life",
            "template:resistance",
            "template:cold",
            "template:nothing",
            "template~\"life|resistance\"",
        ]),
        Just("arg1"),
    )
        .prop_map(|(template, slot)| (template.to_string(), slot));
    let fitted = (
        prop_oneof![fitting, worded],
        proptest::sample::select(vec![">=", ">", "<=", "<", "="]),
        bound(),
    )
        .prop_map(|((template, slot), op, n)| (template, format!("{slot}{op}{n}")));
    prop_oneof![9 => fitted, 1 => (template_leaf(), comparison_leaf())].boxed()
}

/// A comparison nested beside a template, a source and a flag restriction,
/// in the shapes the audits broke (transformation 2).
fn shaped() -> BoxedStrategy<G> {
    (template_and_comparison(), restriction_leaf(), 0u8..9)
        .prop_map(|((t, c), r, shape)| {
            let (t, r, c) = (G::Leaf(t), G::Leaf(r), G::Leaf(c));
            let not = |g: G| G::Not(Box::new(g));
            match shape {
                0 => G::And(vec![t, c]),
                1 => G::And(vec![t, r, c]),
                2 => G::And(vec![t, G::And(vec![r, c])]),
                3 => G::And(vec![G::And(vec![t, r]), c]),
                4 => G::And(vec![t, not(not(c))]),
                5 => G::And(vec![G::Or(vec![t, G::Leaf("false()".into())]), c]),
                6 => G::And(vec![t, G::Or(vec![r, c])]),
                7 => G::And(vec![t, not(G::And(vec![r, c]))]),
                _ => G::And(vec![not(not(G::And(vec![t, r]))), c]),
            }
        })
        .boxed()
}

pub fn group() -> BoxedStrategy<G> {
    let free = g_leaf().prop_recursive(3, 12, 3, |inner| {
        prop_oneof![
            3 => proptest::collection::vec(inner.clone(), 2..4).prop_map(G::And),
            2 => proptest::collection::vec(inner.clone(), 2..4).prop_map(G::Or),
            1 => inner.clone().prop_map(|g| G::Not(Box::new(g))),
            1 => inner.prop_map(|g| G::Not(Box::new(G::Not(Box::new(g))))),
        ]
    });
    prop_oneof![3 => shaped(), 2 => free].boxed()
}

fn g_text(g: &G, top: bool, and: &str) -> String {
    let wrapped = |text: String| {
        if top { text } else { format!("({text})") }
    };
    match g {
        G::Leaf(text) => text.clone(),
        G::And(children) => wrapped(
            children
                .iter()
                .map(|c| g_text(c, false, and))
                .collect::<Vec<_>>()
                .join(and),
        ),
        G::Or(children) => wrapped(
            children
                .iter()
                .map(|c| g_text(c, false, and))
                .collect::<Vec<_>>()
                .join(" or "),
        ),
        G::Not(inner) => format!("-({})", g_text(inner, true, and)),
    }
}

/// Nested ands and ors flattened, a doubled not cancelled: the rewrites
/// invariant 7 says change no meaning, undone.
fn g_normal(g: &G) -> G {
    match g {
        G::Leaf(_) => g.clone(),
        G::And(children) => {
            let mut flat = Vec::new();
            for child in children.iter().map(g_normal) {
                match child {
                    G::And(inner) => flat.extend(inner),
                    other => flat.push(other),
                }
            }
            G::And(flat)
        }
        G::Or(children) => {
            let mut flat = Vec::new();
            for child in children.iter().map(g_normal) {
                match child {
                    G::Or(inner) => flat.extend(inner),
                    other => flat.push(other),
                }
            }
            G::Or(flat)
        }
        G::Not(inner) => match g_normal(inner) {
            G::Not(twice) => *twice,
            other => G::Not(Box::new(other)),
        },
    }
}

fn g_sorted(g: &G) -> G {
    let sorted = |children: &[G]| {
        let mut children: Vec<G> = children.iter().map(g_sorted).collect();
        children.sort_by_key(|c| g_text(c, false, " "));
        children
    };
    match g {
        G::Leaf(_) => g.clone(),
        G::And(children) => G::And(sorted(children)),
        G::Or(children) => G::Or(sorted(children)),
        G::Not(inner) => G::Not(Box::new(g_sorted(inner))),
    }
}

fn g_shuffled(g: &G, rng: &mut Lcg) -> G {
    let shuffled = |children: &[G], rng: &mut Lcg| {
        let mut children: Vec<G> = children.iter().map(|c| g_shuffled(c, rng)).collect();
        rng.shuffle(&mut children);
        children
    };
    match g {
        G::Leaf(_) => g.clone(),
        G::And(children) => G::And(shuffled(children, rng)),
        G::Or(children) => G::Or(shuffled(children, rng)),
        G::Not(inner) => G::Not(Box::new(g_shuffled(inner, rng))),
    }
}

// ---- the item's tree --------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum Q {
    /// A term that is no line's: `rarity=rare`.
    Plain(String),
    /// A spelling and the explicit form it lowers to or means
    /// (transformation 11): `"life"` and `text:life`.
    Alt(String, String, TermKind),
    Line(G),
    /// `linked(G)`: counts of colour and size that hold together on one
    /// link group (C101); the leaves are `link_leaf`'s.
    Linked(G),
    /// `sum(line(G).slot)` and its comparison.
    Sum(G, String, String),
    /// `sum(a, 2*b …)`, a sum of several values (C215), and its
    /// comparison.
    Several(Addends, String),
    /// `line(G).slot` and its comparison: lowers into the group.
    Proj(G, String, String),
    /// `undecided(line(G).slot)`, or of the sum when `true`.
    Open(G, String, bool),
    /// `undecided(pseudo.<name>)`: a computed value's probe.
    Probe(String),
    /// A named total's comparison, `pseudo.total_res>=6`: a sum over the
    /// item's lines (C94), so it moves as a sum does.
    Total(String),
    /// A term on the base defence percentile, a value a rule may leave
    /// open on an item with nothing unread (J33), and one that moves with
    /// the item's lines as no sum does; or on `site`, which the plan's
    /// rule may leave open so (C117), and which no line moves.
    Ruled(String),
    And(Vec<Q>),
    Or(Vec<Q>),
    Not(Box<Q>),
    Holds(Vec<Q>, String),
    Undecided(Box<Q>),
}

/// What kind of atomic term a leaf is, for a property that treats a line's
/// group apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TermKind {
    Plain,
    Group,
    Sum,
    Probe,
    /// The percentile's or `site`'s: open by rule on some item with
    /// nothing unread.
    Ruled,
}

fn slot_word() -> BoxedStrategy<String> {
    prop_oneof![
        24 => Just("arg1"),
        1 => Just("arg2"),
        1 => Just("low"),
        1 => Just("avg"),
    ]
    .prop_map(str::to_string)
    .boxed()
}

fn comparison() -> BoxedStrategy<String> {
    (
        proptest::sample::select(vec![">=", ">", "<=", "<", "="]),
        prop_oneof![
            3 => (LOW..=HIGH * 2).prop_map(|n| n.to_string()),
            1 => (LOW * 3..=HIGH * 6).prop_map(tenths),
        ],
    )
        .prop_map(|(op, n)| format!("{op}{n}"))
        .boxed()
}

fn plain() -> BoxedStrategy<Q> {
    prop_oneof![
        20 => proptest::sample::select(vec![
            "rarity=rare",
            "rarity:ma",
            "base:ring",
            "name:doom",
            "name:knott",
            "name~\"nothing\"",
            "name=\"Doom Knot\"",
            "ilvl>=80",
            "ilvl=1..79",
            "has:ilvl",
            "reqlevel<=30",
            "reqlevel=20..45",
            "has:reqlevel",
            "has:note",
            "has:name",
            "note:price",
            "is:corrupted",
            "is:shaper",
            "is:hunter",
            "is:split",
            "is:duplicated",
            "is:replica",
            "is:mutated",
            "\"life\"",
            "\"Level: 8\"",
            "text~\"^adds\"",
            "tab:routes",
            "true()",
            "false()",
            "has:priced",
            "-has:priced",
            "price.amount>=2",
            "price.amount=1..5",
            "price.amount<2",
            "price.currency=chaos",
            "price.currency:div",
            "price.lot>=2",
            "has:price.lot",
            "sockets>=2",
            "sockets=1..3",
            "has:sockets",
            "-has:links",
            "links>=2",
            "links=1",
            "sockets.red>=2",
            "sockets.blue=0",
            "sockets.white>=1",
            "sockets.green<=1",
            "sockets.abyssal>=1",
            "category=weapon",
            "category=\"accessory.ring\"",
            "category=accessory",
            "category=armour",
            "category:chest",
            "category:sword",
            "has:category",
            "-has:category",
            "class:ring",
            "class=\"Body Armours\"",
            "class:sword",
            "base:vest",
            "is:searing",
            "is:synthesised",
        ])
        .prop_map(|text| Q::Plain(text.to_string())),
        // an authoring error: never evaluated, and the same error however
        // the rest is written
        1 => proptest::sample::select(vec!["nosuch=1", "class:nosuch", "is:crafted", "ilvl:84"])
            .prop_map(|text| Q::Plain(text.to_string())),
        // what the item search shows: open by its rule on an item with
        // nothing unread
        1 => proptest::sample::select(SITE.to_vec()).prop_map(|text| Q::Ruled(text.to_string())),
    ]
    .boxed()
}

/// The terms on what the item search shows of an item (C117): a value
/// the plan's rule may leave open on an item with nothing unread.
pub const SITE: [&str; 4] = ["site=search", "site=none", "has:site", "-has:site"];

/// The price's names (`price.rs`), and what the item search shows of an
/// item, joined with it, as `undecided( … )` asks them.
pub const PRICE: [&str; 4] = ["priced", "price.amount", "price.currency", "site"];

/// The computed values (`pseudo.rs`): a total over the resistance lines,
/// a count and a least of the three totals those lines feed, and the two
/// derived fields over the properties, compared within the bounds of
/// `comparison()`; `has:` of a derived field and of a reading; and — one
/// time in fifteen — `has:` of a total, which asks its presence (C94).
/// And the ranged family's three totals of cold damage, a bare name being
/// its `avg`, and the base defence percentile, compared within the bounds
/// of `percent()`. `pseudo.edps` and `pseudo.cdps` are not drawn: each
/// reads one damage property by the path `pseudo.pdps` reads its own, and
/// the cross-checks read both on every generated item (a weapon's damage
/// adds up; the chaos part's probe is its sort status).
pub const PSEUDO: [&str; 9] = [
    "pseudo.total_res",
    "pseudo.count_ele_res",
    "pseudo.total_all_ele_res",
    "pseudo.dps",
    "pseudo.pdps",
    RANGED[0],
    RANGED[1],
    RANGED[2],
    PERCENTILE,
];

/// The ranged family's totals the generated lines feed (`totals.rs`,
/// C94): the plain and the spells' read what the item is, the attacks'
/// does not.
pub const RANGED: [&str; 3] = [
    "pseudo.adds_cold",
    "pseudo.adds_cold_to_attacks",
    "pseudo.adds_cold_to_spells",
];

/// How a ranged total is asked: bare, which is its `avg`, or by a slot
/// word.
pub const SLOTS: [&str; 4] = ["", ".low", ".high", ".avg"];

/// The base defence percentile (`pseudo.rs`, C101).
pub const PERCENTILE: &str = "pseudo.defence_pct";

/// The fields a base decides, as `undecided( … )` asks them.
pub const BASED: [&str; 2] = ["class", "category"];

/// A bound the percentile is compared with: the ends of its range, what
/// the generated displays give between them, and one past each end (J34).
fn percent() -> BoxedStrategy<String> {
    (
        proptest::sample::select(vec![">=", ">", "<=", "<", "="]),
        proptest::sample::select(vec![-1, 0, 1, 27, 50, 100, 138]),
    )
        .prop_map(|(op, n)| format!("{op}{n}"))
        .boxed()
}

fn pseudo_leaf() -> BoxedStrategy<Q> {
    prop_oneof![
        2 => comparison().prop_map(|cmp| Q::Total(format!("pseudo.total_res{cmp}"))),
        // a least moves as the totals it reads do, a count as no sum does
        2 => comparison().prop_map(|cmp| Q::Total(format!("pseudo.total_all_ele_res{cmp}"))),
        2 => comparison().prop_map(|cmp| Q::Plain(format!("pseudo.count_ele_res{cmp}"))),
        4 => (proptest::sample::select(vec!["pseudo.dps", "pseudo.pdps"]), comparison())
            .prop_map(|(value, cmp)| Q::Plain(format!("{value}{cmp}"))),
        2 => proptest::sample::select(vec!["has:pseudo.dps", "has:pseudo.pdps"])
            .prop_map(|text| Q::Plain(text.to_string())),
        2 => proptest::sample::select(vec!["has:pseudo.count_ele_res", "has:pseudo.total_all_ele_res"])
            .prop_map(|text| Q::Plain(text.to_string())),
        1 => Just(Q::Plain("has:pseudo.total_res".to_string())),
        // a ranged total, bare and by each slot word, and its presence
        4 => (
            proptest::sample::select(RANGED.to_vec()),
            proptest::sample::select(SLOTS.to_vec()),
            comparison(),
        )
            .prop_map(|(total, slot, cmp)| Q::Total(format!("{total}{slot}{cmp}"))),
        1 => proptest::sample::select(RANGED.to_vec())
            .prop_map(|total| Q::Total(format!("has:{total}"))),
        4 => percent().prop_map(|cmp| Q::Ruled(format!("{PERCENTILE}{cmp}"))),
        1 => Just(Q::Ruled(format!("has:{PERCENTILE}"))),
    ]
    .boxed()
}

/// A link group's leaves: a socket word's count or the group's size,
/// compared within the range a generated collection reaches, and the
/// constants.
fn link_leaf() -> BoxedStrategy<G> {
    let mut attrs = acquisition_search::sockets::words();
    attrs.push("size");
    prop_oneof![
        6 => (
            proptest::sample::select(attrs),
            proptest::sample::select(vec![">=", ">", "<=", "<", "="]),
            0i32..=4,
        )
            .prop_map(|(attr, op, n)| format!("{attr}{op}{n}")),
        1 => proptest::sample::select(vec!["true()", "false()"]).prop_map(str::to_string),
    ]
    .prop_map(G::Leaf)
    .boxed()
}

fn linked() -> BoxedStrategy<G> {
    link_leaf()
        .prop_recursive(2, 8, 3, |inner| {
            prop_oneof![
                3 => proptest::collection::vec(inner.clone(), 2..4).prop_map(G::And),
                2 => proptest::collection::vec(inner.clone(), 2..4).prop_map(G::Or),
                1 => inner.clone().prop_map(|g| G::Not(Box::new(g))),
                1 => inner.prop_map(|g| G::Not(Box::new(G::Not(Box::new(g))))),
            ]
        })
        .boxed()
}

fn alt() -> BoxedStrategy<Q> {
    let pairs: Vec<(String, String, TermKind)> = vec![
        ("\"life\"".into(), "text:life".into(), TermKind::Plain),
        ("RARITY=Rare".into(), "rarity=rare".into(), TermKind::Plain),
        (
            quoted(LIFE),
            format!("line({})", quoted(LIFE)),
            TermKind::Group,
        ),
        (
            "\"+# to maximum Life\">=5".into(),
            format!("line({} arg1>=5)", quoted(LIFE)),
            TermKind::Group,
        ),
        (
            format!("{}.avg>4", quoted(ADDS)),
            format!("line({} avg>4)", quoted(ADDS)),
            TermKind::Group,
        ),
        (
            format!("sum({})>=9", quoted(LIFE)),
            format!("sum(line({}).arg1)>=9", quoted(LIFE)),
            TermKind::Sum,
        ),
        (
            format!("-{}", quoted(COLD)),
            format!("-line({})", quoted(COLD)),
            TermKind::Group,
        ),
        // a computed value's name in any case (B1)
        (
            "pseudo.TOTAL_RES>=9".into(),
            "pseudo.total_res>=9".into(),
            TermKind::Sum,
        ),
        (
            "pseudo.PDPS>=9".into(),
            "pseudo.pdps>=9".into(),
            TermKind::Plain,
        ),
        // a field's name in any case (B1)
        (
            "SOCKETS.Red>=1".into(),
            "sockets.red>=1".into(),
            TermKind::Plain,
        ),
        ("has:PRICED".into(), "has:priced".into(), TermKind::Plain),
        (
            "PRICE.Currency=Chaos".into(),
            "price.currency=chaos".into(),
            TermKind::Plain,
        ),
        (
            "CATEGORY=Weapon".into(),
            "category=weapon".into(),
            TermKind::Plain,
        ),
        (
            "pseudo.ADDS_COLD.low>=3".into(),
            "pseudo.adds_cold.low>=3".into(),
            TermKind::Sum,
        ),
        (
            "pseudo.Defence_PCT>=50".into(),
            "pseudo.defence_pct>=50".into(),
            TermKind::Ruled,
        ),
    ];
    proptest::sample::select(pairs)
        .prop_map(|(spelled, explicit, kind)| Q::Alt(spelled, explicit, kind))
        .boxed()
}

/// A term of a sum of several values (C215), under its weight where one
/// is written: a line's sum, a field or a computed value by name, or a
/// sum of several one level down.
#[derive(Debug, Clone, PartialEq)]
pub enum Addend {
    Line(G, String),
    Named(&'static str),
    Sum(Addends),
}

pub type Addends = Vec<(Option<&'static str>, Addend)>;

/// The weights a sum's term takes: none of them leaves a product of the
/// generated numbers — tenths, their means, the totals' halves — more
/// decimals than the search holds, which would leave an item with nothing
/// unread open by the arithmetic.
const WEIGHTS: [&str; 3] = ["2", "-1", "0.5"];

/// The values a sum's term names: fields and computed values the
/// generated items have, lack or leave open, and none a rule leaves open
/// on an item with nothing unread.
const ADDED: [&str; 9] = [
    "ilvl",
    "stack",
    "sockets",
    "links",
    "price.amount",
    "pseudo.total_res",
    "pseudo.count_ele_res",
    "pseudo.dps",
    RANGED[0],
];

fn addends(term: BoxedStrategy<Addend>) -> BoxedStrategy<Addends> {
    let weight = prop_oneof![
        2 => Just(None),
        1 => proptest::sample::select(WEIGHTS.to_vec()).prop_map(Some),
    ];
    proptest::collection::vec((weight, term), 1..4)
        .prop_map(|mut terms| {
            // one term with no weight is that term: a lone one is weighed
            if let [(weight @ None, _)] = terms.as_mut_slice() {
                *weight = Some(WEIGHTS[0]);
            }
            terms
        })
        .boxed()
}

/// The terms of a sum of several values, one of which may be a sum of
/// several itself.
pub fn several() -> BoxedStrategy<Addends> {
    let leaf = || {
        prop_oneof![
            2 => (group(), slot_word()).prop_map(|(g, s)| Addend::Line(g, s)),
            1 => proptest::sample::select(ADDED.to_vec()).prop_map(Addend::Named),
        ]
        .boxed()
    };
    addends(
        prop_oneof![
            4 => leaf(),
            1 => addends(leaf()).prop_map(Addend::Sum),
        ]
        .boxed(),
    )
}

fn several_text(terms: &Addends, spelling: Spelling) -> String {
    let each: Vec<String> = terms
        .iter()
        .map(|(weight, term)| {
            let value = match term {
                Addend::Line(g, slot) => format!("{}.{slot}", line_text(g, spelling)),
                Addend::Named(name) => name.to_string(),
                Addend::Sum(inner) => several_text(inner, spelling),
            };
            match weight {
                Some(weight) => format!("{weight}*{value}"),
                None => value,
            }
        })
        .collect();
    format!("sum({})", each.join(", "))
}

/// The terms with each line's group rewritten by `f`.
fn addends_map(terms: &Addends, f: &mut dyn FnMut(&G) -> G) -> Addends {
    terms
        .iter()
        .map(|(weight, term)| {
            let term = match term {
                Addend::Line(g, slot) => Addend::Line(f(g), slot.clone()),
                Addend::Named(name) => Addend::Named(name),
                Addend::Sum(inner) => Addend::Sum(addends_map(inner, f)),
            };
            (*weight, term)
        })
        .collect()
}

fn q_leaf(probes: bool) -> BoxedStrategy<Q> {
    let open = if probes { 2 } else { 0 };
    prop_oneof![
        6 => group().prop_map(Q::Line),
        3 => (group(), slot_word(), comparison()).prop_map(|(g, s, c)| Q::Sum(g, s, c)),
        2 => (several(), comparison()).prop_map(|(t, c)| Q::Several(t, c)),
        2 => (group(), slot_word(), comparison()).prop_map(|(g, s, c)| Q::Proj(g, s, c)),
        open => (group(), slot_word(), any::<bool>()).prop_map(|(g, s, sum)| Q::Open(g, s, sum)),
        // one arm: past ten the macro refuses a weight of nothing
        open * 2 => prop_oneof![
            4 => proptest::sample::select(PSEUDO.to_vec()),
            2 => proptest::sample::select(PRICE.to_vec()),
            1 => proptest::sample::select(BASED.to_vec()),
        ]
        .prop_map(|value| Q::Probe(format!("undecided({value})"))),
        4 => plain(),
        5 => pseudo_leaf(),
        2 => alt(),
        2 => linked().prop_map(Q::Linked),
    ]
    .boxed()
}

/// A query. With `probes` off it holds no `undecided( … )`, which says
/// something of the evidence and not of the item, so that no completion is
/// owed the same answer.
pub fn query(probes: bool) -> BoxedStrategy<Q> {
    let undecided = if probes { 1 } else { 0 };
    q_leaf(probes)
        .prop_recursive(3, 10, 3, move |inner| {
            prop_oneof![
                3 => proptest::collection::vec(inner.clone(), 2..4).prop_map(Q::And),
                2 => proptest::collection::vec(inner.clone(), 2..4).prop_map(Q::Or),
                1 => inner.clone().prop_map(|q| Q::Not(Box::new(q))),
                1 => inner.clone().prop_map(|q| Q::Not(Box::new(Q::Not(Box::new(q))))),
                1 => (
                    proptest::collection::vec(inner.clone(), 2..4),
                    proptest::sample::select(vec![">=1", "=1", "<=1", "=1..2", ">=2"]),
                )
                    .prop_map(|(of, bound)| Q::Holds(of, bound.to_string())),
                undecided => inner.prop_map(|q| Q::Undecided(Box::new(q))),
            ]
        })
        .boxed()
}

/// What `--sort` takes, or nothing.
#[derive(Debug, Clone, PartialEq)]
pub enum Sort {
    None,
    Field(&'static str),
    Proj(G, String),
    Sum(G, String),
    Several(Addends),
}

pub fn sort() -> BoxedStrategy<Sort> {
    prop_oneof![
        3 => Just(Sort::None),
        1 => proptest::sample::select(vec!["ilvl", "stack", "reqlevel", "sockets", "links", "sockets.red", "price.amount", "price.lot"]).prop_map(Sort::Field),
        1 => proptest::sample::select(PSEUDO.to_vec()).prop_map(Sort::Field),
        // an order word, no value: drawn where a sort is, and never where a
        // value is, which refuses it
        1 => proptest::sample::select(
            acquisition_search::answer::ORDER_WORDS.iter().map(|word| word.word).collect::<Vec<_>>()
        ).prop_map(Sort::Field),
        2 => (group(), slot_word()).prop_map(|(g, s)| Sort::Proj(g, s)),
        2 => (group(), slot_word()).prop_map(|(g, s)| Sort::Sum(g, s)),
        1 => several().prop_map(Sort::Several),
    ]
    .boxed()
}

/// How a tree is spelled: the first writes every and as the word at the
/// item's level and as whitespace in a group, the second the other way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spelling {
    Authored,
    Explicit,
}

impl Spelling {
    fn item_and(self) -> &'static str {
        match self {
            Spelling::Authored => " and ",
            Spelling::Explicit => " ",
        }
    }

    fn group_and(self) -> &'static str {
        match self {
            Spelling::Authored => " ",
            Spelling::Explicit => " AND ",
        }
    }
}

fn line_text(g: &G, spelling: Spelling) -> String {
    format!("line({})", g_text(g, true, spelling.group_and()))
}

pub fn sort_text(sort: &Sort, spelling: Spelling) -> Option<String> {
    match sort {
        Sort::None => None,
        Sort::Field(name) => Some(name.to_string()),
        Sort::Proj(g, slot) => Some(format!("{}.{slot}", line_text(g, spelling))),
        Sort::Sum(g, slot) => Some(format!("sum({}.{slot})", line_text(g, spelling))),
        Sort::Several(terms) => Some(several_text(terms, spelling)),
    }
}

pub fn q_text(q: &Q, spelling: Spelling) -> String {
    text(q, true, spelling)
}

fn text(q: &Q, top: bool, spelling: Spelling) -> String {
    let wrapped = |text: String| {
        if top { text } else { format!("({text})") }
    };
    let each = |children: &[Q], joiner: &str| {
        children
            .iter()
            .map(|c| text(c, false, spelling))
            .collect::<Vec<_>>()
            .join(joiner)
    };
    match q {
        Q::Plain(term) | Q::Probe(term) | Q::Total(term) | Q::Ruled(term) => term.clone(),
        Q::Alt(spelled, explicit, _) => match spelling {
            Spelling::Authored => spelled.clone(),
            Spelling::Explicit => explicit.clone(),
        },
        Q::Line(g) => line_text(g, spelling),
        Q::Linked(g) => format!("linked({})", g_text(g, true, spelling.group_and())),
        Q::Sum(g, slot, cmp) => format!("sum({}.{slot}){cmp}", line_text(g, spelling)),
        Q::Several(terms, cmp) => format!("{}{cmp}", several_text(terms, spelling)),
        Q::Proj(g, slot, cmp) => match spelling {
            Spelling::Authored => format!("{}.{slot}{cmp}", line_text(g, spelling)),
            // what the projection lowers to: the comparison inside the group
            Spelling::Explicit => line_text(
                &G::And(vec![g.clone(), G::Leaf(format!("{slot}{cmp}"))]),
                spelling,
            ),
        },
        Q::Open(g, slot, false) => format!("undecided({}.{slot})", line_text(g, spelling)),
        Q::Open(g, slot, true) => format!("undecided(sum({}.{slot}))", line_text(g, spelling)),
        Q::And(children) => wrapped(each(children, spelling.item_and())),
        Q::Or(children) => wrapped(each(children, " or ")),
        Q::Not(inner) => format!("-({})", text(inner, true, spelling)),
        Q::Holds(of, bound) => format!("holds({}){bound}", each(of, ", ")),
        Q::Undecided(inner) => format!("undecided({})", text(inner, true, spelling)),
    }
}

/// The tree with every rewrite that changes no meaning undone, at both
/// levels: nested ands and ors flattened, a doubled not cancelled.
pub fn normal(q: &Q) -> Q {
    match q {
        Q::Plain(_) | Q::Probe(_) | Q::Total(_) | Q::Ruled(_) | Q::Alt(..) => q.clone(),
        Q::Line(g) => Q::Line(g_normal(g)),
        Q::Linked(g) => Q::Linked(g_normal(g)),
        Q::Sum(g, slot, cmp) => Q::Sum(g_normal(g), slot.clone(), cmp.clone()),
        Q::Several(terms, cmp) => Q::Several(addends_map(terms, &mut g_normal), cmp.clone()),
        Q::Proj(g, slot, cmp) => Q::Proj(g_normal(g), slot.clone(), cmp.clone()),
        Q::Open(g, slot, sum) => Q::Open(g_normal(g), slot.clone(), *sum),
        Q::And(children) => {
            let mut flat = Vec::new();
            for child in children.iter().map(normal) {
                match child {
                    Q::And(inner) => flat.extend(inner),
                    other => flat.push(other),
                }
            }
            Q::And(flat)
        }
        Q::Or(children) => {
            let mut flat = Vec::new();
            for child in children.iter().map(normal) {
                match child {
                    Q::Or(inner) => flat.extend(inner),
                    other => flat.push(other),
                }
            }
            Q::Or(flat)
        }
        Q::Not(inner) => match normal(inner) {
            Q::Not(twice) => *twice,
            other => Q::Not(Box::new(other)),
        },
        Q::Holds(of, bound) => Q::Holds(of.iter().map(normal).collect(), bound.clone()),
        Q::Undecided(inner) => Q::Undecided(Box::new(normal(inner))),
    }
}

pub fn sort_normal(sort: &Sort) -> Sort {
    match sort {
        Sort::Proj(g, slot) => Sort::Proj(g_normal(g), slot.clone()),
        Sort::Sum(g, slot) => Sort::Sum(g_normal(g), slot.clone()),
        Sort::Several(terms) => Sort::Several(addends_map(terms, &mut g_normal)),
        other => other.clone(),
    }
}

/// The members of every and, or and `holds` in another order, at both
/// levels (transformation 4).
pub fn shuffled(q: &Q, seed: u64) -> Q {
    fn walk(q: &Q, rng: &mut Lcg) -> Q {
        let each = |children: &[Q], rng: &mut Lcg| {
            let mut children: Vec<Q> = children.iter().map(|c| walk(c, rng)).collect();
            rng.shuffle(&mut children);
            children
        };
        match q {
            Q::Plain(_) | Q::Probe(_) | Q::Total(_) | Q::Ruled(_) | Q::Alt(..) => q.clone(),
            Q::Line(g) => Q::Line(g_shuffled(g, rng)),
            Q::Linked(g) => Q::Linked(g_shuffled(g, rng)),
            Q::Sum(g, slot, cmp) => Q::Sum(g_shuffled(g, rng), slot.clone(), cmp.clone()),
            Q::Several(terms, cmp) => {
                Q::Several(addends_map(terms, &mut |g| g_shuffled(g, rng)), cmp.clone())
            }
            Q::Proj(g, slot, cmp) => Q::Proj(g_shuffled(g, rng), slot.clone(), cmp.clone()),
            Q::Open(g, slot, sum) => Q::Open(g_shuffled(g, rng), slot.clone(), *sum),
            Q::And(children) => Q::And(each(children, rng)),
            Q::Or(children) => Q::Or(each(children, rng)),
            Q::Not(inner) => Q::Not(Box::new(walk(inner, rng))),
            Q::Holds(of, bound) => Q::Holds(each(of, rng), bound.clone()),
            Q::Undecided(inner) => Q::Undecided(Box::new(walk(inner, rng))),
        }
    }
    walk(q, &mut Lcg(seed | 1))
}

pub fn sort_shuffled(sort: &Sort, seed: u64) -> Sort {
    let mut rng = Lcg(seed.rotate_left(17) | 1);
    match sort {
        Sort::Proj(g, slot) => Sort::Proj(g_shuffled(g, &mut rng), slot.clone()),
        Sort::Sum(g, slot) => Sort::Sum(g_shuffled(g, &mut rng), slot.clone()),
        Sort::Several(terms) => Sort::Several(addends_map(terms, &mut |g| g_shuffled(g, &mut rng))),
        other => other.clone(),
    }
}

/// An alternative that holds on no generated occurrence, beside every
/// line's group: `false()`, or a quoted template — a row of a mod of
/// several rows among them — from a source no generated line has. The
/// rewrite changes no match, and no number a comparison of the group
/// reads. A quoted template holds on an item that has its line, so the
/// padded query is another question, which agrees with the first only
/// on generated items. What it may change is what is said of the
/// group's own syntax — the slot check, the together bound, what its
/// templates resolved to, the values the query compares and so the
/// order it gives where no sort is named — so its answers are compared
/// by [`said`], in the corpus's order where no sort is named.
pub fn padded(q: &Q, seed: u64) -> Q {
    fn walk(q: &Q, rng: &mut Lcg) -> Q {
        let each = |children: &[Q], rng: &mut Lcg| -> Vec<Q> {
            children.iter().map(|c| walk(c, rng)).collect()
        };
        match q {
            Q::Plain(_) | Q::Probe(_) | Q::Total(_) | Q::Ruled(_) | Q::Alt(..) | Q::Linked(_) => {
                q.clone()
            }
            Q::Line(g) => Q::Line(g_padded(g, rng)),
            Q::Sum(g, slot, cmp) => Q::Sum(g_padded(g, rng), slot.clone(), cmp.clone()),
            Q::Several(terms, cmp) => {
                Q::Several(addends_map(terms, &mut |g| g_padded(g, rng)), cmp.clone())
            }
            Q::Proj(g, slot, cmp) => Q::Proj(g_padded(g, rng), slot.clone(), cmp.clone()),
            Q::Open(g, slot, sum) => Q::Open(g_padded(g, rng), slot.clone(), *sum),
            Q::And(children) => Q::And(each(children, rng)),
            Q::Or(children) => Q::Or(each(children, rng)),
            Q::Not(inner) => Q::Not(Box::new(walk(inner, rng))),
            Q::Holds(of, bound) => Q::Holds(each(of, rng), bound.clone()),
            Q::Undecided(inner) => Q::Undecided(Box::new(walk(inner, rng))),
        }
    }
    walk(q, &mut Lcg(seed.rotate_left(29) | 1))
}

pub fn sort_padded(sort: &Sort, seed: u64) -> Sort {
    let mut rng = Lcg(seed.rotate_left(41) | 1);
    match sort {
        Sort::Proj(g, slot) => Sort::Proj(g_padded(g, &mut rng), slot.clone()),
        Sort::Sum(g, slot) => Sort::Sum(g_padded(g, &mut rng), slot.clone()),
        Sort::Several(terms) => Sort::Several(addends_map(terms, &mut |g| g_padded(g, &mut rng))),
        other => other.clone(),
    }
}

fn g_padded(g: &G, rng: &mut Lcg) -> G {
    const NAMED: [&str; 5] = [LIFE, COLD, ADDS, ALL_RES, LIFE_COLD];
    let beside = match rng.next() % 3 {
        0 => G::Leaf("false()".to_string()),
        pick => {
            let template = NAMED[(rng.next() % NAMED.len() as u64) as usize];
            let named = G::And(vec![
                G::Leaf(quoted(template)),
                G::Leaf("source=scourge".to_string()),
            ]);
            if pick == 1 {
                return G::Or(vec![named, g.clone()]);
            }
            named
        }
    };
    G::Or(vec![g.clone(), beside])
}

/// What an answer says of who matched and of what each term counted,
/// every count followed to its members, and what every row sorts by:
/// what stays when a group is written another way that changes what is
/// said of its syntax, or when what a row shows is another text.
pub fn said(corpus: &Corpus, scope: &Ids, request: &Value) -> Result<Value, String> {
    let a = run(corpus, request).map_err(|e| format!("refused: {request}: {e}"))?;
    said_of(corpus, scope, &a, true)
}

/// [`said`] of an answer in hand; `together` with the together counts,
/// which a rewrite of a group's conjuncts may take away.
pub fn said_of(corpus: &Corpus, scope: &Ids, a: &Value, together: bool) -> Result<Value, String> {
    let mut cache = HashMap::new();
    let mut terms = Vec::new();
    for term in a["terms"].as_array().ok_or("no terms block")? {
        let mut counted: std::collections::BTreeMap<&str, Ids> = Default::default();
        for kind in ["matched", "failed", "lacked", "undecided"] {
            counted.insert(kind, members(corpus, &term[kind], scope, &mut cache)?);
        }
        if together && term.get("together").is_some_and(|t| !t.is_null()) {
            counted.insert(
                "together",
                members(corpus, &term["together"], scope, &mut cache)?,
            );
        }
        terms.push(json!(counted));
    }
    let rows: Vec<Value> = a["rows"]
        .as_array()
        .ok_or("no rows")?
        .iter()
        .map(|row| {
            json!({
                "id": row["id"],
                "sort": {
                    "value": sort_of(a, row)["value"],
                    "status": sort_of(a, row)["status"],
                },
            })
        })
        .collect();
    Ok(json!({
        "matched": a["total"]["matched"],
        "undecided": a["total"]["undecided"]["count"],
        "terms": terms,
        "rows": rows,
    }))
}

/// The tree in one spelling whatever rewrite or order it was written in:
/// what two trees that mean the same have in common.
fn sorted(q: &Q) -> Q {
    let each = |children: &[Q]| {
        let mut children: Vec<Q> = children.iter().map(sorted).collect();
        children.sort_by_key(|c| text(c, false, Spelling::Explicit));
        children
    };
    match q {
        Q::Plain(_) | Q::Probe(_) | Q::Total(_) | Q::Ruled(_) | Q::Alt(..) => q.clone(),
        Q::Line(g) => Q::Line(g_sorted(g)),
        Q::Linked(g) => Q::Linked(g_sorted(g)),
        Q::Sum(g, slot, cmp) => Q::Sum(g_sorted(g), slot.clone(), cmp.clone()),
        Q::Several(terms, cmp) => Q::Several(addends_map(terms, &mut g_sorted), cmp.clone()),
        // a projection's comparison is one more conjunct of its group
        Q::Proj(g, slot, cmp) => Q::Line(g_sorted(&g_normal(&G::And(vec![
            g.clone(),
            G::Leaf(format!("{slot}{cmp}")),
        ])))),
        Q::Open(g, slot, sum) => Q::Open(g_sorted(g), slot.clone(), *sum),
        Q::And(children) => Q::And(each(children)),
        Q::Or(children) => Q::Or(each(children)),
        Q::Not(inner) => Q::Not(Box::new(sorted(inner))),
        Q::Holds(of, bound) => Q::Holds(each(of), bound.clone()),
        Q::Undecided(inner) => Q::Undecided(Box::new(sorted(inner))),
    }
}

fn key(q: &Q) -> String {
    text(&sorted(&normal(q)), true, Spelling::Explicit)
}

/// The atomic terms of a tree in the order an answer's terms block lists
/// them — what `undecided( … )` asks about before the probe itself — each
/// with a key that no rewrite and no reordering changes.
pub fn terms(q: &Q) -> Vec<(String, TermKind)> {
    fn walk(q: &Q, out: &mut Vec<(String, TermKind)>) {
        match q {
            Q::Plain(_) => out.push((key(q), TermKind::Plain)),
            Q::Alt(_, _, kind) => out.push((key(q), *kind)),
            Q::Line(_) | Q::Linked(_) | Q::Proj(..) => out.push((key(q), TermKind::Group)),
            Q::Sum(..) | Q::Several(..) | Q::Total(_) => out.push((key(q), TermKind::Sum)),
            Q::Open(..) | Q::Probe(_) => out.push((key(q), TermKind::Probe)),
            Q::Ruled(_) => out.push((key(q), TermKind::Ruled)),
            Q::And(children) | Q::Or(children) | Q::Holds(children, _) => {
                children.iter().for_each(|c| walk(c, out));
            }
            Q::Not(inner) => walk(inner, out),
            Q::Undecided(inner) => {
                walk(inner, out);
                out.push((key(q), TermKind::Probe));
            }
        }
    }
    let mut out = Vec::new();
    walk(q, &mut out);
    out
}

/// How many cases a generated property runs: `local` in a gate run on
/// a session's machine and on the Windows gate, `full` where
/// `ACQ_CASES=full` is set, which the Linux gate's workflow sets. The
/// cases are fresh on every run (see [`config`]), so the local count is
/// a share of the full one drawn each time and never the same few cases.
/// `PROPTEST_CASES=N` is proptest's own and replaces either, in every
/// property of the workspace, for a long run by hand.
pub fn cases(local: u32, full: u32) -> u32 {
    match std::env::var("ACQ_CASES").as_deref() {
        Ok("full") => full,
        _ => local,
    }
}

/// The config of a generated property: its count ([`cases`]), no
/// regression file, and a seed that is new on every run and printed —
/// libtest shows it with a failure, and `PROPTEST_RNG_SEED=<seed>` (with
/// `ACQ_CASES` as it was, and the one test named, since the variable
/// seeds every property alike) draws the same cases again, so a fault
/// met one run in several is a case that can be asked for and never a
/// flake.
pub fn config(local: u32, full: u32) -> ProptestConfig {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    // proptest's own reading of its environment, the one the `proptest!`
    // macro applies again: `PROPTEST_CASES` replaces the count and
    // `PROPTEST_RNG_SEED` the fresh seed, so what is printed is what runs.
    let config = proptest::test_runner::contextualize_config(ProptestConfig {
        cases: cases(local, full),
        failure_persistence: None,
        rng_seed: proptest::test_runner::RngSeed::Fixed(
            nanos ^ (u64::from(std::process::id()) << 32),
        ),
        ..ProptestConfig::default()
    });
    let (cases, seed) = (config.cases, config.rng_seed);
    eprintln!("{cases} cases from seed {seed}: PROPTEST_RNG_SEED={seed} draws them again");
    config
}

/// A generator's own small source of choices, seeded by proptest: a
/// shuffle needs no more, and a seed shrinks with its case.
pub struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = (self.next() % (i as u64 + 1)) as usize;
            items.swap(i, j);
        }
    }
}

// ---- bodies with holes ------------------------------------------------------------------------

/// How a completion fills the unread flags of a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coins {
    No,
    Yes,
    Tossed(u64),
}

/// Yes, no, or something the deriver cannot read as either.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tri {
    Yes,
    No,
    Hole,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Flags {
    /// `flags` is no object: every flag of the line is unknown.
    Hole,
    Each {
        crafted: Tri,
        fractured: Tri,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct LineM {
    /// Which line; [`KINDS`] of them, the last two a mod of several rows.
    pub kind: u8,
    pub n: i32,
    /// The number is written with more decimals than the search reads: an
    /// unread slot, which a completion fills with a number. Never on a
    /// ranged line, whose second number is read and must stay as it is.
    /// On a mod of several rows it is the first number, its other row's
    /// read.
    pub unread_number: bool,
    pub flags: Flags,
    /// One row of the mod, written as a line of its own
    /// ([`Body::rows_apart`]); `None` for the mod as GGG gives it.
    pub row: Option<u8>,
    /// The second row's number of a mod of two, where a completion gave
    /// the first another: what was read stays as it was. `None` is nine
    /// less the first, so the two are seldom near.
    pub second: Option<i32>,
}

/// How many kinds of line there are.
pub const KINDS: u8 = 16;

/// The kinds whose number is never written unread: the ranged lines,
/// whose second number is read and must stay, and the lines with none.
fn numbered(kind: u8) -> bool {
    !matches!(kind, 2 | 3 | 11 | 15)
}

impl LineM {
    /// The rows the line displays, each with its numbers: one, but for a
    /// mod of several rows.
    fn rows(&self) -> Vec<String> {
        // five decimals: one more than the search reads
        let n = |n: i32, unread: bool| {
            if unread {
                format!("{n:+}.12345")
            } else {
                format!("{n:+}")
            }
        };
        let first = n(self.n, self.unread_number);
        match self.kind {
            0 => vec![format!("{first} to maximum Life")],
            1 => vec![format!("{first}% to Cold Resistance")],
            2 => vec![format!(
                "Adds {} to {} Cold Damage",
                self.n.abs(),
                self.n.abs() + 7
            )],
            3 => vec![FROZEN.to_string()],
            4 => vec![format!("{first} to Spirit")],
            5 if self.unread_number => {
                vec![format!("{}2345% of Damage Leeched as Life", tenths(self.n))]
            }
            5 => vec![format!("{}% of Damage Leeched as Life", tenths(self.n))],
            // GGG has spelled some lines two ways
            6 => vec![format!("{first} to maximum life")],
            7 => vec![format!("{first}% to Fire Resistance")],
            8 => vec![format!("{first}% to all Elemental Resistances")],
            // Thread of Hope's, its resistance the second of three rows
            9 => vec![
                "Passive Skills in Radius can be Allocated without being connected to your tree"
                    .to_string(),
                format!("{first}% to all Elemental Resistances"),
                PASSAGE.to_string(),
            ],
            // two rows, each with a number: the second row's first number
            // is the mod's second
            10 => vec![
                format!("{first} to maximum Life"),
                format!(
                    "{}% to Cold Resistance",
                    n(self.second.unwrap_or(9 - self.n), false)
                ),
            ],
            // the spells' own ranged line
            11 => vec![format!(
                "Adds {} to {} Cold Damage to Spells",
                self.n.abs(),
                self.n.abs() + 5
            )],
            // the defence table's lines: two twin texts, one that adds
            // and one that increases, a text only a local stat displays,
            // and the enchant
            12 => vec![format!("{first} to Armour")],
            13 => vec![format!("{first}% increased Armour")],
            14 => vec![format!("{first}% increased Armour and Energy Shield")],
            _ => vec!["Quality does not increase Defences".to_string()],
        }
    }

    /// The description as GGG gives it: the rows of a mod in one string,
    /// or the one row a line written apart is.
    fn description(&self) -> String {
        let rows = self.rows();
        match self.row {
            Some(row) => rows[usize::from(row) % rows.len()].clone(),
            None => rows.join("\n"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Elem {
    Line(LineM),
    /// An element that is no line: the array may hold one more, or not.
    Junk,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Lines {
    Absent,
    /// The array is no array.
    Hole,
    Of(Vec<Elem>),
}

/// The properties a derived field reads (`pseudo.rs`, C101), and one it
/// does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropName {
    Aps,
    Physical,
    Elemental,
    Chaos,
    Quality,
    /// Two of the four defences the percentile reads.
    Armour,
    EnergyShield,
}

impl PropName {
    const ALL: [PropName; 7] = [
        PropName::Aps,
        PropName::Physical,
        PropName::Elemental,
        PropName::Chaos,
        PropName::Quality,
        PropName::Armour,
        PropName::EnergyShield,
    ];

    pub fn shown(self) -> &'static str {
        match self {
            PropName::Aps => "Attacks per Second",
            PropName::Physical => "Physical Damage",
            PropName::Elemental => "Elemental Damage",
            PropName::Chaos => "Chaos Damage",
            PropName::Quality => "Quality",
            PropName::Armour => "Armour",
            PropName::EnergyShield => "Energy Shield",
        }
    }

    /// The values a completion may give the property: the ends of a
    /// small range and what the dice pick between them.
    fn readable(self) -> &'static [&'static str] {
        match self {
            PropName::Aps => &["0.5", "1", "1.25", "1.4", "2"],
            PropName::Physical => &["0-0", "1", "5-9", "10-17", "12-19"],
            PropName::Elemental => &["0-0", "2-4", "5-9", "10-17", "12-19"],
            PropName::Chaos => &["0-0", "1-3", "3", "8-11", "12-19"],
            PropName::Quality => &["+0%", "+20%"],
            // the ends of each body armour's range, between them, past them
            PropName::Armour => &["19", "23", "27", "30", "45"],
            PropName::EnergyShield => &["9", "11", "13", "20"],
        }
    }
}

/// One element of the `properties` array.
#[derive(Debug, Clone, PartialEq)]
pub enum Prop {
    /// A property as displayed: its name and its values, one or several.
    Read(PropName, Vec<String>),
    /// Its values are no array: unread, the name kept (`Unread::name`).
    Malformed(PropName),
    /// A value the fields cannot read as a number: `fast`, `1e34`,
    /// nothing. The element reads; the field is undecided by it.
    Unreadable(PropName, &'static str),
    /// An element that is no property: may be any property.
    Nameless,
}

impl Prop {
    fn name(&self) -> Option<PropName> {
        match self {
            Prop::Read(name, _) | Prop::Malformed(name) | Prop::Unreadable(name, _) => Some(*name),
            Prop::Nameless => None,
        }
    }

    fn has_hole(&self) -> bool {
        !matches!(self, Prop::Read(..))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Props {
    Absent,
    /// The array is no array.
    Hole,
    Of(Vec<Prop>),
}

/// One element of `sockets` (C101).
#[derive(Debug, Clone, PartialEq)]
pub enum Sock {
    /// A socket as GGG gives it: its colour letter and its group.
    Of(&'static str, u8),
    /// A socket whose colour could not be read: an `attr` and no `sColour`.
    Blind(u8),
    /// A socket whose group could not be read.
    Loose(&'static str),
    /// An element that is no socket: may be one, or nothing.
    Junk,
}

impl Sock {
    fn has_hole(&self) -> bool {
        !matches!(self, Sock::Of(..))
    }
}

/// The letters a generated socket takes: every socket word's, in the
/// table's order.
static LETTERS: std::sync::LazyLock<Vec<&'static str>> = std::sync::LazyLock::new(|| {
    acquisition_search::sockets::SOCKET_WORDS
        .iter()
        .map(|s| s.letter)
        .collect()
});

#[derive(Debug, Clone, PartialEq)]
pub enum Socks {
    Absent,
    /// The array is no array.
    Hole,
    Of(Vec<Sock>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Known<T> {
    Absent,
    Is(T),
    Hole,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub explicit: Lines,
    pub implicit: Lines,
    pub hybrid: Lines,
    pub corrupted: Tri,
    /// `influences` is no object: both of its flags are unknown.
    pub influences_hole: bool,
    pub shaper: Tri,
    pub hunter: Tri,
    pub ilvl: Known<i64>,
    /// The `Level` requirement; its hole is a `Level` row with no value.
    pub reqlevel: Known<i64>,
    pub name: Known<&'static str>,
    pub note: Known<&'static str>,
    /// The `properties` array the derived fields read.
    pub props: Props,
    /// The socket collection.
    pub socks: Socks,
    /// The item's `baseType`, one of [`BASES`]; `None` is one that is no
    /// string, which leaves the class and the category open.
    pub base: Option<&'static str>,
    /// The two arrays no total reads (J29), a crucible node's lines and
    /// a flask's own, which a line's term and the percentile read.
    pub crucible: Lines,
    pub utility: Lines,
    /// The marks that say whose an implicit twin text is (J8).
    pub searing: Tri,
    pub synthesised: Tri,
}

fn tri(holes: bool) -> BoxedStrategy<Tri> {
    let hole = if holes { 2 } else { 0 };
    prop_oneof![3 => Just(Tri::No), 2 => Just(Tri::Yes), hole => Just(Tri::Hole)].boxed()
}

pub fn line(holes: bool) -> BoxedStrategy<LineM> {
    let hole = if holes { 1 } else { 0 };
    let flags = prop_oneof![
        5 => (tri(holes), tri(holes)).prop_map(|(crafted, fractured)| Flags::Each { crafted, fractured }),
        hole => Just(Flags::Hole),
    ];
    (
        0u8..KINDS,
        LOW..=HIGH,
        proptest::bool::weighted(if holes { 0.15 } else { 0.0 }),
        flags,
    )
        .prop_map(|(kind, n, unread, flags)| LineM {
            kind,
            n,
            unread_number: unread && numbered(kind),
            flags,
            row: None,
            second: None,
        })
        .boxed()
}

/// A readable property of the name: one value, or two for the elemental
/// damage, which the game may display as several ranges.
fn prop_read(name: PropName) -> BoxedStrategy<Prop> {
    let values = proptest::sample::select(name.readable().to_vec()).prop_map(str::to_string);
    let several = if name == PropName::Elemental { 1 } else { 0 };
    prop_oneof![
        3 => values.clone().prop_map(|v| vec![v]),
        several => (values.clone(), values).prop_map(|(a, b)| vec![a, b]),
    ]
    .prop_map(move |values| Prop::Read(name, values))
    .boxed()
}

fn prop(name: PropName, holes: bool) -> BoxedStrategy<Prop> {
    let hole = if holes { 1 } else { 0 };
    prop_oneof![
        6 => prop_read(name),
        hole => Just(Prop::Malformed(name)),
        hole => proptest::sample::select(vec!["fast", "1e34", ""])
            .prop_map(move |v| Prop::Unreadable(name, v)),
    ]
    .boxed()
}

fn sock(holes: bool) -> BoxedStrategy<Sock> {
    let hole = if holes { 1 } else { 0 };
    let letter = proptest::sample::select(LETTERS.clone());
    prop_oneof![
        8 => (letter.clone(), 0u8..3).prop_map(|(c, g)| Sock::Of(c, g)),
        hole => (0u8..3).prop_map(Sock::Blind),
        hole => letter.prop_map(Sock::Loose),
        hole => Just(Sock::Junk),
    ]
    .boxed()
}

/// The socket collection: none, GGG's `[]`, up to six sockets in up to
/// three groups; with `holes`, a socket whose colour or group cannot be
/// read, an element that is no socket, or no array at all.
fn socks(holes: bool) -> BoxedStrategy<Socks> {
    let hole = if holes { 1 } else { 0 };
    prop_oneof![
        3 => Just(Socks::Absent),
        hole => Just(Socks::Hole),
        5 => proptest::collection::vec(sock(holes), 0..7).prop_map(Socks::Of),
    ]
    .boxed()
}

/// The `properties` array: some of the seven names, each once, in any
/// order; with `holes`, an element that is no property among them, or
/// no array at all.
fn props(holes: bool) -> BoxedStrategy<Props> {
    let hole = if holes { 1 } else { 0 };
    let elems = proptest::sample::subsequence(PropName::ALL.to_vec(), 0..=PropName::ALL.len())
        .prop_flat_map(move |names| {
            names
                .into_iter()
                .map(|n| prop(n, holes))
                .collect::<Vec<_>>()
        })
        .prop_shuffle();
    let nameless = if holes {
        proptest::option::weighted(0.15, 0usize..8).boxed()
    } else {
        Just(None).boxed()
    };
    prop_oneof![
        3 => Just(Props::Absent),
        hole => Just(Props::Hole),
        5 => (elems, nameless).prop_map(|(mut elems, nameless)| {
            if let Some(at) = nameless {
                elems.insert(at.min(elems.len()), Prop::Nameless);
            }
            Props::Of(elems)
        }),
    ]
    .boxed()
}

fn lines(holes: bool) -> BoxedStrategy<Lines> {
    let hole = if holes { 1 } else { 0 };
    let elem = prop_oneof![
        8 => line(holes).prop_map(Elem::Line),
        hole => Just(Elem::Junk),
    ];
    prop_oneof![
        1 => Just(Lines::Absent),
        hole => Just(Lines::Hole),
        5 => proptest::collection::vec(elem, 0..4).prop_map(Lines::Of),
    ]
    .boxed()
}

fn known<T: Clone + std::fmt::Debug + 'static>(
    values: Vec<T>,
    holes: bool,
) -> BoxedStrategy<Known<T>> {
    let hole = if holes { 1 } else { 0 };
    prop_oneof![
        2 => Just(Known::Absent),
        4 => proptest::sample::select(values).prop_map(Known::Is),
        hole => Just(Known::Hole),
    ]
    .boxed()
}

/// An item's body. With `holes` it may carry what cannot be read; without,
/// every part of it is readable, which is what a completion is made from.
pub fn body(holes: bool) -> BoxedStrategy<Body> {
    if holes {
        return prop_oneof![1 => some_body(false), 2 => some_body(true)].boxed();
    }
    some_body(false)
}

/// An item's base: one of [`BASES`], a body armour four times in nine;
/// with `holes`, one that is no string.
fn base(holes: bool) -> BoxedStrategy<Option<&'static str>> {
    let hole = if holes { 1 } else { 0 };
    prop_oneof![
        3 => Just(Some(BASES[0])),
        2 => Just(Some(BASES[1])),
        3 => Just(Some(BASES[2])),
        1 => Just(Some(BASES[3])),
        hole => Just(None),
    ]
    .boxed()
}

/// A body as the dice give it, or — one time in five — one the
/// percentile has something to say of: a body armour displaying its
/// armour, with a twin text among its implicit lines, whose side the
/// marks decide (J8). The dice alone seldom put the three together.
fn some_body(holes: bool) -> BoxedStrategy<Body> {
    let defended = (any_body(holes), line(holes), any::<bool>(), 0usize..5).prop_map(
        |(mut body, mut twin, increases, shown)| {
            body.base = Some(BASES[2]);
            twin.kind = if increases { 13 } else { 12 };
            match &mut body.implicit {
                Lines::Of(elems) => elems.insert(0, Elem::Line(twin)),
                other => *other = Lines::Of(vec![Elem::Line(twin)]),
            }
            let armour = Prop::Read(
                PropName::Armour,
                vec![PropName::Armour.readable()[shown].to_string()],
            );
            match &mut body.props {
                Props::Of(elems) => {
                    elems.retain(|p| p.name() != Some(PropName::Armour));
                    elems.push(armour);
                }
                other => *other = Props::Of(vec![armour]),
            }
            body
        },
    );
    prop_oneof![4 => any_body(holes), 1 => defended].boxed()
}

fn any_body(holes: bool) -> BoxedStrategy<Body> {
    let seldom = |holes: bool| prop_oneof![4 => Just(Lines::Absent), 1 => lines(holes)];
    let hybrid = seldom(holes);
    (
        (lines(holes), lines(holes), hybrid),
        (
            base(holes),
            seldom(holes),
            seldom(holes),
            tri(holes),
            tri(holes),
        ),
        (
            tri(holes),
            proptest::bool::weighted(if holes { 0.1 } else { 0.0 }),
            tri(holes),
            tri(holes),
        ),
        known(vec![0, 1, 79, 80, 84], holes),
        known(vec![1, 20, 30, 45], holes),
        known(vec!["Doom Knot", "Life Ring"], holes),
        known(
            vec![
                "~price 1 chaos",
                "~price 5 chaos",
                "~b/o 2/3 divine",
                "~skip",
                "keep",
            ],
            holes,
        ),
        props(holes),
        socks(holes),
    )
        .prop_map(
            |(
                (explicit, implicit, hybrid),
                (base, crucible, utility, searing, synthesised),
                (corrupted, influences_hole, shaper, hunter),
                ilvl,
                reqlevel,
                name,
                note,
                props,
                socks,
            )| Body {
                explicit,
                implicit,
                hybrid,
                corrupted,
                influences_hole,
                shaper,
                hunter,
                ilvl,
                reqlevel,
                name,
                note,
                props,
                socks,
                base,
                crucible,
                utility,
                searing,
                synthesised,
            },
        )
        .boxed()
}

/// A body with something unread in it, whatever the dice gave.
pub fn holed() -> BoxedStrategy<Body> {
    (some_body(true), 0u8..10)
        .prop_map(|(mut body, which)| {
            if !body.has_holes() {
                match which {
                    0 => body.implicit = Lines::Hole,
                    1 => body.explicit = Lines::Hole,
                    2 => body.corrupted = Tri::Hole,
                    3 => body.reqlevel = Known::Hole,
                    4 => body.props = Props::Hole,
                    5 => body.socks = Socks::Of(vec![Sock::Of("R", 0), Sock::Blind(0), Sock::Junk]),
                    6 => body.base = None,
                    7 => body.crucible = Lines::Hole,
                    8 => body.searing = Tri::Hole,
                    _ => body.ilvl = Known::Hole,
                }
            }
            body
        })
        .boxed()
}

impl Body {
    /// A body that says nothing, every yes or no of it answered `flag`:
    /// what the two plainest completions are filled from.
    pub fn blank(flag: Tri) -> Body {
        Body {
            explicit: Lines::Absent,
            implicit: Lines::Absent,
            hybrid: Lines::Absent,
            corrupted: flag,
            influences_hole: false,
            shaper: flag,
            hunter: flag,
            ilvl: Known::Absent,
            reqlevel: Known::Absent,
            name: Known::Absent,
            note: Known::Absent,
            props: Props::Absent,
            socks: Socks::Absent,
            base: Some(if flag == Tri::Yes { BASES[2] } else { BASES[0] }),
            crucible: Lines::Absent,
            utility: Lines::Absent,
            searing: flag,
            synthesised: Tri::No,
        }
    }

    /// A readable body whose arrays hold `lines`, and whose numbers, names
    /// and yes-or-noes are the `n`th of a fixed round — so that a handful
    /// of completions tries an unread number as several, a name as two and
    /// as none, and three flags every way, whatever the dice gave — and
    /// whose properties are none, a whole weapon's, an attack speed with
    /// no damage, or a damage with no attack speed — the last two with a
    /// defence displayed, on the body armours the round gives them — and
    /// whose lines are in the hybrid array too, in a crucible node's or
    /// among a flask's own, by turns.
    pub fn nth(n: usize, lines: Vec<LineM>) -> Body {
        let read = |name: PropName, values: &[&str]| {
            Prop::Read(name, values.iter().map(|v| v.to_string()).collect())
        };
        let flag = |bit: usize| if n >> bit & 1 == 1 { Tri::Yes } else { Tri::No };
        let of = |lines: &[LineM]| Lines::Of(lines.iter().cloned().map(Elem::Line).collect());
        let half = lines.len().div_ceil(2);
        Body {
            explicit: of(&lines[..half]),
            implicit: of(&lines[half..]),
            hybrid: if n.is_multiple_of(3) {
                of(&lines)
            } else {
                Lines::Absent
            },
            crucible: if n % 3 == 1 {
                of(&lines)
            } else {
                Lines::Absent
            },
            utility: if n % 3 == 2 {
                of(&lines)
            } else {
                Lines::Absent
            },
            base: Some(BASES[n % 4]),
            searing: if n % 3 == 1 { Tri::Yes } else { Tri::No },
            synthesised: if n % 5 == 2 { Tri::Yes } else { Tri::No },
            corrupted: flag(0),
            influences_hole: false,
            shaper: flag(1),
            hunter: flag(2),
            ilvl: [
                Known::Absent,
                Known::Is(0),
                Known::Is(1),
                Known::Is(79),
                Known::Is(80),
                Known::Is(84),
            ][n % 6]
                .clone(),
            reqlevel: [
                Known::Absent,
                Known::Is(1),
                Known::Is(20),
                Known::Is(30),
                Known::Is(45),
            ][n % 5]
                .clone(),
            name: [
                Known::Absent,
                Known::Is("Doom Knot"),
                Known::Is("Life Ring"),
            ][n % 3]
                .clone(),
            note: [
                Known::Is("keep"),
                Known::Absent,
                Known::Is("~price 1 chaos"),
            ][n / 3 % 3]
                .clone(),
            props: [
                Props::Absent,
                Props::Of(vec![
                    read(PropName::Aps, &["1.25"]),
                    read(PropName::Physical, &["59-88"]),
                    read(PropName::Elemental, &["38-71", "57-108"]),
                    read(PropName::Chaos, &["10-20"]),
                ]),
                Props::Of(vec![
                    read(PropName::Quality, &["+20%"]),
                    read(PropName::Aps, &["2"]),
                    read(PropName::Armour, &["23"]),
                ]),
                Props::Of(vec![
                    read(PropName::Physical, &["10-20"]),
                    read(PropName::Armour, &["30"]),
                    read(PropName::EnergyShield, &["11"]),
                ]),
            ][n % 4]
                .clone(),
            // none, one group of three, two groups, GGG's `[]`, six white
            socks: [
                Socks::Absent,
                Socks::Of(vec![Sock::Of("R", 0), Sock::Of("R", 0), Sock::Of("G", 0)]),
                Socks::Of(vec![Sock::Of("R", 0), Sock::Of("B", 1)]),
                Socks::Of(Vec::new()),
                Socks::Of(vec![Sock::Of("W", 0); 6]),
            ][n % 5]
                .clone(),
        }
    }

    /// One line of every kind at each of four values, its flags as given.
    pub fn every_line(flag: Tri) -> Vec<LineM> {
        (0u8..KINDS)
            .flat_map(|kind| {
                [LOW, 0, 1, HIGH].map(|n| LineM {
                    kind,
                    n,
                    unread_number: false,
                    flags: Flags::Each {
                        crafted: flag,
                        fractured: flag,
                    },
                    row: None,
                    second: None,
                })
            })
            .collect()
    }

    /// The body with every mod of several rows written as its rows, each
    /// a line of its own with the mod's flags, in the mod's place: what
    /// the trade site's evidence was read by (`tools/trade-evidence.py`).
    pub fn rows_apart(&self) -> Body {
        let apart = |lines: &Lines| match lines {
            Lines::Of(elems) => Lines::Of(
                elems
                    .iter()
                    .flat_map(|e| match e {
                        Elem::Line(l) if l.row.is_none() => (0..l.rows().len())
                            .map(|row| {
                                Elem::Line(LineM {
                                    row: Some(row as u8),
                                    ..l.clone()
                                })
                            })
                            .collect(),
                        other => vec![other.clone()],
                    })
                    .collect(),
            ),
            other => other.clone(),
        };
        Body {
            explicit: apart(&self.explicit),
            implicit: apart(&self.implicit),
            hybrid: apart(&self.hybrid),
            crucible: apart(&self.crucible),
            utility: apart(&self.utility),
            ..self.clone()
        }
    }

    /// The body with the elements of every array in the opposite order
    /// (transformation 4), the properties too.
    pub fn every_line_reversed(&self) -> Body {
        let reversed = |lines: &Lines| match lines {
            Lines::Of(elems) => Lines::Of(elems.iter().rev().cloned().collect()),
            other => other.clone(),
        };
        Body {
            explicit: reversed(&self.explicit),
            implicit: reversed(&self.implicit),
            hybrid: reversed(&self.hybrid),
            crucible: reversed(&self.crucible),
            utility: reversed(&self.utility),
            props: match &self.props {
                Props::Of(elems) => Props::Of(elems.iter().rev().cloned().collect()),
                other => other.clone(),
            },
            socks: match &self.socks {
                Socks::Of(elems) => Socks::Of(elems.iter().rev().cloned().collect()),
                other => other.clone(),
            },
            ..self.clone()
        }
    }

    /// The body with every element of every line array written twice
    /// (transformation 10); the properties, which no line is, as they are.
    pub fn every_line_twice(&self) -> Body {
        let twice = |lines: &Lines| match lines {
            Lines::Of(elems) => {
                Lines::Of(elems.iter().flat_map(|e| [e.clone(), e.clone()]).collect())
            }
            other => other.clone(),
        };
        Body {
            explicit: twice(&self.explicit),
            implicit: twice(&self.implicit),
            hybrid: twice(&self.hybrid),
            crucible: twice(&self.crucible),
            utility: twice(&self.utility),
            ..self.clone()
        }
    }

    /// The body with the two arrays no total reads (J29) as something
    /// else: none where there was one, an array that is no array where
    /// there was none. Every other part of it as it is.
    pub fn without_what_no_total_reads(&self) -> Body {
        let other = |lines: &Lines| match lines {
            Lines::Absent => Lines::Hole,
            _ => Lines::Absent,
        };
        Body {
            crucible: other(&self.crucible),
            utility: other(&self.utility),
            ..self.clone()
        }
    }

    /// Whether anything of it cannot be read.
    pub fn has_holes(&self) -> bool {
        let tri = |t: Tri| t == Tri::Hole;
        let of = |lines: &Lines| match lines {
            Lines::Absent => false,
            Lines::Hole => true,
            Lines::Of(elems) => elems.iter().any(|e| match e {
                Elem::Junk => true,
                Elem::Line(l) => {
                    l.unread_number
                        || match &l.flags {
                            Flags::Hole => true,
                            Flags::Each { crafted, fractured } => tri(*crafted) || tri(*fractured),
                        }
                }
            }),
        };
        of(&self.explicit)
            || of(&self.implicit)
            || of(&self.hybrid)
            || of(&self.crucible)
            || of(&self.utility)
            || self.base.is_none()
            || tri(self.searing)
            || tri(self.synthesised)
            || tri(self.corrupted)
            || self.influences_hole
            || tri(self.shaper)
            || tri(self.hunter)
            || self.ilvl == Known::Hole
            || self.reqlevel == Known::Hole
            || self.name == Known::Hole
            || self.note == Known::Hole
            || match &self.props {
                Props::Absent => false,
                Props::Hole => true,
                Props::Of(elems) => elems.iter().any(Prop::has_hole),
            }
            || match &self.socks {
                Socks::Absent => false,
                Socks::Hole => true,
                Socks::Of(elems) => elems.iter().any(Sock::has_hole),
            }
    }

    /// The body with every hole filled from `fill`, which has none: an
    /// unread array is the fill's array, an unread flag of a line a coin,
    /// an element that was no line a line or nothing. What could be read
    /// is kept.
    pub fn completed(&self, fill: &Body, coins: Coins) -> Body {
        let rng = Lcg(match coins {
            Coins::Tossed(seed) => seed | 1,
            _ => 1,
        });
        let rng = std::cell::RefCell::new(rng);
        let coin = || match coins {
            Coins::No => false,
            Coins::Yes => true,
            Coins::Tossed(_) => rng.borrow_mut().next().is_multiple_of(2),
        };
        let pick = |of: usize| (rng.borrow_mut().next() as usize) % of.max(1);
        let filled = |t: Tri, from: Tri| match (t, from) {
            (Tri::Hole, Tri::Hole) => Tri::No,
            (Tri::Hole, from) => from,
            (known, _) => known,
        };
        let mut spare: Vec<LineM> = [
            &fill.explicit,
            &fill.implicit,
            &fill.hybrid,
            &fill.crucible,
            &fill.utility,
        ]
        .into_iter()
        .flat_map(|lines| match lines {
            Lines::Of(elems) => elems.clone(),
            _ => Vec::new(),
        })
        .filter_map(|e| match e {
            Elem::Line(l) => Some(l),
            Elem::Junk => None,
        })
        .collect();
        let mut of = |lines: &Lines, from: &Lines| match lines {
            Lines::Absent => Lines::Absent,
            Lines::Hole => from.clone(),
            Lines::Of(elems) => {
                let mut out = Vec::new();
                for elem in elems {
                    match elem {
                        Elem::Junk => {
                            let at = pick(spare.len());
                            if coin() && !spare.is_empty() {
                                out.push(Elem::Line(spare.remove(at)));
                            }
                        }
                        Elem::Line(l) => {
                            let toss = |t: Tri| match t {
                                Tri::Hole if coin() => Tri::Yes,
                                Tri::Hole => Tri::No,
                                known => known,
                            };
                            let (crafted, fractured) = match &l.flags {
                                Flags::Hole => (toss(Tri::Hole), toss(Tri::Hole)),
                                Flags::Each { crafted, fractured } => {
                                    (toss(*crafted), toss(*fractured))
                                }
                            };
                            // an unread number may be any number: the
                            // ends of the range, or one the dice pick
                            let n = match (l.unread_number, coins) {
                                (false, _) => l.n,
                                (true, Coins::No) => LOW,
                                (true, Coins::Yes) => HIGH,
                                (true, Coins::Tossed(_)) => {
                                    LOW + pick((HIGH - LOW + 1) as usize) as i32
                                }
                            };
                            out.push(Elem::Line(LineM {
                                n,
                                unread_number: false,
                                flags: Flags::Each { crafted, fractured },
                                // a number that was read stays as it was
                                second: Some(l.second.unwrap_or(9 - l.n)),
                                ..l.clone()
                            }));
                        }
                    }
                }
                Lines::Of(out)
            }
        };
        let explicit = of(&self.explicit, &fill.explicit);
        let implicit = of(&self.implicit, &fill.implicit);
        let hybrid = of(&self.hybrid, &fill.hybrid);
        let crucible = of(&self.crucible, &fill.crucible);
        let utility = of(&self.utility, &fill.utility);
        let known = |k: &Known<&'static str>, from: &Known<&'static str>| match (k, from) {
            (Known::Hole, Known::Hole) => Known::Absent,
            (Known::Hole, from) => from.clone(),
            (other, _) => other.clone(),
        };
        let influence =
            |t: Tri, from: Tri| filled(if self.influences_hole { Tri::Hole } else { t }, from);
        // a property whose values could not be read, or read as no
        // number, may be any value of its name: the ends of the range, or
        // one the dice pick; an element that is no property may be a
        // property of a name the array lacks, or nothing
        let readable = |name: PropName| {
            let of = name.readable();
            let value = match coins {
                Coins::No => of[0],
                Coins::Yes => of[of.len() - 1],
                Coins::Tossed(_) => of[pick(of.len())],
            };
            Prop::Read(name, vec![value.to_string()])
        };
        let props = match &self.props {
            Props::Absent => Props::Absent,
            Props::Hole => fill.props.clone(),
            Props::Of(elems) => {
                let mut spare: Vec<Prop> = match &fill.props {
                    Props::Of(from) => from
                        .iter()
                        .filter(|p| !elems.iter().any(|e| e.name() == p.name()))
                        .cloned()
                        .collect(),
                    _ => Vec::new(),
                };
                let mut out = Vec::new();
                for elem in elems {
                    match elem {
                        Prop::Read(..) => out.push(elem.clone()),
                        Prop::Malformed(name) | Prop::Unreadable(name, _) => {
                            out.push(readable(*name));
                        }
                        Prop::Nameless => {
                            let at = pick(spare.len());
                            if coin() && !spare.is_empty() {
                                out.push(spare.remove(at));
                            }
                        }
                    }
                }
                Props::Of(out)
            }
        };
        // a socket whose colour could not be read may be any colour, one
        // whose group could not be read may sit in any group, and an
        // element that is no socket may be one of any colour in any
        // group, or nothing
        let letter = || match coins {
            Coins::No => LETTERS[0],
            Coins::Yes => LETTERS[LETTERS.len() - 1],
            Coins::Tossed(_) => LETTERS[pick(LETTERS.len())],
        };
        let group = || match coins {
            Coins::No => 0u8,
            Coins::Yes => 3,
            Coins::Tossed(_) => pick(4) as u8,
        };
        let socks = match &self.socks {
            Socks::Absent => Socks::Absent,
            Socks::Hole => fill.socks.clone(),
            Socks::Of(elems) => Socks::Of(
                elems
                    .iter()
                    .filter_map(|sock| match sock {
                        Sock::Of(..) => Some(sock.clone()),
                        Sock::Blind(g) => Some(Sock::Of(letter(), *g)),
                        Sock::Loose(c) => Some(Sock::Of(c, group())),
                        Sock::Junk => coin().then(|| Sock::Of(letter(), group())),
                    })
                    .collect(),
            ),
        };
        Body {
            explicit,
            implicit,
            hybrid,
            crucible,
            utility,
            props,
            socks,
            // a base that was no string may be any base
            base: self.base.or(fill.base).or(Some(BASES[0])),
            searing: filled(self.searing, fill.searing),
            synthesised: filled(self.synthesised, fill.synthesised),
            corrupted: filled(self.corrupted, fill.corrupted),
            influences_hole: false,
            shaper: influence(self.shaper, fill.shaper),
            hunter: influence(self.hunter, fill.hunter),
            ilvl: match (&self.ilvl, &fill.ilvl) {
                (Known::Hole, Known::Hole) => Known::Absent,
                (Known::Hole, from) => from.clone(),
                (other, _) => other.clone(),
            },
            reqlevel: match (&self.reqlevel, &fill.reqlevel) {
                (Known::Hole, Known::Hole) => Known::Absent,
                (Known::Hole, from) => from.clone(),
                (other, _) => other.clone(),
            },
            name: known(&self.name, &fill.name),
            note: known(&self.note, &fill.note),
        }
    }

    /// The body as GGG would give it, a hole being a value of a type the
    /// deriver does not read there.
    pub fn json(&self) -> Value {
        const UNREAD: &str = "unread";
        let tri = |t: Tri| match t {
            Tri::Yes => json!(true),
            Tri::No => json!(false),
            Tri::Hole => json!(UNREAD),
        };
        let line = |l: &LineM| {
            let description = l.description();
            let flags = match &l.flags {
                Flags::Hole => json!(UNREAD),
                Flags::Each { crafted, fractured } => {
                    json!({ "crafted": tri(*crafted), "fractured": tri(*fractured) })
                }
            };
            json!({ "description": description, "flags": flags })
        };
        let of = |lines: &Lines| match lines {
            Lines::Absent => None,
            Lines::Hole => Some(json!(UNREAD)),
            Lines::Of(elems) => Some(Value::Array(
                elems
                    .iter()
                    .map(|e| match e {
                        Elem::Line(l) => line(l),
                        Elem::Junk => json!(5),
                    })
                    .collect(),
            )),
        };
        let mut body = Map::new();
        if let Some(lines) = of(&self.explicit) {
            body.insert("explicitMods".into(), lines);
        }
        if let Some(lines) = of(&self.implicit) {
            body.insert("implicitMods".into(), lines);
        }
        match of(&self.hybrid) {
            None => {}
            Some(Value::Array(lines)) => {
                body.insert("hybrid".into(), json!({ "explicitMods": lines }));
            }
            Some(hole) => {
                body.insert("hybrid".into(), hole);
            }
        }
        for (key, lines) in [
            ("crucibleMods", &self.crucible),
            ("utilityMods", &self.utility),
        ] {
            if let Some(lines) = of(lines) {
                body.insert(key.into(), lines);
            }
        }
        // the header's `typeLine` stays the fixture's: only the base moves
        body.insert(
            "baseType".into(),
            match self.base {
                Some(base) => json!(base),
                None => json!(5),
            },
        );
        body.insert("searing".into(), tri(self.searing));
        body.insert("synthesised".into(), tri(self.synthesised));
        body.insert("corrupted".into(), tri(self.corrupted));
        body.insert(
            "influences".into(),
            if self.influences_hole {
                json!(UNREAD)
            } else {
                json!({ "shaper": tri(self.shaper), "hunter": tri(self.hunter) })
            },
        );
        body.insert(
            "ilvl".into(),
            match &self.ilvl {
                Known::Absent => Value::Null,
                Known::Is(n) => json!(n),
                Known::Hole => json!(UNREAD),
            },
        );
        // a Level requirement, or one whose value could not be read
        let level =
            |values: Value| json!([{ "name": "Level", "values": values, "displayMode": 0 }]);
        match &self.reqlevel {
            Known::Absent => {}
            Known::Is(n) => {
                body.insert("requirements".into(), level(json!([[n.to_string(), 0]])));
            }
            Known::Hole => {
                body.insert("requirements".into(), level(json!([])));
            }
        }
        body.insert(
            "name".into(),
            match &self.name {
                Known::Absent => json!(""),
                Known::Is(name) => json!(name),
                Known::Hole => json!(5),
            },
        );
        match &self.note {
            Known::Absent => {}
            Known::Is(note) => {
                body.insert("note".into(), json!(note));
            }
            Known::Hole => {
                body.insert("note".into(), json!(5));
            }
        }
        // the properties as GGG displays them: `[text, style]` pairs
        let prop = |p: &Prop| match p {
            Prop::Read(name, values) => json!({
                "name": name.shown(),
                "values": values.iter().map(|v| json!([v, 0])).collect::<Vec<_>>(),
                "displayMode": 0,
            }),
            Prop::Malformed(name) => json!({ "name": name.shown(), "values": 7, "displayMode": 0 }),
            Prop::Unreadable(name, value) => {
                json!({ "name": name.shown(), "values": [[value, 0]], "displayMode": 0 })
            }
            Prop::Nameless => json!(7),
        };
        match &self.props {
            Props::Absent => {}
            Props::Hole => {
                body.insert("properties".into(), json!(UNREAD));
            }
            Props::Of(elems) => {
                body.insert(
                    "properties".into(),
                    Value::Array(elems.iter().map(prop).collect()),
                );
            }
        }
        // the sockets as GGG gives them: `attr` beside `sColour`
        fn attr(c: &str) -> &str {
            match c {
                "R" => "S",
                "G" => "D",
                "B" => "I",
                "W" => "G",
                other => other,
            }
        }
        let sock = |s: &Sock| match s {
            Sock::Of(c, g) => json!({ "group": g, "attr": attr(c), "sColour": c }),
            Sock::Blind(g) => json!({ "group": g, "attr": "S" }),
            Sock::Loose(c) => json!({ "sColour": c }),
            Sock::Junk => json!(7),
        };
        match &self.socks {
            Socks::Absent => {}
            Socks::Hole => {
                body.insert("sockets".into(), json!(UNREAD));
            }
            Socks::Of(elems) => {
                body.insert(
                    "sockets".into(),
                    Value::Array(elems.iter().map(sock).collect()),
                );
            }
        }
        Value::Object(body)
    }
}

/// Four lines of one template whose flags cannot be read.
fn flagless(template: &str, from: i32) -> Vec<Value> {
    (from..from + 4)
        .map(|n| json!({ "description": format!("+{n}{}{template}", if template.starts_with('%') { "" } else { " " }), "flags": "unread" }))
        .collect()
}

/// A property whose value no field reads as a number.
fn fast(name: &str) -> Value {
    json!({ "name": name, "values": [["fast", 0]], "displayMode": 0 })
}

/// The six items the audits' reproductions were made of, a seventh that
/// is past every bound, an eighth past the bound on the reasons a
/// computed value makes beyond the item's own parts, a ninth of
/// sockets, and two of bases and the lines the ranged family and the
/// percentile read.
pub fn anchors() -> Vec<Value> {
    vec![
        json!({"explicitMods": ["+95 to maximum Life"]}),
        json!({"explicitMods": ["+20 to maximum Life", "+75 to maximum Life"]}),
        json!({}),
        json!({"implicitMods": "unread"}),
        json!({"explicitMods": ["+20 to maximum Life",
            {"description": "+95 to maximum Life", "flags": "unread"}]}),
        json!({"explicitMods": [{"description": "Cannot be Frozen", "flags": "unread"}],
            "hybrid": "unread"}),
        // past every bound of a row: more unread parts than are shown, in
        // two arrays and on the item, so that a block is cut and the cut
        // is asked of every spelling and every order
        json!({
            "explicitMods": flagless("to maximum Life", 1),
            "implicitMods": flagless("% to Cold Resistance", 5),
            "corrupted": "unread", "split": "unread", "duplicated": "unread",
            "replica": "unread", "mutated": "unread",
            "influences": {"shaper": "unread", "hunter": "unread"}}),
        // past the bound on reasons: three line arrays unread, which a
        // total rests on, and four properties the derived fields read
        // that are no number — seven parts, four of them made beyond
        // the item's own
        json!({
            "implicitMods": "unread", "explicitMods": "unread", "craftedMods": "unread",
            "properties": [
                fast("Attacks per Second"), fast("Physical Damage"),
                fast("Elemental Damage"), fast("Chaos Damage")]}),
        // the sockets with every hole the deriver names: a red socket read
        // whole, one whose colour is unread, one whose group is, and an
        // element that is no socket
        json!({"explicitMods": ["+50 to maximum Life"], "sockets": [
            {"group": 0, "attr": "S", "sColour": "R"}, {"group": 0, "attr": "D"},
            {"sColour": "B"}, 7]}),
        // a base with its holes: a body armour displaying its defence, an
        // implicit twin whose side a mark that is no yes or no leaves open,
        // a resistance among a flask's own lines, and a crucible node's
        // lines unread, which no total reads
        json!({"baseType": "Plate Vest", "searing": "unread",
            "properties": [{"name": "Armour", "values": [["23", 0]], "displayMode": 0}],
            "implicitMods": ["+3 to Armour"],
            "utilityMods": ["+30% to Cold Resistance"], "crucibleMods": "unread"}),
        // and an item whose base is no string, with the unsuffixed ranged
        // line: the attacks' total answers and the plain is open (J30)
        json!({"baseType": 5, "explicitMods": ["Adds 3 to 10 Cold Damage"]}),
    ]
}

// ---- the boundary -----------------------------------------------------------------------------------

/// One public tab of rare rings `i0`, `i1`, … in the realm `pc`, the
/// owner's row on the tab (negotiable 1 divine) beneath every note, and an
/// item in another realm that no answer over `pc` may return.
pub fn fixture(bodies: Vec<Value>) -> (Corpus, Ids) {
    let (_, corpus, ids) = fixture_with_store(bodies);
    (corpus, ids)
}

/// The intent file the fixture is loaded beside: the owner's one row.
pub fn fixture_intent() -> Annotations {
    let mut intent = Annotations::open_memory_for("generated").unwrap();
    set_buyout(
        &mut intent,
        &PriceTarget::from_address("tab", "pc/t").unwrap(),
        &Buyout::Negotiable(Price {
            amount: "1".parse().unwrap(),
            currency: "divine".into(),
        }),
        None,
        &Provenance::via("test"),
    )
    .unwrap();
    intent
}

/// The same, with the store it was loaded from: what `show` reads.
pub fn fixture_with_store(bodies: Vec<Value>) -> (FactsWriter, Corpus, Ids) {
    let mut store = FactsWriter::open_memory().unwrap();
    store
        .record(
            &Endpoint::Profile,
            &json!({}),
            200,
            &json!({"uuid": "generated", "name": "Generated"}),
            1,
        )
        .unwrap();
    super::list_tabs(
        &mut store,
        "pc",
        "Standard",
        json!([{ "id": "t", "name": "Routes", "type": "PremiumStash", "metadata": { "public": true } }]),
        2,
    );
    let ids: Ids = (0..bodies.len()).map(|n| format!("i{n}")).collect();
    let items = bodies
        .into_iter()
        .enumerate()
        .map(|(n, body)| super::item(&format!("i{n}"), "", "Iron Ring", "Rare", body))
        .collect();
    super::fetch_tab(&mut store, "pc", "Standard", "t", "Routes", items, 3);
    super::list_tabs(
        &mut store,
        "poe2",
        "Standard",
        json!([super::tab("other", "Other")]),
        4,
    );
    super::fetch_tab(
        &mut store,
        "poe2",
        "Standard",
        "other",
        "Other",
        vec![super::item("outside", "", "Iron Ring", "Rare", json!({}))],
        5,
    );
    let intent = fixture_intent();
    let corpus = held_whole(
        super::load_with(&store, &intent, Some("pc")),
        &store,
        &intent,
    );
    (store, corpus, ids)
}

/// A world held whole (C98): its corpus to the reference in full
/// (`super::held_to_fresh`), and from here to the test's end each answer
/// the test asks for, of this corpus or any other, to the answer read
/// afresh ([`hold_asks`]). What every generated world's fixture hands
/// its corpus through, this one and a file's own.
pub fn held_whole(corpus: Corpus, s: &acquisition_store::Store, intent: &Annotations) -> Corpus {
    hold_asks();
    super::held_to_fresh(corpus, s, intent)
}

thread_local! {
    /// Whether this test holds its asks ([`hold_asks`]).
    static ASKS_HELD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// From here to the test's end, each answer this test asks for through
/// the tests' door is held whole to the answer read afresh
/// (`super::held_afresh`), whatever corpus it is asked of. A test is one
/// thread, under nextest and under `cargo test` alike, so one test's word
/// holds no other's asks.
pub fn hold_asks() {
    ASKS_HELD.set(true);
}

/// Whether this test holds its asks ([`hold_asks`]).
pub fn asks_held() -> bool {
    ASKS_HELD.get()
}

/// A request in, an answer out, as JSON; an error as the JSON `--json`
/// prints, without the span, which is a place in one spelling's text.
pub fn run(corpus: &Corpus, request: &Value) -> Result<Value, Value> {
    let request: Request = serde_json::from_value(request.clone())
        .map_err(|e| json!({ "kind": "request", "error": e.to_string() }))?;
    match answer(corpus, &request) {
        Ok(answer) => Ok(serde_json::to_value(answer).unwrap()),
        Err(e) => {
            let mut error = e.to_json();
            if let Some(fields) = error.as_object_mut() {
                fields.shift_remove("span");
            }
            Err(error)
        }
    }
}

/// What a row of an answer sorts by: the entry of its `values` the
/// view's `sort` names, null where the rows stand as they lie.
pub fn sort_of(answer: &Value, row: &Value) -> Value {
    let rows = &answer["view"]["rows"];
    rows["values"]
        .as_array()
        .and_then(|texts| texts.iter().position(|text| *text == rows["sort"]))
        .map_or(Value::Null, |at| row["values"][at].clone())
}

pub fn request(query: &str, sort: Option<&str>, desc: bool, limit: usize) -> Value {
    let mut rows = json!({ "limit": limit, "desc": desc });
    if let Some(sort) = sort {
        rows["sort"] = json!(sort);
    }
    json!({ "scope": { "realm": "pc" }, "query": { "text": query }, "view": { "rows": rows } })
}

/// The ids a count's route returns, every row of it; none for a zero.
pub fn members(
    corpus: &Corpus,
    counted: &Value,
    scope: &Ids,
    cache: &mut HashMap<String, Ids>,
) -> Result<Ids, String> {
    let Some(route) = counted.get("request") else {
        return if counted["count"] == 0 {
            Ok(Ids::new())
        } else {
            Err(format!("a count with no route: {counted}"))
        };
    };
    let mut route = route.clone();
    route["view"]["rows"]["limit"] = json!(scope.len().max(1));
    let key = route.to_string();
    if let Some(ids) = cache.get(&key) {
        return Ok(ids.clone());
    }
    let routed = run(corpus, &route).map_err(|e| format!("route refused: {route}: {e}"))?;
    let ids: Ids = routed["rows"]
        .as_array()
        .ok_or("a route's answer has no rows")?
        .iter()
        .filter_map(|row| row["id"].as_str().map(str::to_string))
        .collect();
    if ids.len() as u64 != counted["count"].as_u64().unwrap_or(u64::MAX) {
        return Err(format!(
            "a route returned {} of the {} it counted: {route}",
            ids.len(),
            counted["count"]
        ));
    }
    cache.insert(key, ids.clone());
    Ok(ids)
}

// ---- a site query (the trade translation) -----------------------------------------------------

/// The words a site query's texts and options are drawn from: plain ones,
/// and ones that carry the language's own marks — a quote, a backslash, a
/// row break, a placeholder's braces, a keyword, a `#` — which the
/// translation must hand the binder as one text.
const SITE_WORDS: [&str; 12] = [
    "Standard",
    "Kaom's Heart",
    "Iron Ring",
    "a \"b\"",
    "x\\y",
    "{bounds}",
    "or",
    "-",
    "line(",
    "#",
    "two\nrows",
    "",
];

/// What a generated site query draws from: the catalogue's filter keys,
/// `<group>.<filter>`, with the shape each takes, and the stat table's
/// category and id pairs.
struct SiteVocabulary {
    filters: Vec<(String, String)>,
    stats: Vec<String>,
}

fn site_vocabulary() -> &'static SiteVocabulary {
    static VOCABULARY: std::sync::OnceLock<SiteVocabulary> = std::sync::OnceLock::new();
    VOCABULARY.get_or_init(|| {
        let catalogue = acquisition_search::trade::catalogue::catalogue().unwrap();
        let filters = catalogue
            .rows()
            .iter()
            .filter(|r| r.key.contains("_filters.") && !r.key.contains('='))
            .filter_map(|r| Some((r.key.clone(), r.shape.clone()?)))
            .collect();
        let table: toml::Value =
            toml::from_str(include_str!("../../reference/trade-stats-v1.toml")).unwrap();
        let mut stats: Vec<String> = Vec::new();
        for row in table["stat"].as_array().unwrap() {
            let id = row["id"].as_str().unwrap();
            for category in row["in"].as_array().unwrap() {
                stats.push(format!("{}.{id}", category.as_str().unwrap()));
            }
        }
        // a pseudo the totals table names, one it does not, and categories
        // with no line
        for extra in [
            "pseudo.pseudo_total_life",
            "pseudo.pseudo_total_resistance",
            "pseudo.pseudo_nothing",
            "imbued.x",
            "delve.y",
            "explicit.stat_1",
        ] {
            stats.push(extra.to_string());
        }
        SiteVocabulary { filters, stats }
    })
}

/// A bound: absent, null, a small whole or tenths number, negative too,
/// one outside the search's rule, or no number at all.
fn site_number() -> BoxedStrategy<Option<Value>> {
    prop_oneof![
        3 => Just(None),
        1 => Just(Some(Value::Null)),
        6 => (LOW..=HIGH).prop_map(|n| Some(json!(n))),
        2 => (LOW * 10..=HIGH * 10).prop_map(|n| Some(json!(f64::from(n) / 10.0))),
        1 => Just(Some(json!(1e20))),
        1 => Just(Some(json!("5"))),
    ]
    .boxed()
}

fn site_word() -> BoxedStrategy<String> {
    prop::sample::select(SITE_WORDS.to_vec())
        .prop_map(str::to_string)
        .boxed()
}

/// A socket filter's numeric keys: its bounds and each socket word's key
/// (`sockets::SOCKET_WORDS`).
static SOCKET_KEYS: std::sync::LazyLock<Vec<&'static str>> = std::sync::LazyLock::new(|| {
    ["min", "max"]
        .into_iter()
        .chain(
            acquisition_search::sockets::SOCKET_WORDS
                .iter()
                .map(|s| s.key),
        )
        .collect()
});

/// The numbers of a value object, each drawn alone.
fn site_value(keys: &'static [&'static str]) -> BoxedStrategy<Value> {
    prop::collection::vec(site_number(), keys.len())
        .prop_map(move |numbers| {
            let mut value = Map::new();
            for (key, n) in keys.iter().zip(numbers) {
                if let Some(n) = n {
                    value.insert((*key).to_string(), n);
                }
            }
            Value::Object(value)
        })
        .boxed()
}

/// One filter of `filters`, by its shape: a min and max, an option — a
/// word of its own, `true`, `false`, null, or any word — the socket
/// counts, a text.
fn site_filter() -> BoxedStrategy<(String, Value)> {
    let filters = &site_vocabulary().filters;
    let options = prop_oneof![
        Just(json!("true")),
        Just(json!("false")),
        Just(Value::Null),
        Just(json!("rare")),
        Just(json!("accessory.ring")),
        Just(json!("nonunique")),
        Just(json!("uniquefoil")),
        site_word().prop_map(Value::from),
    ];
    (
        prop::sample::select(filters.clone()),
        site_value(&["min", "max"]),
        site_value(SOCKET_KEYS.as_slice()),
        options,
        site_word(),
        prop::bool::weighted(0.1),
    )
        .prop_map(|((key, shape), minmax, sockets, option, text, disabled)| {
            let mut value = match shape.as_str() {
                "option" => json!({ "option": option }),
                "sockets" => sockets,
                "input" => json!({ "input": text }),
                _ => minmax,
            };
            if disabled {
                value["disabled"] = json!(true);
            }
            (key, value)
        })
        .boxed()
}

/// One stat filter: an id from the table, a pseudo or a category with no
/// line; a min, a max, a weight, an option; disabled now and then.
fn site_stat() -> BoxedStrategy<Value> {
    let stats = &site_vocabulary().stats;
    (
        prop::sample::select(stats.clone()),
        site_value(&["min", "max"]),
        prop_oneof![
            3 => Just(None),
            3 => Just(Some(json!(1))),
            1 => Just(Some(json!(2))),
            1 => Just(Some(json!(0.5))),
            1 => Just(Some(json!(3))),
            1 => Just(Some(json!(-1))),
        ],
        prop::bool::weighted(0.05),
        prop::bool::weighted(0.1),
    )
        .prop_map(|(id, mut value, weight, option, disabled)| {
            if let Some(w) = weight {
                value["weight"] = w;
            }
            if option {
                value["option"] = json!(1);
            }
            let mut filter = json!({ "id": id, "value": value });
            if disabled {
                filter["disabled"] = json!(true);
            }
            filter
        })
        .boxed()
}

fn site_group() -> BoxedStrategy<Value> {
    (
        prop::sample::select(vec![
            "and",
            "and",
            "not",
            "if",
            "count",
            "weight",
            "weight2",
            "crucible",
            "mercenary",
            "xor",
        ]),
        prop::collection::vec(site_stat(), 0..4),
        site_value(&["min", "max"]),
        prop::bool::weighted(0.05),
    )
        .prop_map(|(kind, filters, value, disabled)| {
            let mut group = json!({ "type": kind, "filters": filters, "value": value });
            if disabled {
                group["disabled"] = json!(true);
            }
            group
        })
        .boxed()
}

/// A site query: some of `status`, `term`, `name`, `type` (a text, or one
/// with a variant), filters drawn from the catalogue, stat groups whose
/// ids are drawn from the stat table, now and then a key no row names.
pub fn site_query() -> BoxedStrategy<Value> {
    (
        prop::option::of(site_word()),
        prop::option::of(site_word()),
        prop::option::of((site_word(), prop::bool::ANY)),
        prop::collection::vec(site_filter(), 0..5),
        prop::collection::vec(site_group(), 0..3),
        prop::bool::weighted(0.1),
    )
        .prop_map(|(term, name, base, filters, groups, stray)| {
            let mut query = json!({ "status": { "option": "online" } });
            if let Some(term) = term {
                query["term"] = json!(term);
            }
            if let Some(name) = name {
                query["name"] = json!(name);
            }
            if let Some((base, variant)) = base {
                query["type"] = if variant {
                    json!({ "option": base, "discriminator": "legacy" })
                } else {
                    json!(base)
                };
            }
            let mut by_group = Map::new();
            for (key, value) in filters {
                let (group, filter) = key.split_once('.').unwrap();
                let entry = by_group
                    .entry(group.to_string())
                    .or_insert_with(|| json!({ "filters": {} }));
                entry["filters"][filter] = value;
            }
            if !by_group.is_empty() {
                query["filters"] = Value::Object(by_group);
            }
            if !groups.is_empty() {
                query["stats"] = json!(groups);
            }
            if stray {
                query["seller"] = json!("x");
            }
            query
        })
        .boxed()
}
