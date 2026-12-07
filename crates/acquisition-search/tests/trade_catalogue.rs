//! The trade catalogue (C113): the shipped file loads, holds a row for
//! every filter, stat category and group type the site's captures list, and
//! names only fields this build knows — the property fields among them, on
//! the build that writes them (C114) — and the loader refuses each defect a
//! reviewer would, by the row it names. The counts are the file's header's,
//! measured by script and again here.

use std::collections::BTreeSet;

use acquisition_search::parse_query;
use acquisition_search::trade::catalogue::{
    self, CATALOGUE_VERSION, Catalogue, CatalogueError, Disposition, MaxZero,
};
use serde_json::Value;

const FILTERS: &str = catalogue::FILTERS_JSON;
const STATS: &str = include_str!("../../../search/trade-query/data/stats-2026-11-17.json");
const GRAMMAR: &str = include_str!("../../../search/trade-query/data/grammar.json");

/// The filters capture this build ships, which `acq web`'s form and
/// these tests read, is the owner's capture byte for byte: the sha256 of
/// its evidence row in `search/trade-query/MANIFEST.md`.
#[test]
fn the_shipped_filters_capture_is_the_manifests() {
    use sha2::{Digest as _, Sha256};
    let digest: String = Sha256::digest(FILTERS.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(
        digest,
        "82c13dd7f7e95483e47f45545f62d95b09b4e55410b4cdb7107b37e6e13e4049"
    );
}

/// C113: the shipped catalogue loads at the version a basis will cite and
/// holds what its header says, status by status.
#[test]
fn c113_the_shipped_catalogue_loads_and_is_its_headers_count() {
    let c = catalogue::catalogue().unwrap();
    assert_eq!(c.version(), CATALOGUE_VERSION);
    assert_eq!(c.rows().len(), 151);
    let count = |d: Disposition| c.rows().iter().filter(|r| r.disposition == d).count();
    assert_eq!(
        [
            count(Disposition::Exact),
            count(Disposition::Ambiguous),
            count(Disposition::Unsupported),
            count(Disposition::ListingOnly)
        ],
        [91, 17, 34, 9]
    );
    // ambiguous: the four defence filters, by the q20 rule measured against
    // the site (`tests/properties.rs`); an eldritch form in a `not`, which
    // the site's captures let through (`tests/trade_oracle.rs`); the damage
    // at 20 % quality, whose mean damage per hit, rounded to the nearest
    // half point, is within one of the site's on the captured listings
    // (`tests/trade_dps.rs`), and whose damage per second is that times
    // the attack speed; a
    // stat a form of which no sum holds and a refused form (until a word
    // names a stat however displayed, which `decisions/search.md`
    // declines); a form summed below nothing in
    // words no capture shows (t01–t04 show `reduced` and `increased`
    // alone); a map whose base names no tier (u065); and another wording
    // the game data gives, never vouched for
    for key in [
        "stat.text.eldritch",
        "stat.text.forms",
        "stat.text.opposite",
        "stat.text.refused",
        "stat.text.wording",
        "armour_filters.ar",
        "armour_filters.ev",
        "armour_filters.es",
        "armour_filters.ward",
        "weapon_filters.dps",
        "weapon_filters.pdps",
        "map_filters.map_tier",
    ] {
        let row = c.row(key).unwrap();
        assert_eq!(row.disposition, Disposition::Ambiguous, "{key}");
    }
    // exact, as the sittings of 2026-10-16 and 2026-10-18 settled them: an
    // explicit id holds the stat's crafted and fractured lines (t13, t15),
    // a vessel's Monster Level (t46) and a heist item's own requirement
    // (t48) are the site's, and the elemental damage is its own figure; the
    // free text a whole name or base (w06, w07), the foil the relic mark
    // (t52), the weapon's crit no gem's (t44), a blighted map its prefix
    // (t55, t56), the site counting no Blight-ravaged map among them
    // (x01–x03), and a map's Base read under its blighted names (t55, y18;
    // T47); and a written digit a number of the line, never the one a
    // bound compares (t30, t31; x01, x03)
    for key in [
        "query.type.map",
        "map_filters.map_blighted",
        "map_filters.map_blighted=true",
        "map_filters.map_blighted=false",
        "map_filters.map_uberblighted",
        "map_filters.map_uberblighted=true",
        "map_filters.map_uberblighted=false",
        "stat.text.numbers",
        "query.term",
        "type_filters.rarity=uniquefoil",
        "weapon_filters.crit",
        "stat.explicit",
        "weapon_filters.edps",
        "map_filters.area_level",
        "heist_filters.heist_lockpicking",
        "heist_filters.heist_brute_force",
        "heist_filters.heist_perception",
        "heist_filters.heist_demolition",
        "heist_filters.heist_counter_thaumaturgy",
        "heist_filters.heist_trap_disarmament",
        "heist_filters.heist_agility",
        "heist_filters.heist_deception",
        "heist_filters.heist_engineering",
    ] {
        let row = c.row(key).unwrap();
        assert_eq!(row.disposition, Disposition::Exact, "{key}");
    }
    // no requirement meets a maximum (u061): the four requirement rows
    for key in [
        "req_filters.lvl",
        "req_filters.str",
        "req_filters.dex",
        "req_filters.int",
    ] {
        assert!(c.row(key).unwrap().lacked_meets_maximum, "{key}");
    }
    // the owner: "Unsupported until the sitting"
    assert_eq!(
        c.row("stat.text.two").unwrap().disposition,
        Disposition::Unsupported
    );
    assert_eq!(
        Catalogue::parse(catalogue::CATALOGUE_TOML)
            .unwrap()
            .rows()
            .len(),
        151
    );
}

/// C113: every filter of the filters capture, every stat category of
/// the stats capture and every stat group type of the site's grammar has
/// its row — the status filter as the query's `status`.
#[test]
fn c113_every_clause_the_captures_list_has_a_row() {
    let c = catalogue::catalogue().unwrap();
    let filters: Value = serde_json::from_str(FILTERS).unwrap();
    let mut seen = 0;
    for group in filters["result"].as_array().unwrap() {
        let group_id = group["id"].as_str().unwrap();
        for filter in group["filters"].as_array().unwrap() {
            let id = filter["id"].as_str().unwrap();
            let key = if group_id == "status_filters" {
                format!("query.{id}")
            } else {
                format!("{group_id}.{id}")
            };
            assert!(c.row(&key).is_some(), "no row for {key}");
            seen += 1;
        }
    }
    assert_eq!(seen, 94);
    let stats: Value = serde_json::from_str(STATS).unwrap();
    let categories: Vec<&str> = stats["result"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert_eq!(categories.len(), 14);
    for category in categories {
        assert!(c.row(&format!("stat.{category}")).is_some(), "{category}");
    }
    let grammar: Value = serde_json::from_str(GRAMMAR).unwrap();
    let types: Vec<&str> = grammar["stat_groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["type"].as_str().unwrap())
        .collect();
    assert_eq!(types.len(), 8);
    for kind in types {
        assert!(c.row(&format!("stats.{kind}")).is_some(), "{kind}");
    }
}

/// C114: every field the catalogue names is one the language binds — the
/// loader's check, armed on the build that writes the property fields — and
/// those beyond the language's own are exactly the property table's,
/// `pseudo.edps` and the damage at 20 % quality.
#[test]
fn c114_every_field_the_catalogue_names_binds() {
    let c = catalogue::catalogue().unwrap();
    let named: BTreeSet<&str> = c
        .rows()
        .iter()
        .flat_map(|r| r.fields.iter().map(String::as_str))
        .collect();
    assert_eq!(named.len(), 60);
    for field in &named {
        let term = match *field {
            "is" => "is:corrupted".to_string(),
            field => format!("has:{field}"),
        };
        assert!(
            parse_query(&term).is_ok(),
            "{term}: {:?}",
            parse_query(&term)
        );
    }
    // the language's own fields …
    let before: BTreeSet<&str> = [
        "league",
        "name",
        "typeline",
        "base",
        "category",
        "rarity",
        "is",
        "pseudo.defence_pct",
        "sockets",
        "sockets.red",
        "sockets.green",
        "sockets.blue",
        "sockets.white",
        "sockets.abyssal",
        "reqlevel",
        "ilvl",
        "stack",
    ]
    .into_iter()
    .collect();
    assert!(before.is_subset(&named));
    // … and the 43 beyond them: the property table's 39 and one computed
    // value, `pseudo.edps`; the damage at 20 % quality the dps rows land on
    // in place of `pseudo.dps` and `pseudo.pdps` (t41, t42), two; and
    // 3.30's `atlas_drops`, which its filters of 2026-11-17 name
    let built: BTreeSet<&str> = named.difference(&before).copied().collect();
    assert_eq!(built.len(), 43);
    let mut table: BTreeSet<&str> = acquisition_search::properties::table()
        .unwrap()
        .fields()
        .iter()
        .map(|f| f.name())
        .collect();
    table.extend(["pseudo.edps", "pseudo.dps_q20", "pseudo.pdps_q20"]);
    // the displayed defences, which no row names: the four defence rows
    // land them in place of their `.q20` fields where the trade JSON names
    // its defences' reading (C142)
    for displayed in ["armour", "evasion_rating", "energy_shield", "ward"] {
        table.remove(displayed);
    }
    assert_eq!(built, table);
}

const HEAD: &str = "version = 1\nfilters = \"2026-11-17\"\nstats = \"2026-11-17\"\n";

fn row(key: &str, body: &str) -> String {
    format!("[[row]]\nkey = \"{key}\"\n{body}\n")
}

/// What the loader refuses, each by the row it names.
#[test]
fn c113_the_catalogue_loader_refuses_what_a_reviewer_would() {
    let good = row(
        "misc_filters.ilvl",
        "text = \"Item Level\"\nshape = \"minmax\"\ndisposition = \"exact\"\nlands = \"ilvl{bounds}\"\nfields = [\"ilvl\"]",
    );
    assert_eq!(
        Catalogue::parse(&format!("{HEAD}{good}"))
            .unwrap()
            .rows()
            .len(),
        1
    );
    let refused = |text: String| Catalogue::parse(&text).unwrap_err();
    let key = || "a.b".to_string();
    let one = |body: &str| format!("{HEAD}{}", row("a.b", body));
    assert_eq!(
        refused(format!(
            "{}{good}",
            HEAD.replace("version = 1", "version = 2")
        )),
        CatalogueError::Version {
            found: 2,
            expected: 1
        }
    );
    assert_eq!(
        refused(format!(
            "{}{good}",
            HEAD.replace("filters = \"2026-11-17\"", "filters = \"2026-10-01\"")
        )),
        CatalogueError::Capture {
            which: "filters",
            found: "2026-10-01".to_string(),
            expected: "2026-11-17"
        }
    );
    assert_eq!(
        refused(format!(
            "{}{good}",
            HEAD.replace("stats = \"2026-11-17\"", "stats = \"2026-10-01\"")
        )),
        CatalogueError::Capture {
            which: "stats",
            found: "2026-10-01".to_string(),
            expected: "2026-11-17"
        }
    );
    assert_eq!(refused(HEAD.to_string()), CatalogueError::NoRow);
    for bad in ["", "A.b", "a b", "a..b", ".a", "a.", "a=b=c", "a.b=", "a-b"] {
        assert_eq!(
            refused(format!("{HEAD}{}", row(bad, "disposition = \"exact\""))),
            CatalogueError::BadKey(bad.to_string()),
            "{bad:?}"
        );
    }
    assert!(Catalogue::parse(&one("disposition = \"exact\"")).is_ok());
    assert!(
        Catalogue::parse(&format!(
            "{HEAD}{}",
            row("a.b=c_1", "disposition = \"exact\"")
        ))
        .is_ok()
    );
    assert_eq!(
        refused(format!("{HEAD}{good}{good}")),
        CatalogueError::DuplicateKey("misc_filters.ilvl".to_string())
    );
    assert_eq!(
        refused(one("disposition = \"disabled\"")),
        CatalogueError::UnknownDisposition {
            key: key(),
            disposition: "disabled".to_string()
        }
    );
    assert_eq!(
        refused(one("disposition = \"exact\"\nshape = \"range\"")),
        CatalogueError::UnknownShape {
            key: key(),
            shape: "range".to_string()
        }
    );
    for what in ["ambiguous", "unsupported"] {
        assert_eq!(
            refused(one(&format!("disposition = \"{what}\""))),
            CatalogueError::NoNote(key()),
            "{what}"
        );
    }
    for (body, what) in [
        ("disposition = \"exact\"\ntext = \" \"", "text"),
        ("disposition = \"exact\"\nnote = \"\"", "note"),
        ("disposition = \"exact\"\nlands = \" \"", "landing"),
        (
            "disposition = \"exact\"\nnote = \"n\"\nsays = \" \"",
            "says",
        ),
    ] {
        assert_eq!(
            refused(one(body)),
            CatalogueError::Empty { key: key(), what },
            "{body}"
        );
    }
    // a note, the row's evidence, never stands without the sentence the
    // report prints in its place
    assert_eq!(
        refused(one("disposition = \"exact\"\nnote = \"n\"")),
        CatalogueError::NoSays(key())
    );
    for what in ["unsupported", "listing_only"] {
        assert_eq!(
            refused(one(&format!(
                "disposition = \"{what}\"\nnote = \"n\"\nsays = \"s\"\nlands = \"ilvl{{bounds}}\""
            ))),
            CatalogueError::LandsWithoutRunning(key()),
            "{what}"
        );
    }
    assert_eq!(
        refused(one("disposition = \"exact\"\nlands = \"ilvl>={least}\"")),
        CatalogueError::UnknownPlaceholder {
            key: key(),
            placeholder: "least".to_string()
        }
    );
    // a brace never closed is no placeholder the translation fills
    assert_eq!(
        refused(one("disposition = \"exact\"\nlands = \"ilvl>={min\"")),
        CatalogueError::UnknownPlaceholder {
            key: key(),
            placeholder: "{min".to_string(),
        }
    );
    // a placeholder inside quotes, where the printer's quoting of what
    // fills it cannot reach; a quote escaped inside a quoted string does
    // not end it
    for lands in ["'league=\"{value}\"'", "'name=\"a\\\" {value}\"'"] {
        assert_eq!(
            refused(one(&format!("disposition = \"exact\"\nlands = {lands}"))),
            CatalogueError::QuotedPlaceholder {
                key: key(),
                placeholder: "value".to_string()
            },
            "{lands}"
        );
    }
    // bare, or beside a quoted text that holds none, it stands
    for lands in ["'name={value} typeline~\"^a\"'", "'name=\"a\\\\\" {value}'"] {
        assert!(
            Catalogue::parse(&one(&format!("disposition = \"exact\"\nlands = {lands}"))).is_ok(),
            "{lands}"
        );
    }
    assert_eq!(
        refused(one("disposition = \"exact\"\nfields = [\"ilvl\"]")),
        CatalogueError::FieldsWithoutLands(key())
    );
    // a field named and not written — `ilvl` is no part of `reqlevel`
    assert_eq!(
        refused(one(
            "disposition = \"exact\"\nlands = \"reqlevel{bounds}\"\nfields = [\"ilvl\", \"reqlevel\"]"
        )),
        CatalogueError::FieldNotLanded {
            key: key(),
            field: "ilvl".to_string()
        }
    );
    assert_eq!(
        refused(one(
            "disposition = \"exact\"\nlands = \"armour.q2{bounds}\"\nfields = [\"armour.q2\"]"
        )),
        CatalogueError::UnknownField {
            key: key(),
            field: "armour.q2".to_string()
        }
    );
    // a computed value the build does not define, and `is` as a field
    assert_eq!(
        refused(one(
            "disposition = \"exact\"\nlands = \"pseudo.adps{bounds}\"\nfields = [\"pseudo.adps\"]"
        )),
        CatalogueError::UnknownField {
            key: key(),
            field: "pseudo.adps".to_string()
        }
    );
    assert!(
        Catalogue::parse(&one(
            "disposition = \"exact\"\nlands = \"is:split armour.q20{bounds} pseudo.edps>={r}\"\nfields = [\"is\", \"armour.q20\", \"pseudo.edps\"]"
        ))
        .is_ok()
    );
    // a maximum of 0 read the site's way: `no_bound` and `unlinked` on a
    // sockets row alone, `maximum_alone` on a row landing one field's
    // bounds alone, and no other value; the Sockets, Quality and Link
    // Groups rows carry theirs, Item Level none
    let sockets = "shape = \"sockets\"\ndisposition = \"exact\"\nlands = \"sockets{bounds}\"\nfields = [\"sockets\"]";
    let ilvl = "shape = \"minmax\"\ndisposition = \"exact\"\nlands = \"ilvl{bounds}\"\nfields = [\"ilvl\"]";
    for (body, read) in [
        (
            format!("{sockets}\nmax_zero = \"no_bound\""),
            MaxZero::NoBound,
        ),
        (
            format!("{ilvl}\nmax_zero = \"maximum_alone\""),
            MaxZero::MaximumAlone,
        ),
        (
            format!("{sockets}\nmax_zero = \"unlinked\""),
            MaxZero::Unlinked,
        ),
    ] {
        assert_eq!(
            Catalogue::parse(&one(&body)).unwrap().rows()[0].max_zero,
            Some(read),
            "{body}"
        );
    }
    for body in [
        format!("{ilvl}\nmax_zero = \"no_bound\""),
        format!("{ilvl}\nmax_zero = \"unlinked\""),
        "disposition = \"exact\"\nlands = \"ilvl{bounds}\"\nfields = [\"ilvl\"]\nmax_zero = \"no_bound\"".to_string(),
        format!("{sockets}\nmax_zero = \"bound\""),
        "shape = \"minmax\"\ndisposition = \"exact\"\nlands = \"ilvl{bounds} sockets>=1\"\nfields = [\"ilvl\", \"sockets\"]\nmax_zero = \"maximum_alone\"".to_string(),
    ] {
        assert_eq!(refused(one(&body)), CatalogueError::MaxZero(key()), "{body}");
    }
    let c = catalogue::catalogue().unwrap();
    for (key, read) in [
        ("socket_filters.sockets", Some(MaxZero::NoBound)),
        ("misc_filters.quality", Some(MaxZero::MaximumAlone)),
        ("socket_filters.links", Some(MaxZero::Unlinked)),
        ("misc_filters.ilvl", None),
    ] {
        assert_eq!(c.row(key).unwrap().max_zero, read, "{key}");
    }
    // a value read under prefixes is a row landing one term of `{value}`
    // alone, each prefix a word; the map Base's row carries the two
    let base = "disposition = \"exact\"\nlands = \"base={value}\"\nfields = [\"base\"]";
    assert_eq!(
        Catalogue::parse(&one(&format!("{base}\nprefixes = [\"Blighted \"]")))
            .unwrap()
            .rows()[0]
            .prefixes,
        ["Blighted "]
    );
    for body in [
        format!("{base}\nprefixes = [\" \"]"),
        "disposition = \"exact\"\nlands = \"(name={value} or base={value})\"\nfields = [\"name\", \"base\"]\nprefixes = [\"Blighted \"]".to_string(),
        "shape = \"minmax\"\ndisposition = \"exact\"\nlands = \"ilvl{bounds}\"\nfields = [\"ilvl\"]\nprefixes = [\"Blighted \"]".to_string(),
        "disposition = \"exact\"\nprefixes = [\"Blighted \"]".to_string(),
    ] {
        assert_eq!(refused(one(&body)), CatalogueError::Prefixes(key()), "{body}");
    }
    assert_eq!(
        c.row("query.type.map").unwrap().prefixes,
        ["Blighted ", "Blight-ravaged "]
    );
    for broken in [
        "version = 1\n".to_string(),
        one("disposition = \"exact\"\nwhat = 1"),
        format!("{HEAD}[[row]]\ndisposition = \"exact\"\n"),
    ] {
        assert!(
            matches!(refused(broken.clone()), CatalogueError::Parse(_)),
            "{broken}"
        );
    }
}

/// C119 (what an ambiguous clause risks; retired, its rule and reason at
/// `trade_translate.rs`): an other reading is an ambiguous row's alone, its placeholders
/// the ones the translation fills — a `lands` placeholder, the clause's
/// `{term}`, never inside quotes — and a
/// `lands` may not write a reading's own.
#[test]
fn c119_an_other_reading_is_an_ambiguous_rows_alone() {
    let refused = |text: String| Catalogue::parse(&text).unwrap_err();
    let key = || "a.b".to_string();
    let one = |body: &str| format!("{HEAD}{}", row("a.b", body));
    let ambiguous =
        "disposition = \"ambiguous\"\nnote = \"n\"\nsays = \"s\"\nlands = \"ilvl{bounds}\"";
    let read = Catalogue::parse(&one(&format!(
        "{ambiguous}\nother = \"({{term}}) or ilvl{{bounds}} {{inside}} {{outside}}\""
    )))
    .unwrap();
    assert!(read.rows()[0].other.is_some());
    assert_eq!(
        refused(one(
            "disposition = \"exact\"\nlands = \"ilvl{bounds}\"\nother = \"({term}) or true()\""
        )),
        CatalogueError::OtherNotAmbiguous(key())
    );
    assert_eq!(
        refused(one(&format!("{ambiguous}\nother = \"{{term}} {{least}}\""))),
        CatalogueError::UnknownPlaceholder {
            key: key(),
            placeholder: "least".to_string()
        }
    );
    // a weighted sum is each stat's value, a scourge line among them, and
    // no reading leaves a line of one out
    assert_eq!(
        refused(one(&format!("{ambiguous}\nother = \"{{without}}\""))),
        CatalogueError::UnknownPlaceholder {
            key: key(),
            placeholder: "without".to_string()
        }
    );
    // a stat's value takes its forms below nothing from its text, and no
    // reading leaves a line of one out
    assert_eq!(
        refused(one(&format!(
            "{ambiguous}\nother = \"({{term}}) -{{forms}}\""
        ))),
        CatalogueError::UnknownPlaceholder {
            key: key(),
            placeholder: "forms".to_string()
        }
    );
    assert_eq!(
        refused(one(&format!(
            "{ambiguous}\nother = 'typeline~\"{{term}}\"'"
        ))),
        CatalogueError::QuotedPlaceholder {
            key: key(),
            placeholder: "term".to_string()
        }
    );
    assert_eq!(
        refused(one(&format!("{ambiguous}\nother = \" \""))),
        CatalogueError::Empty {
            key: key(),
            what: "other reading"
        }
    );
    assert_eq!(
        refused(one(
            "disposition = \"ambiguous\"\nnote = \"n\"\nsays = \"s\"\nlands = \"ilvl{bounds} {term}\""
        )),
        CatalogueError::UnknownPlaceholder {
            key: key(),
            placeholder: "term".to_string()
        }
    );
}
