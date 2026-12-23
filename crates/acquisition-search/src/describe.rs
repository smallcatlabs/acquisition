//! `--describe` (C97: the closed lists are printed here): the language as
//! this build knows it — fields, what a line has, what has a value, how
//! terms compose, operators, closed value sets, slots, computed values,
//! what a count takes, what explains an answer, what is not built, and the
//! limits it states (C102). An entry is a name, a line and, where one
//! teaches, an example — every construct has a case in
//! `tests/language.toml` — the language on one page, so that a person, an
//! agent and the parser's round-trip test read the same thing and nobody
//! invents notation. Shapes bind; flag and key names are the builder's, and
//! this prints them. Every example printed is a query this build binds, or
//! a key a count takes (`tests/surface_faults.rs`, `tests/counts.rs`), and
//! every word an entry is named by can be asked for alone. Printed from the
//! binder's own tables, so it cannot say a name the binder refuses. The
//! category ids are rows of their own (`category.rs`): each with the site's
//! text for it and what makes it hold, printed whole and beside the field
//! `category`. The trade catalogue is a block of its own (C113;
//! `trade/catalogue.rs`): every clause a site search can carry, its status
//! and the text it becomes, printed whole and where `trade` is named; the
//! index names it in one line. Read at two densities (C53 as amended):
//! nothing named is the index, every entry by its name, its kind and
//! [`one_line`], and `all` the whole, on every surface and in every format.

use serde::Serialize;

use crate::answer::PLACE_ORDER_WORDS;
use crate::bind::{self, ITEM_FLAGS, Kind, LINE_FLAGS, NOT_BUILT, NotBuilt, SOURCES, Thing};
use crate::error::{ErrorKind, LanguageError, Offered, SearchError};

#[derive(Debug, Clone, Serialize)]
pub struct Describe {
    /// Each pattern asked (`~` and at least one character more): what it
    /// matched and whether its matches stand whole or at one line; present
    /// only where a pattern was asked.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub patterns: Vec<Matched>,
    pub fields: Vec<Named>,
    /// What `line( … )` takes inside.
    pub line: Vec<Named>,
    /// What `linked( … )` takes inside (C101; `sockets.rs`).
    pub linked: Vec<Named>,
    /// What a comparison, a sum or `--sort` consumes.
    pub values: Vec<Named>,
    /// How terms are put together.
    pub composition: Vec<Named>,
    pub operators: Vec<Named>,
    pub slots: Vec<Named>,
    /// `pseudo.<name>`: every named total with its definition, then the
    /// derived fields (C94, C101; `pseudo.rs`).
    pub computed: Vec<Named>,
    /// The totals table's version and source (C106's clause (c)), or why
    /// it does not load: in every answer, narrowed or whole (C53: an
    /// answer's keys only grow), and the section `totals` names.
    pub totals: String,
    /// What `--count`, `--cross` and `--sum` take (C95, C97).
    pub counts: Vec<Named>,
    /// What says why an answer is what it is: `--explain`, `--context`
    /// and `show --against`.
    pub explain: Vec<Named>,
    /// An answer's keys, in the order an answer prints them, and what
    /// each counts ([`answer_keys`]): the anatomy a frontend's tool text
    /// carried, read on demand beside the language.
    pub answer: Vec<Named>,
    /// Every category id with the site's text for it and what makes it
    /// hold (C106; `category.rs`): printed whole, and beside the field
    /// `category` where that is named.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<crate::category::Described>,
    /// The trade catalogue (C113; `trade/catalogue.rs`): every clause a
    /// site search can carry, with what `--trade` makes of it — printed
    /// whole, and where `trade` is named.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade: Option<TradeCatalogue>,
    /// In the index alone, where the catalogue is named by its count of
    /// rows and read whole by its name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_rows: Option<usize>,
    pub not_built: Vec<NotBuilt>,
    pub limits: Vec<Limit>,
    /// How to go on from a reading at one line an entry: in the index
    /// alone, in words that name entries and lists and never a
    /// frontend's flag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

/// The sections of the whole answer, by the keys it is serialised under,
/// in the struct's order: each can be asked for alone and answers with
/// its own key filled (`tests/surface_faults.rs`). The MCP's `describe`
/// lists them from here.
pub const SECTIONS: [&str; 16] = [
    "fields",
    "line",
    "linked",
    "values",
    "composition",
    "operators",
    "slots",
    "computed",
    "totals",
    "counts",
    "explain",
    "answer",
    "categories",
    "trade",
    "not_built",
    "limits",
];

#[derive(Debug, Clone, Serialize)]
pub struct Named {
    pub name: String,
    /// `text`, `number`, `closed set`, `id`, `flag`.
    pub kind: &'static str,
    pub what: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub examples: Vec<&'static str>,
}

/// The trade catalogue as `--describe trade` prints it: what an answer's
/// report of a translation says ([`trade_report`]), then its version, the
/// stat table's beside it, and a row per clause.
#[derive(Debug, Clone, Serialize)]
pub struct TradeCatalogue {
    /// The report an answer carries in `query.trade`, key by key: the
    /// words that tell a translation's fidelity from the site's items.
    pub report: Vec<Named>,
    pub version: u32,
    /// The stat table's version: the capture its ids and texts are from.
    pub stats: String,
    pub rows: Vec<TradeRow>,
}

/// One clause of a site search: its key as the query object spells it,
/// the site's label, its status when it runs, the text it becomes — with
/// the placeholders the catalogue's header defines — and what it says,
/// as the report says it, and its other reading, where it has one, whose
/// stake an answer counts (C119); the row's note, its evidence, is the
/// catalogue file's.
#[derive(Debug, Clone, Serialize)]
pub struct TradeRow {
    pub key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    pub status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lands: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub says: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other: Option<String>,
}

fn trade_catalogue() -> Result<TradeCatalogue, LanguageError> {
    let defect = |e: String| LanguageError::new(ErrorKind::Trade, e);
    let catalogue = crate::trade::catalogue::catalogue().map_err(|e| defect(e.to_string()))?;
    let stats = crate::trade::stats::table().map_err(|e| defect(e.to_string()))?;
    Ok(TradeCatalogue {
        report: trade_report(),
        version: catalogue.version(),
        stats: stats.version().to_string(),
        rows: catalogue
            .rows()
            .iter()
            .map(|row| TradeRow {
                key: row.key.clone(),
                text: row.text.clone(),
                status: row.disposition.word(),
                lands: row.lands.clone(),
                says: row.says.clone(),
                other: row.other.clone(),
            })
            .collect(),
    })
}

/// One limit of the digest's register, in its wording (C102). The
/// register numbers each (`S12` the veiled line's, `S52` a line's, `S53`
/// the class's, `S107` an unknown line's, `S177` league of origin's,
/// `S178` legacy's); the number is the builders' and never printed (C116).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Limit {
    pub said: &'static str,
}

/// A veiled line's limit (S12), which a veiled line in `show` carries.
pub const VEILED: &str = "a veiled line says that a prefix or a suffix is veiled, `Veiled Prefix` or `Veiled Suffix`, and never which mod it is; a value query never matches it";

/// A line's limit (S52), which the `template` entry carries.
pub const AS_DISPLAYED: &str = "a line is matched as displayed text and value; which mods made it is not known and never guessed";

/// The limits this build can meet (`search/DIGEST.md`, "Limits
/// register"), in the register's words.
pub const LIMITS: &[Limit] = &[
    Limit { said: VEILED },
    Limit { said: AS_DISPLAYED },
    Limit {
        said: "an item's class is a derivation the search owns — read from its base by the class table, never a fact GGG gives — and an item the table cannot class is undecided with its reason",
    },
    Limit {
        said: crate::answer::S107,
    },
    Limit {
        said: "league of origin is not a fact the search holds; a derivation from league-specific mods or first-seen is offered as a derivation, never as the answer",
    },
    Limit {
        said: "legacy is the user's knowledge; the search finds what the user names and never says whether the game can still produce it",
    },
];

/// Each order word `sort` takes ([`crate::answer::ORDER_WORDS`]), by its
/// word and what it orders by, and its direction each way.
fn order_words() -> String {
    crate::answer::ORDER_WORDS
        .iter()
        .map(|word| {
            format!(
                "`{}` ({}; with `desc`, {}): {}",
                word.word,
                word.said(false),
                word.said(true),
                word.describe,
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// An answer's keys, in the order an answer prints them, each with the
/// fact a reader of the answer needs of it, here rather than in the MCP's
/// `search` text (`acquisition-mcp/tests/search_tools.rs` reads them
/// here). A key nested in another is named by its path.
/// `tests/surface_faults.rs` holds every key an answer prints to an entry
/// here.
pub fn answer_keys() -> Vec<Named> {
    let key = |name: &str, what: &str| named(name, "key", what);
    vec![
        key(
            "query",
            "the text as understood, and its tree; a trade site search's report is `query.trade`, which the trade section explains",
        ),
        key(
            "set_aside",
            "under the corpus context, the query typed beside it: read, set aside, and counted nowhere",
        ),
        key(
            "scope",
            "what was searched: account (`uuid`, `name`, and `selector`, the words the request named it by, which each request and command the answer holds repeats), realm, `items` every live item in scope before any term — under membership all and removed `items` counts the live and `removed` the removed, whichever were searched — and what was and was not fetched: `fetched` counts the tabs, their pages and the characters fetched, `oldest_fetch` and `newest_fetch` the earliest and the latest of their last fetches in scope, each named in `oldest_fetch_location` and `newest_fetch_location` (`kind`, `id`, `name`, `realm`, `league`; the first in the store's order on a tie), the matches' own under `total`, where a row's `place.fetched_at` is its own, and `list_seen` when the oldest of the lists the scope reads was last seen: under `places`, the lists naming them; else under a query fixing one league a list names, that league's tab list and the realm's character list, otherwise every list of the realm. A time is seconds since 1970, UTC; beside each stand its words as an age, under the time's name and `_age` (`oldest_fetch_age`: `45s ago`, `12m ago`, `5h ago`, `9d ago`, or `never`), made when the answer was. `places`: those the request named, searched alone with their pages, every count theirs; `places_not_held`: those not held",
        ),
        key(
            "scope.never_fetched",
            "`never_fetched` counts the tabs, their pages and the characters a listing names and no fetch has filled, and no answer says what they hold, a count of none or of many",
        ),
        key(
            "scope.never_fetched_by_type",
            "`never_fetched_by_type` is the same by tab type, a character's `character`: each type that has a location never fetched, its `tabs` every location of the type, `fetched` how many of them were and `never` how many were not, and `items` the live items at every location of the type, fetched or not, counted as `tabs` counts a type, over the scope's realm in every league, or its `places`, whatever the query asks, since what a never-fetched location holds is unknown; `tabs` lists a league's tabs",
        ),
        key(
            "scope.never_fetched_leagues",
            "`never_fetched_leagues` names the leagues holding a never-fetched tab, the most first; characters never fetched are counted by type under `never_fetched_by_type`",
        ),
        key(
            "scope.tables_game",
            "`tables_game` is the game the reference tables were exported from, as their header writes it; its release is its first two numbers",
        ),
        key(
            "scope.store_games",
            &format!(
                "`store_games` lists, for each realm of the scope the tables name, the newest release its live characters state, the only place GGG states its game: `realm`, `version` as GGG wrote it, and `fetched_at` with its `_age`, the most recently fetched character of that release; empty where no character was fetched. Where an entry's release is not the tables', the text prints under the total, opening `on <realm>: ` over several realms, with `{{r}}` the tables' release and `{{s}}` the entry's: a store ahead, \"{}\"; a store behind, \"{}\". No count or truth value changes with either",
                crate::answer::STORE_AHEAD,
                crate::answer::STORE_BEHIND
            ),
        ),
        key(
            "total",
            "the matches: `matched`, and `undecided` the items the query could not decide, with why in `undecided_reasons`; `places` the locations the matches sit in, each once; `oldest_fetch` and `newest_fetch`, each with its `_age` and `_location` as under `scope`, the earliest and the latest of those locations' last fetches — the locations' fetches, not a removed item's last sighting — and `list_seen` when the oldest of the lists that name those locations was last seen; where no matched location was fetched, `oldest_fetch` and `newest_fetch` are null and their `_age` and `_location` absent, while `list_seen` and its `_age` stand, and where nothing matched every one of them is absent and `places` is 0",
        ),
        key(
            "before",
            "where a request is sent back with the `count` it was printed with, and the `counted_at` basis it came from: where the count has moved since",
        ),
        key(
            "rows",
            "id, name, base, rarity, place by name and id — a tab's page with no name of its own has `name` null and its tab in `parent` — with the cell the item sits in (`place.cell`, GGG's x and y, in a tab or an inventory) and when that place was last fetched (`place.fetched_at`, in words `place.fetched_at_age`), and under membership all and removed when the item left (`removed_at`, in words `removed_at_age`); what the trade site's search of a seller's items shows of the item, `site` (`search` or `none`), or `site_undecided`, why that is not established, never both, and neither on a removed item's row; and the lines each term touched with their values, the term named by its `path` in `terms`, never the item's body, which is `show`; and `values`, the item's number for each of `view.rows.values` in that order, what it is, or why it has none; under `item`, a line's `value` and each `number_fields` key are texts `sort` takes; under an order word, `order_status` `incomplete` where what it orders by was not read, a price, and the row stands last",
        ),
        key(
            "view",
            &format!(
                "the view as it ran: rows, the default, ten where no limit is given, sorted by the value named, or where none is {PLACE_ORDER_WORDS}, an item with no cell there after those with one, by id (`none` names that order too) — each row carrying `values`, the ones named or the default list (`values_from_query`), the ones the query compares and then `stack`, a stackable item's count, where a match carries one, at most 12 with a value's sort among them, the query's past them counted in `values_left_out`; counts, a table for each key and no rows, a sum's `value` over the items that have the value and its `lacking` counting the items without it, which add nothing; cross, one crossed table of two keys; explain, the total with one node forced true and forced false, the node named by its path as `terms[].path` gives it. A key is one entry of `keys`: a terminal's list `line:resist,life` is [\"line:resist\", \"line:life\"], and a comma inside an entry is part of its text; the counts section lists the keys. A sort's value is a field (reqlevel), a computed value (pseudo.total_res), a line's number (line(\"# to maximum Life\").arg1) or a sum, of one line (`sum(\"# to maximum Life\")`), spanning every source unless `source=` names one, or of several values (`sum(pseudo.total_fire_res, 2*stack)`); an item that lacks it is last, ascending or descending. An order word is a sort and no value: it joins no row's values, `values` refuses it, ties stand as they lie, and `desc` turns it round — {}",
                order_words()
            ),
        ),
        key(
            "unmatched_leagues",
            "the leagues of `scope.leagues` no match is in, beside a counts table or a cross keyed by `league`: they have no bucket, since a bucket is a value a matching item holds; absent where every league in scope has one",
        ),
        key(
            "view.rows.next",
            "rows past the limit are counted in `view.rows.left_out`, and `view.rows.next` is the request for the rows after: send it back whole",
        ),
        key(
            "zero",
            "in place of rows when the total is zero: `zero.offers`, requests to send instead, each sent back as printed",
        ),
        key(
            "terms",
            "for each term how many items matched, failed, lacked the thing or were undecided — each term alone over every item in scope, never over the matches, which are `total`; a pattern term's `resolved` is what it matched there, its `rest.denominator` `scope`",
        ),
        key(
            "basis",
            "what the answer was computed from: its `intent` is the revision of the account's hand-written prices and sync policy, which every write to either moves",
        ),
        key(
            "snapshot_at_age",
            "when the facts the answer read were last written (`basis.snapshot.at`), in words at the answer's time: the basis is the answer's identity and carries none, nor does the copy `view.rows.next` sends back, whose time this is",
        ),
        key(
            "before_snapshot_at_age",
            "the same for a `before`'s `counted_at`: when the facts the route was counted at were last written",
        ),
        key(
            "request",
            "a count holds the request that returns exactly its members where a next step hangs on it — what is undecided, what holds only together, what a key could not place (`none`, `undecided`), what an ambiguous trade clause's other reading adds or drops, and each term's matched where nothing matched — with `denominator`, what the request searches: the scope, never the share the count is of; every other count is its number alone, and routes asks for every count's. Any request an answer holds is sent back as printed",
        ),
    ]
}

/// What an answer's `query.trade` reports of a site search's translation,
/// key by key, opening the trade section before the catalogue's rows.
pub fn trade_report() -> Vec<Named> {
    let key = |name: &str, what: &str| named(name, "key", what);
    vec![
        key(
            "query.trade",
            "a site search — its URL, its id or its query JSON as a string, or the query JSON as an object (PoE1) — translated with no network to the text a person would type, and reported: every clause with its status — exact, ambiguous, unsupported, listing_only, disabled; an exact one with a term of its own its `at`, `term` and `path` alone, any other — a sum's filter, a group, a clause not exact — the site's filter and what the catalogue says of it. A URL's realm is the scope; an id or JSON takes a realm as a text does, and a `league` beside the JSON's `query` is a term, as a URL's league is; `defences: \"displayed\"` beside it reads the four defence filters as the item stands, where the site reads them at 20 % quality; in PoE2 those four, Damage per Second and Physical DPS are read at the item's own quality whatever is asked",
        ),
        key("remainder", "the clauses that did not run"),
        key(
            "link",
            "the site's search page for the search, for a person to open (nothing here opens or checks one), written from the query object as asked, its league and the realm it ran in: `url`, with `left_out`, what stands beside the query that the site cannot be asked — `defences` where the displayed reading was asked, `sort`, any other key — and `notes`: a clause not run here runs there, and a search that names no status takes the site's own; or `none`, why there is none — no league, every realm or PoE2, a link too long to be read back. A query typed in the language has no trade report, and no link",
        ),
        key(
            "fidelity",
            "how far the text is the site's search: exact, ambiguous where a clause ran as the site may not read it, or partial where the remainder is not empty, the answer then not the site's search. Never how far the items are the site's: the answer is over the items the store has fetched, priced or not — what it never fetched is `scope.never_fetched` — and what the site's item search shows of each item is its `site`",
        ),
        key(
            "other",
            "an ambiguous clause whose other reading is known carries `other`: that reading, and the items in scope it `adds` and `drops` against the query as run",
        ),
    ]
}

fn named(name: &str, kind: &'static str, what: &str) -> Named {
    Named {
        name: name.to_string(),
        kind,
        what: what.to_string(),
        values: Vec::new(),
        examples: Vec::new(),
    }
}

/// The totals a player asks for most, by their names under `computed`:
/// what the fields' `pseudo.<total>` lists.
const ASKED_MOST: [&str; 11] = [
    "pseudo.total_life",
    "pseudo.total_energy_shield",
    "pseudo.total_mana",
    "pseudo.total_res",
    "pseudo.total_ele_res",
    "pseudo.total_fire_res",
    "pseudo.total_cold_res",
    "pseudo.total_lightning_res",
    "pseudo.total_chaos_res",
    "pseudo.total_all_attributes",
    "pseudo.increased_movement_speed",
];

/// The description for the list as typed, every frontend's one reader of
/// it (C46): nothing named is the index (`index`, C53 as amended), `all`
/// the whole, and otherwise the entries named, whole — a field, `line`, a
/// line's attribute, `is`, `has`, an operator, a slot word (`arg7` is
/// one), a word of composition, a block by its name, a category by its
/// id. An unknown name is an authoring error with the near ones offered.
pub fn describe(names: &[String]) -> Result<Describe, SearchError> {
    let mut fields: Vec<Named> = bind::fields()
        // the socket words' fields are one entry, `sockets.<word>`
        .filter(|f| !matches!(f.thing, Thing::SocketColour(_)))
        .map(|f| {
            let (kind, values) = match f.kind {
                Kind::Text => ("text", Vec::new()),
                Kind::Number => ("number", Vec::new()),
                Kind::Handle => ("id", Vec::new()),
                Kind::Presence => ("flag", Vec::new()),
                Kind::Closed(list) => ("closed set", list().to_vec()),
            };
            // the class prints its definition and its source version
            // (C106's clause (c)); a table that does not load says so
            let (what, examples) = match f.thing {
                Thing::Class => (
                    match crate::class::table() {
                        Ok(table) => table.definition(),
                        Err(e) => {
                            format!("{} — the table this build ships does not load: {e}", f.what)
                        }
                    },
                    vec![
                        "class:ring",
                        "class=Rings",
                        "class:sword",
                        "undecided(class)",
                    ],
                ),
                // the category prints its definition and its tables'
                // sources and versions, as the class does
                Thing::Category => (
                    match crate::category::tables() {
                        Ok(tables) => tables.definition(),
                        Err(e) => {
                            format!("{} — the tables this build ships do not load: {e}", f.what)
                        }
                    },
                    vec![
                        "category=armour",
                        "category=\"accessory.ring\"",
                        "category:beast",
                        "(category=armour or category=accessory)",
                        "-has:category",
                        "undecided(category)",
                    ],
                ),
                Thing::ReqLevel => (f.what.to_string(), vec!["reqlevel=..30", "-has:reqlevel"]),
                Thing::Sockets => (f.what.to_string(), vec!["sockets>=5", "-has:sockets"]),
                Thing::Links => (f.what.to_string(), vec!["links=6", "-has:links"]),
                Thing::Price => (
                    f.what.to_string(),
                    vec!["has:priced", "-has:priced", "undecided(priced)"],
                ),
                Thing::PriceAmount => (
                    f.what.to_string(),
                    vec!["price.amount>=5", "price.amount=1..10"],
                ),
                Thing::PriceCurrency => (
                    f.what.to_string(),
                    vec!["price.currency=chaos", "price.currency:div"],
                ),
                Thing::PriceLot => (f.what.to_string(), vec!["price.lot>=2", "-has:price.lot"]),
                Thing::PriceSide => (
                    f.what.to_string(),
                    vec!["price.side=game", "price.side=manual"],
                ),
                Thing::Tab => (f.what.to_string(), vec!["tab:dump", "tab=\"Tier 1\""]),
                Thing::TabType => (
                    f.what.to_string(),
                    vec!["tab.type=MapStash", "tab.type:map", "-has:tab.type"],
                ),
                Thing::TabPublic => (
                    f.what.to_string(),
                    vec!["tab.public=true", "tab.public=false", "-has:tab.public"],
                ),
                Thing::TabRemoveOnly => (f.what.to_string(), vec!["tab.remove_only=false"]),
                // each reason the rule leaves it undecided, in the words a
                // row says it (C117, `price.rs`)
                Thing::Site => (
                    format!(
                        "{}. It is undecided, with its reason, where the answer is not established; the reasons it can be undecided: {}",
                        f.what,
                        crate::price::site_reasons().join("; ")
                    ),
                    vec![
                        "site=search -has:priced",
                        "site=none has:priced",
                        "undecided(site)",
                    ],
                ),
                Thing::Text => (
                    f.what.to_string(),
                    vec!["text:life", "text~\"^Item Level\""],
                ),
                Thing::Name => (
                    f.what.to_string(),
                    vec!["name:kaom", "name=\"Kaom's Heart\"", "name~\"^Kaom\""],
                ),
                Thing::Typeline => (f.what.to_string(), vec!["typeline:staunching"]),
                Thing::Base => (f.what.to_string(), vec!["base=\"Divine Life Flask\""]),
                Thing::Frame => (f.what.to_string(), vec!["frame=gem"]),
                Thing::Ilvl => (
                    f.what.to_string(),
                    vec!["ilvl>=84", "ilvl=80..84", "ilvl=..84"],
                ),
                // a property field prints its row's definition and the
                // table's version (`properties.rs`, C114)
                Thing::Property(field) => (f.what.to_string(), field.examples()),
                _ => (f.what.to_string(), Vec::new()),
            };
            Named {
                values,
                examples,
                ..named(f.name, kind, &what)
            }
        })
        .collect();
    // the totals are computed values, listed whole under `computed`; the
    // fields name the ones a player asks for most, so the description a
    // reader starts from reaches them (#382)
    fields.push(Named {
        values: ASKED_MOST.to_vec(),
        examples: vec!["pseudo.total_life>=90", "pseudo.total_res>=80"],
        ..named(
            "pseudo.<total>",
            "number",
            "a total the trade site names as a pseudo stat, counted over the item's lines: the ones asked for most are listed here, and describe `computed` lists every one with what it counts",
        )
    });
    let letters = crate::sockets::SOCKET_WORDS
        .iter()
        .map(|s| format!("{} {}", s.word, s.letter))
        .collect::<Vec<_>>()
        .join(", ");
    fields.push(Named {
        values: crate::sockets::words(),
        examples: vec!["sockets.red>=2", "sockets.abyssal>=1"],
        ..named(
            "sockets.<word>",
            "number",
            &format!(
                "how many sockets of one kind the item has, over every link group; GGG's letter for the word ({letters}), so a resonator's socket (DV) counts in `sockets` and under no word"
            ),
        )
    });
    fields.push(Named {
        values: ITEM_FLAGS.to_vec(),
        examples: vec!["is:corrupted", "-is:identified"],
        ..named(
            "is",
            "flag",
            "every yes the item's body says, as GGG spells it; `-is:` is no, silence is any",
        )
    });
    fields.push(Named {
        values: bind::fields()
            .map(|f| f.name)
            .filter(|n| !matches!(*n, "text" | "id"))
            .collect(),
        examples: vec!["has:note", "-has:name"],
        ..named(
            "has",
            "flag",
            "presence; absence only when all that could hold the thing was readable",
        )
    });
    let line = vec![
        Named {
            examples: vec![
                "line(\"# to maximum Life\" arg1>=90)",
                "line(template:resistance is:fractured)",
                "line(template~\"^Adds\")",
            ],
            ..named(
                "template",
                "text",
                &format!(
                    "the displayed line with each number a #, the sign in the number — a + typed before a #, as the game and the trade site write a line, is spelling and is dropped; a bare \"T\" means template=\"T\". A mod displayed over several rows is one line: `=` names it by its whole text, a row break written \\n, or by any one of its rows, and named by a row its numbers are that row's; `:` and `~` test the whole text, and there a pattern's ^ and $ are the ends of that text. {}",
                    AS_DISPLAYED
                ),
            )
        },
        Named {
            values: SOURCES.to_vec(),
            examples: vec!["line(\"# to maximum Life\" source=explicit)"],
            ..named(
                "source",
                "closed set",
                "the array the line came in, without its `Mods`; hybrid is a vaal gem's base skill",
            )
        },
        Named {
            values: LINE_FLAGS.to_vec(),
            examples: vec!["line(template:life -is:crafted)"],
            ..named("is", "flag", "the flags the body sets on the line")
        },
    ];
    let linked = vec![
        Named {
            values: crate::sockets::words(),
            examples: vec!["linked(red>=3 green>=1)", "linked(blue>=2 or white>=1)"],
            ..named(
                &crate::sockets::words().join(" "),
                "number",
                "how many sockets of each word one link group holds, an abyssal socket a group of its own as GGG gives it; every count named holds together on one group",
            )
        },
        Named {
            examples: vec!["linked(size>=5 blue>=2)", "-has:links"],
            ..named(
                "size",
                "number",
                "how many sockets the link group holds; an item with no link group lacks every `linked( … )`",
            )
        },
    ];
    let values = vec![
        Named {
            examples: vec![
                "line(\"Adds # to # Cold Damage\").avg>=20",
                "\"# to maximum Life\">=90",
            ],
            ..named(
                "line(P).<slot>",
                "value",
                "one occurrence's number: a comparison on it means what it means inside the group, and `\"T\">=90` is its shorthand; `sort` takes it, the largest that satisfies P",
            )
        },
        Named {
            examples: vec![
                "sum(\"# to maximum Life\")>=90",
                "sum(line(template:resistance).arg1)>=60",
                "sum(pseudo.total_fire_res, 2*\"# to maximum Life\")>=150",
            ],
            ..named(
                "sum",
                "value",
                "a line's sum, or a sum of several values each counted alone: sum(\"T\"), sum(\"T\".<slot>) or sum(line(P).<slot>) is the item's sum of a slot over the occurrences P selects, exact in decimals; nothing sums to zero; with a possible contributor unread it is incomplete and its comparison undecided. sum(a, b …) adds several values, each term a number field, a computed value, a line's sum or a sum of several inside it, one level deep, under an optional weight written before it (2*, -1*, 0.5*; at most four whole digits and four decimals), each counted alone, so a line two terms select counts in each: sum(line(template:fire).arg1, line(template:cold).arg1) counts a fire and cold line twice, where sum(line(template:fire or template:cold).arg1) counts it once. A term the item lacks adds nothing; the sum is lacked where every term is, incomplete where one is open, and a product or a sum past ten whole digits, or needing more decimals than the search holds, leaves the item undecided, never rounded. A sum over lines a pattern selects is your arithmetic, never a reviewed total: a line naming all three elements counts once in it and three times in pseudo.total_res",
            )
        },
    ];
    let composition = vec![
        Named {
            examples: vec!["rarity=rare class:ring", "rarity=rare and class:ring"],
            ..named(
                "and",
                "composition",
                "whitespace or the word, at the level you are in; `a b or c` unparenthesised is an error showing both readings",
            )
        },
        Named {
            examples: vec!["class:ring or class:amulet"],
            ..named("or", "composition", "either")
        },
        Named {
            examples: vec!["-is:corrupted", "not has:note"],
            ..named(
                "not -",
                "composition",
                "the term is false; at a terminal a query that starts with - goes after --",
            )
        },
        Named {
            examples: vec!["(class:ring or class:amulet) rarity=rare"],
            ..named(
                "( )",
                "composition",
                &format!(
                    "grouping, and nothing else; a query nests at most {} deep, each `( )`, `not`, `holds( )` and `undecided( )` around a term one level",
                    crate::tree::MAX_DEPTH
                ),
            )
        },
        Named {
            examples: vec!["holds(rarity=rare, is:corrupted, has:note)>=2"],
            ..named(
                "holds",
                "composition",
                "how many of its queries hold: >=n, <=n, =n, =a..b",
            )
        },
        Named {
            examples: vec!["undecided(ilvl)", "undecided(\"# to maximum Life\">=90)"],
            ..named(
                "undecided",
                "composition",
                "true when a thing's value or a term's truth cannot be established on the item — something it needs was unread; always decided itself",
            )
        },
        named("true() false()", "composition", "always true, always false"),
    ];
    let operators = vec![
        named(
            ":",
            "operator",
            "contains, in any case; on a closed set, picks among its legal values",
        ),
        named(
            "=",
            "operator",
            "the whole value, in any case; with a..b, a number inside the range, a side may be blank",
        ),
        named(
            "~",
            "operator",
            "a pattern: Rust regex syntax, unanchored, any case unless it says (?-i); ^ and $ are the ends of one displayed string. Patterns are for words, comparisons for numbers",
        ),
        named(
            "> >= < <=",
            "operator",
            &format!(
                "a number against a number; a number in a query is {}",
                crate::exact::QUERY_RULE
            ),
        ),
    ];
    let slots = vec![
        named(
            "arg1 arg2 …",
            "slot",
            "every number of a template by position, counting from 1",
        ),
        named(
            "low high avg",
            "slot",
            "on a ranged line — a template with exactly one `# to #`: that pair, and their mean; avg also on a template of exactly two numbers, their mean",
        ),
    ];
    // a key is a field `has:` takes (`FieldDef::takes_has`), `priced`
    // apart: yes or no is no value to count by (`bind::bind_key`)
    let keys: Vec<&'static str> = bind::fields()
        .filter(|f| f.takes_has() && f.thing != Thing::Price)
        .map(|f| f.name)
        .chain(["line"])
        .collect();
    let counts = vec![
        Named {
            values: keys,
            examples: vec!["tab,league,rarity", "base", "line", "line:resist,life"],
            ..named(
                "count",
                "view",
                "the matches counted by each key, one table each, no rows: a field an item has or lacks — under `none` with none, `undecided` where it could not be read — or `line`, the vocabulary (every count has its route)",
            )
        },
        Named {
            examples: vec!["line:resist,life", "line~^adds", "line:life,~^adds"],
            ..named(
                "line:",
                "view",
                "the vocabulary narrowed: the templates the matching items carry whose text holds the words, ranked, with the term that selects each, its numbers' range, and its sources and flags; `line~` a pattern; the rest of the list is texts, one table each. Beside them, marked computed, the computed values whose name or own definition holds the words — a total's rows and its limit, never the rule of what no total reads, which every total's definition prints — and none under `line` alone, which `describe` names; each counts the matches that carry it, as `has:` of it asks",
            )
        },
        Named {
            examples: vec!["league,tab", "rarity,base"],
            ..named(
                "cross",
                "view",
                "one table of two fields: the cells that hold an item, each routed under both",
            )
        },
        Named {
            examples: vec![
                "stack",
                "ilvl",
                "sum(\"# to maximum Life\")",
                "sum(pseudo.total_res, 2*\"# to maximum Life\")",
            ],
            ..named(
                "sum",
                "value",
                "beside each count, one number of each item added: an item lacking it adds nothing and is counted beside the sum as lacking it, so the sum is over the items that have it; one unread leaves a subtotal marked incomplete, never a total",
            )
        },
    ];
    let explain = vec![
        named(
            "explain",
            "view",
            "one node of the query, named by its path: the root's matched and undecided counts as given, with the node forced true, and with it forced false, each beside its transformed query — the query with that one node replaced by true() or false() and nothing else changed, answered as any query is. A path is a term's as the terms block prints it (3), a group of terms', or a condition's inside line( … ) or linked( … ), numbered under its term as a group's children are (3.1); the conditions inside sum( … ) take none; a path the query lacks lists the query's nodes with their paths. Forced is literal, never removed and never a contribution: `a or b` on an item that holds both loses nothing when a is forced false. Counts and no rows: an error beside `count`, `cross`, `sum` or `sort`",
        ),
        Named {
            values: vec!["matches", "corpus"],
            ..named(
                "context",
                "scope",
                "what the answer is of: matches, the query's, as every answer is; corpus, the empty query over the same scope under any view — rows, a count, a crossed table — with the query typed read, printed on one line as set aside, and counted nowhere",
            )
        },
        named(
            "show against",
            "show",
            "beside one item, a query's canonical text, the root's outcome on the item and each node's — a term's `matched`, `failed`, `lacked` or `undecided`, a group's `match`, `no_match` or `undecided` — a term with what a row shows of it where it matched, what the item has where it failed, and the reason where it is undecided; at the basis the item was read at",
        ),
    ];
    let mut out = Describe {
        fields,
        line,
        linked,
        values,
        composition,
        operators,
        slots,
        computed: crate::pseudo::described(),
        totals: crate::pseudo::provenance(),
        counts,
        explain,
        answer: answer_keys(),
        categories: crate::category::tables()
            .map(|tables| tables.described())
            .unwrap_or_default(),
        patterns: Vec::new(),
        trade: Some(trade_catalogue()?),
        trade_rows: None,
        not_built: NOT_BUILT.to_vec(),
        limits: LIMITS.to_vec(),
        next: None,
    };
    if names.is_empty() {
        return Ok(index(out));
    }
    // a call is asked for as the language's refusals spell it, its `(`
    // (or `()`) after its name: `sum(` is `sum`, `true(` the entry whose
    // word is `true()`; an entry of several words is asked by its name
    // whole (`true() false()`). A pattern is `~` and at least one
    // character more; the bare `~` is the operator entry's own name.
    let (patterns, names): (Vec<&String>, Vec<&String>) =
        names.iter().partition(|name| pattern(name).is_some());
    // a flag as a terminal types it is the request's word it spells,
    // each one in the name, before any lookup, a built entry's or an
    // unbuilt one's: `show --against` is `show against`, `--rebind` is
    // `rebind` (C143: an entry is named by the request's word)
    let names: Vec<String> = names
        .into_iter()
        .map(|name| {
            name.strip_suffix("()")
                .or_else(|| name.strip_suffix('('))
                .filter(|call| !call.is_empty() && !call.contains(char::is_whitespace))
                .unwrap_or(name)
                .split_whitespace()
                .map(|word| word.strip_prefix("--").unwrap_or(word))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();
    let names = names.as_slice();
    // narrow to what was named: an entry answers to its name and to each
    // word of it, a computed value to its name without `pseudo.`, the
    // positional slots to any `arg<N>`, a block to its own
    let answers = |entry: &str, asked: &str| {
        entry.eq_ignore_ascii_case(asked)
            // a dotted entry answers to its head: `sockets.<word>` to `sockets`
            || entry
                .split_once('.')
                .is_some_and(|(head, _)| head.eq_ignore_ascii_case(asked))
            // and `sockets.<word>` to each socket word
            || (entry == "sockets.<word>"
                && asked
                    .split_once('.')
                    .is_some_and(|(head, word)| {
                        head.eq_ignore_ascii_case("sockets")
                            && crate::sockets::letter(word).is_some()
                    }))
            || entry
                .strip_prefix("pseudo.")
                .is_some_and(|name| name.eq_ignore_ascii_case(asked))
            || entry
                .split_whitespace()
                .any(|word| word != "…" && word.eq_ignore_ascii_case(asked))
            // a call's word answers to its name: `true()` to `true`
            || entry.split_whitespace().any(|word| {
                word.strip_suffix("()")
                    .is_some_and(|call| call.eq_ignore_ascii_case(asked))
            })
            || (entry.starts_with("arg1") && crate::tree::arg_index(asked).is_some())
    };
    // every section by its key, `pseudo` names the computed block, as
    // the namespace does, and `all` the whole
    let blocks = || SECTIONS.into_iter().chain(["pseudo", ALL]);
    // a category's id names its row (C106): every line the index prints
    // is askable by its name
    let ids: Vec<&'static str> = out.categories.iter().map(|c| c.id).collect();
    let an_id = |asked: &str| ids.iter().any(|id| id.eq_ignore_ascii_case(asked));
    let entries = |d: &Describe| -> Vec<String> {
        [
            &d.fields,
            &d.line,
            &d.linked,
            &d.values,
            &d.composition,
            &d.operators,
            &d.slots,
            &d.computed,
            &d.counts,
            &d.explain,
            &d.answer,
        ]
        .into_iter()
        .flatten()
        .map(|n| n.name.clone())
        .collect()
    };
    let all = entries(&out);
    for name in names {
        let known = blocks().any(|b| b.eq_ignore_ascii_case(name))
            || all.iter().any(|entry| answers(entry, name))
            || an_id(name);
        if !known {
            if let Some(unbuilt) = NOT_BUILT.iter().find(|n| {
                let construct = n.construct.trim_end_matches([':', '*', '.']);
                construct.eq_ignore_ascii_case(name)
                    || construct
                        .strip_prefix("pseudo.")
                        .is_some_and(|c| c.eq_ignore_ascii_case(name))
            }) {
                return Err(bind::not_built(unbuilt.construct).into());
            }
            let words: Vec<&str> = all
                .iter()
                .flat_map(|entry| entry.split_whitespace())
                .filter(|word| *word != "…")
                .chain(blocks())
                .collect();
            let near = bind::near(name, &words);
            return Err(LanguageError::new(
                ErrorKind::UnknownName,
                format!("`{name}` is nothing describe knows: {}", words.join(", ")),
            )
            .with_readings(near.into_iter().map(str::to_string).collect())
            .into());
        }
    }
    // each pattern over the language's entries, refused alone where it
    // compiles to nothing or matches nothing; its matches whole where
    // they are the store's count or fewer, else their lines
    let mut reach = Reach::of(&out);
    let mut matched = Vec::new();
    for asked in &patterns {
        let regex = bind::pattern_of("", pattern(asked).unwrap_or_default())?;
        let hit = Reach::matching(&out, &regex);
        let count = hit.count();
        if count == 0 {
            return Err(nothing_matched(asked));
        }
        let whole = count <= acquisition_store::bound::LISTED;
        reach.add(&hit, if whole { Density::Whole } else { Density::Line });
        matched.push(Matched {
            pattern: asked.to_string(),
            matched: count,
            whole,
        });
    }
    if names.iter().any(|asked| asked.eq_ignore_ascii_case(ALL)) {
        return Ok(out);
    }
    let wants = |block: &str, entry: &str| {
        names
            .iter()
            .any(|asked| asked.eq_ignore_ascii_case(block) || answers(entry, asked))
    };
    // a name reaches its entries whole, whatever a pattern says of them
    let wanted: [Vec<bool>; 11] = {
        let wanted = |block: &str, entries: &[Named], also: Option<&str>| -> Vec<bool> {
            entries
                .iter()
                .map(|n| wants(block, &n.name) || also.is_some_and(|b| wants(b, &n.name)))
                .collect()
        };
        [
            wanted("fields", &out.fields, None),
            wanted("line", &out.line, None),
            wanted("linked", &out.linked, None),
            wanted("values", &out.values, None),
            wanted("composition", &out.composition, None),
            wanted("operators", &out.operators, None),
            // a line's numbers are named by its slots
            wanted("slots", &out.slots, Some("line")),
            wanted("computed", &out.computed, Some("pseudo")),
            wanted("counts", &out.counts, None),
            wanted("explain", &out.explain, None),
            wanted("answer", &out.answer, None),
        ]
    };
    for (section, wanted) in reach.entries.iter_mut().zip(&wanted) {
        for (density, wanted) in section.iter_mut().zip(wanted) {
            if *wanted {
                *density = Density::Whole;
            }
        }
    }
    let named = |block: &str| names.iter().any(|asked| asked.eq_ignore_ascii_case(block));
    // the ids are the field's: printed where `category` is named, and
    // each row where its id is
    let every_id = named(crate::category::FIELD) || named("categories");
    for (density, c) in reach.categories.iter_mut().zip(&out.categories) {
        if every_id || an_asked_id(c.id, names) {
            *density = Density::Whole;
        }
    }
    reach.narrow(&mut out);
    if !named("trade") {
        out.trade = None;
    }
    if !named("not_built") {
        out.not_built.clear();
    }
    if !named("limits") {
        out.limits.clear();
    }
    if !matched.is_empty() {
        out.next = Some(sliced_next(&matched));
        out.patterns = matched;
    }
    Ok(out)
}

/// Whether one of `names` is the category id `id`, in any case.
fn an_asked_id(id: &str, names: &[String]) -> bool {
    names.iter().any(|asked| asked.eq_ignore_ascii_case(id))
}

/// The name that asks for the whole: every section, every entry whole.
pub const ALL: &str = "all";

/// What the index says of how to go on: an entry, a block, a pattern,
/// the whole.
const INDEX_NEXT: &str = "This is the index, each entry by its name and one line: name an entry for it whole (league, pseudo.total_res, accessory.ring), a block for every entry in it (computed, categories, trade), ~ and a pattern for the entries whose name or definition it matches (~resist), or all for everything whole.";

/// An entry's one line (C53, the index; C97): its definition up to the
/// first `: `, which every computed value's has after what it is and
/// before how it is computed. The rule the index applies to every entry,
/// and a frontend to an entry of its own.
pub fn one_line(what: &str) -> &str {
    what.split_once(": ").map_or(what, |(head, _)| head)
}

/// The eleven entry sections, each a list of [`Named`].
fn entries_mut(d: &mut Describe) -> [&mut Vec<Named>; 11] {
    [
        &mut d.fields,
        &mut d.line,
        &mut d.linked,
        &mut d.values,
        &mut d.composition,
        &mut d.operators,
        &mut d.slots,
        &mut d.computed,
        &mut d.counts,
        &mut d.explain,
        &mut d.answer,
    ]
}

/// An entry at one line: its name, its kind and its definition's first
/// line, no values and no examples.
fn cut(entry: &mut Named) {
    entry.what = one_line(&entry.what).to_string();
    entry.values.clear();
    entry.examples.clear();
}

/// The index (C53, a document read at two densities: the decision view
/// where nothing is named): the whole's every entry in the whole's order,
/// each at one line; each category by its id and the site's text; the
/// trade catalogue by its count of rows; what is not built and the limits
/// as the whole says them; and how to go on.
fn index(mut d: Describe) -> Describe {
    for section in entries_mut(&mut d) {
        section.iter_mut().for_each(cut);
    }
    for category in &mut d.categories {
        category.holds.clear();
    }
    d.trade_rows = d.trade.take().map(|trade| trade.rows.len());
    d.next = Some(INDEX_NEXT.to_string());
    d
}

/// One pattern of a list, as its answer reports it: the item as typed, how
/// many of the language's entries it matched, and whether they stand whole
/// (the store's count or fewer, `acquisition_store::bound::LISTED`) or at
/// one line each, counted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Matched {
    pub pattern: String,
    pub matched: usize,
    pub whole: bool,
}

/// A list item's pattern: what follows its `~`, where at least one
/// character does (the bare `~` is the operator's entry).
fn pattern(item: &str) -> Option<&str> {
    item.strip_prefix('~').filter(|rest| !rest.is_empty())
}

/// How densely an entry stands in an answer: absent, at one line, whole.
/// The denser wins where two items of a list reach one entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Density {
    Absent,
    Line,
    Whole,
}

/// What a list reaches of the whole: a density for each entry of the
/// eleven sections and for each category, in the whole's order.
struct Reach {
    entries: [Vec<Density>; 11],
    categories: Vec<Density>,
}

impl Reach {
    /// Nothing reached, over `d`'s entries.
    fn of(d: &Describe) -> Reach {
        Reach {
            entries: entries(d).map(|section| vec![Density::Absent; section.len()]),
            categories: vec![Density::Absent; d.categories.len()],
        }
    }

    /// What `regex` matches (C97, the `~` operator's reading): an entry by
    /// its name or its definition, each its own string, so `^` and `$`
    /// are the ends of one; a category by its id, its site text or what
    /// makes it hold. Never values, examples or the trade catalogue.
    fn matching(d: &Describe, regex: &regex::Regex) -> Reach {
        let hit = |yes: bool| if yes { Density::Whole } else { Density::Absent };
        Reach {
            entries: entries(d).map(|section| {
                section
                    .iter()
                    .map(|n| hit(regex.is_match(&n.name) || regex.is_match(&n.what)))
                    .collect()
            }),
            categories: d
                .categories
                .iter()
                .map(|c| {
                    hit(regex.is_match(c.id) || regex.is_match(&c.text) || regex.is_match(&c.holds))
                })
                .collect(),
        }
    }

    /// How many entries and categories are reached.
    fn count(&self) -> usize {
        self.entries
            .iter()
            .flatten()
            .chain(&self.categories)
            .filter(|d| **d != Density::Absent)
            .count()
    }

    /// `hit`'s reach added at `density`, the denser standing.
    fn add(&mut self, hit: &Reach, density: Density) {
        let both = self
            .entries
            .iter_mut()
            .flatten()
            .zip(hit.entries.iter().flatten())
            .chain(self.categories.iter_mut().zip(&hit.categories));
        for (mine, hit) in both {
            if *hit != Density::Absent {
                *mine = (*mine).max(density);
            }
        }
    }

    /// `d` narrowed to what is reached: each entry whole or at one line,
    /// the rest gone.
    fn narrow(self, d: &mut Describe) {
        for (section, reach) in entries_mut(d).into_iter().zip(self.entries) {
            *section = std::mem::take(section)
                .into_iter()
                .zip(reach)
                .filter_map(|(mut entry, density)| match density {
                    Density::Absent => None,
                    Density::Line => {
                        cut(&mut entry);
                        Some(entry)
                    }
                    Density::Whole => Some(entry),
                })
                .collect();
        }
        d.categories = std::mem::take(&mut d.categories)
            .into_iter()
            .zip(self.categories)
            .filter_map(|(mut c, density)| match density {
                Density::Absent => None,
                Density::Line => {
                    c.holds.clear();
                    Some(c)
                }
                Density::Whole => Some(c),
            })
            .collect();
    }
}

/// The eleven entry sections, read.
fn entries(d: &Describe) -> [&Vec<Named>; 11] {
    [
        &d.fields,
        &d.line,
        &d.linked,
        &d.values,
        &d.composition,
        &d.operators,
        &d.slots,
        &d.computed,
        &d.counts,
        &d.explain,
        &d.answer,
    ]
}

/// A pattern that matches nothing (C53, every nothing says which
/// nothing): named, with what a pattern reads and the index offered, the
/// way to the names a pattern could have found.
fn nothing_matched(asked: &str) -> SearchError {
    SearchError::Scope {
        kind: "unknown_name",
        message: format!(
            "`{asked}` matches nothing describe holds: a pattern reads each entry of the language by its name and its definition, and each category by its id, its text and what makes it hold"
        ),
        offers: vec![Offered::describing(
            Vec::new(),
            "the index, every entry by its name and one line",
        )],
    }
}

/// How to go on from a pattern's answer: an entry at one line by its name.
fn sliced_next(matched: &[Matched]) -> String {
    match matched.iter().any(|m| !m.whole) {
        true => format!(
            "A pattern matching more than {0} entries answers each at one line: name one for it whole, or narrow the pattern to {0} or fewer for them whole.",
            acquisition_store::bound::LISTED
        ),
        false => "Each entry a pattern matched is whole here; nothing named is the index, every entry by its name and one line.".to_string(),
    }
}

/// `--describe` as text, a function of the document it is given (C53):
/// an entry prints what the document holds of it — in the index one
/// line, its values and examples empty — and the index's trade line and
/// its last line, how to go on, print from the document's `trade_rows`
/// and `next`.
/// `--describe`'s values as one list, read as `--count`'s are: commas
/// part the names, and an item that starts with `~` and has more is a
/// pattern taking the rest of its value whole, so a pattern's own commas
/// reach the search crate; each `--describe` adds a list of its own.
pub fn describe_list(values: &[String]) -> Vec<String> {
    let mut names = Vec::new();
    for value in values {
        let mut rest = value.as_str();
        loop {
            if rest.len() > 1 && rest.starts_with('~') {
                names.push(rest.to_string());
                break;
            }
            match rest.split_once(',') {
                Some((name, after)) => {
                    names.push(name.to_string());
                    rest = after;
                }
                None => {
                    names.push(rest.to_string());
                    break;
                }
            }
        }
    }
    names
}

/// Whether a list asks for the totals table by its block's name: its head
/// stands alone where no computed value's head names it.
pub fn asks_totals(names: &[String]) -> bool {
    names.iter().any(|n| n.eq_ignore_ascii_case("totals"))
}
