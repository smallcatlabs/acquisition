//! The reference: a [`resolve`] that makes each item's listing in its own
//! loop, asking no [`Frame`](super::Frame) — the text the maker was drawn
//! from, verbatim — with every helper the maker's text changed kept here
//! as it reads without it: the tab helpers over a [`TabSnapshot`], and
//! `listing`, whose manual side, relation and effective price the maker
//! makes in its own `judged`; and `effective` with its `unseen`, as they
//! read a game side's own fields before the module's took a place's
//! [`Visibility`](super::Visibility). Where the maker's rule changes, the
//! reference takes the new rule in its own text, read off those fields
//! and whether its own loop knows the game can speak at the place
//! (`seen`): a text the game may state where that is not known leaves the
//! price unresolved, in `listing`, `relate`, `effective` and the count by
//! game statement. So the two share no rule the maker rewrote; the rows'
//! index and the manual side's walk are the module's own, which neither
//! side changed. The property holds the two
//! to one report. Retired once nothing is asked of the reference.

use super::*;

/// How a tab sits in the stash (the store's rule: a parent that is a
/// folder makes a folder child; any other parent makes a substash).
#[derive(Clone, Copy, PartialEq, Eq)]
enum TabKind {
    Folder,
    Top,
    FolderChild,
    Substash,
}

struct TabInfo<'a> {
    tab: &'a TabSnapshot,
    kind: TabKind,
    target: PriceTarget,
    /// The manual side's walk from this tab up (C70): itself, then its
    /// parent tab (a substash), then the folder.
    chain: Vec<PriceTarget>,
    /// The tab whose name and `public` the game side reads (C80).
    game_tab: Option<&'a TabSnapshot>,
}

fn tab_infos<'a>(tabs: &'a [TabSnapshot], realm: Realm) -> Vec<TabInfo<'a>> {
    let by_id: HashMap<&str, &TabSnapshot> = tabs.iter().map(|t| (t.id.as_str(), t)).collect();
    let tab_target = |id: &str| PriceTarget::Tab {
        realm,
        id: id.into(),
    };
    tabs.iter()
        .map(|tab| {
            let parent = tab.parent.as_deref().map(|p| (p, by_id.get(p).copied()));
            let kind = if acquisition_store::is_folder_type(&tab.r#type) {
                TabKind::Folder
            } else {
                match parent {
                    None => TabKind::Top,
                    Some((_, Some(p))) if acquisition_store::is_folder_type(&p.r#type) => {
                        TabKind::FolderChild
                    }
                    Some(_) => TabKind::Substash,
                }
            };
            let (target, chain, game_tab) = match kind {
                TabKind::Substash => {
                    let (parent_id, parent_tab) = parent.unwrap_or(("", None));
                    let target = PriceTarget::Substash {
                        realm,
                        parent: parent_id.into(),
                        id: tab.id.clone(),
                    };
                    let mut chain = vec![target.clone(), tab_target(parent_id)];
                    if let Some(folder) = parent_tab.and_then(|p| p.parent.as_deref()) {
                        chain.push(tab_target(folder));
                    }
                    (target, chain, parent_tab)
                }
                TabKind::FolderChild => {
                    let target = tab_target(&tab.id);
                    let mut chain = vec![target.clone()];
                    if let Some((folder, _)) = parent {
                        chain.push(tab_target(folder));
                    }
                    (target, chain, Some(tab))
                }
                TabKind::Top => (tab_target(&tab.id), vec![tab_target(&tab.id)], Some(tab)),
                TabKind::Folder => (tab_target(&tab.id), vec![tab_target(&tab.id)], None),
            };
            TabInfo {
                tab,
                kind,
                target,
                chain,
                game_tab,
            }
        })
        .collect()
}

fn is_public(tab: &TabSnapshot) -> bool {
    tab.metadata
        .get("public")
        .and_then(serde_json::Value::as_bool)
        == Some(true)
}

/// The tab half of a game side: the C80 tab's name read as a tab name,
/// and its `public`, not known where no listing of the tab was received.
/// The name is a statement only when the tab is known public (C81),
/// residue where it is known not public, and neither where not known.
fn tab_game_side(info: &TabInfo<'_>, table: &CurrencyTable) -> GameSide {
    let substash_name = (info.kind == TabKind::Substash).then(|| info.tab.name.clone());
    let mut side = GameSide {
        reading: GamePrice::None,
        source: None,
        note: None,
        tab: None,
        tab_name: None,
        substash_name,
        public: None,
        residue: false,
        note_unread: false,
    };
    if let Some(t) = info.game_tab {
        let reading = game_side::read(Source::TabName, &t.name, table);
        let listed = t.listed_at.is_some() || t.listed_response.is_some();
        let public = listed.then(|| is_public(t));
        if speaks(&reading) {
            match public {
                Some(true) => {
                    side.reading = reading.clone();
                    side.source = Some(Source::TabName);
                }
                Some(false) => side.residue = true,
                None => {}
            }
        }
        side.tab = Some(t.id.clone());
        side.tab_name = Some(Reading {
            text: t.name.clone(),
            reading,
        });
        side.public = public;
    }
    side
}

/// The note in front of the tab half: one that speaks is the statement
/// where the site sees it and residue where it does not.
fn with_note(
    mut side: GameSide,
    seen: Option<bool>,
    note: Option<&str>,
    note_unread: bool,
    table: &CurrencyTable,
) -> GameSide {
    side.note_unread = note_unread;
    if let Some(text) = note {
        let reading = game_side::read(Source::Note, text, table);
        if speaks(&reading) {
            match seen {
                Some(true) => {
                    side.reading = reading.clone();
                    side.source = Some(Source::Note);
                }
                Some(false) => side.residue = true,
                None => {}
            }
        }
        side.note = Some(Reading {
            text: text.into(),
            reading,
        });
    }
    side
}

/// A subject's listing, where `seen` says whether the game side can
/// speak at its place: known to at a public tab, known not to at a tab
/// known not public or a character, and not known elsewhere.
fn listing(
    subject: Subject,
    chain: &[PriceTarget],
    rows: &Rows,
    game: GameSide,
    seen: Option<bool>,
    basis: Basis,
) -> Listing {
    let (manual, unreadable) = manual_side(chain, rows);
    let (relation, why) = relate(
        manual.as_ref().map(|m| &m.value),
        unreadable.as_ref(),
        &game.reading,
        seen.is_none() && (game.note_unread || says(&game.note) || says(&game.tab_name)),
    );
    let effective = effective(
        chain,
        manual.as_ref(),
        unreadable.as_ref(),
        &game,
        &subject.target,
        seen,
    );
    let why = if game.note_unread {
        format!("{why}; the note cannot be read")
    } else {
        why
    };
    let manual_problem =
        unreadable.map(|u| format!("the row on {} cannot be read: {}", u.target, u.why));
    Listing {
        subject,
        chain: chain.to_vec(),
        manual,
        manual_problem,
        game,
        relation,
        why,
        effective,
        basis,
    }
}

/// Whether a text is there and reads as a price or `skip`.
fn says(text: &Option<Reading>) -> bool {
    text.as_ref().is_some_and(|t| speaks(&t.reading))
}

/// The relation and its sentence, `unknown` where the game would speak
/// were the tab public and whether it is is not known.
fn relate(
    manual: Option<&Buyout>,
    unreadable: Option<&Unreadable>,
    game: &GamePrice,
    unknown: bool,
) -> (Relation, String) {
    let unread = |tail: &str| match unreadable {
        Some(u) => format!("the row on {} cannot be read{tail}", u.target),
        None => format!("no row applies{tail}"),
    };
    let nothing = if unknown {
        "whether the game states its text is not known"
    } else {
        "the game states nothing"
    };
    match (manual, game) {
        (None, GamePrice::None) => (Relation::None, unread(&format!(" and {nothing}"))),
        (Some(m), GamePrice::None) => (Relation::ManualOnly, format!("by hand: {m}; {nothing}")),
        (None, g) => (Relation::GameOnly, format!("in game: {g}; {}", unread(""))),
        (Some(m), g) => {
            let agree = match (m, g) {
                (Buyout::Exact(a), GamePrice::Exact(b)) => a == b,
                (Buyout::Negotiable(a), GamePrice::Negotiable(b)) => a == b,
                (Buyout::Skip, GamePrice::Skip) => true,
                _ => false,
            };
            if agree {
                (Relation::Agree, format!("by hand and in game: {g}"))
            } else {
                (Relation::Conflict, format!("by hand: {m}; in game: {g}"))
            }
        }
    }
}

/// Why a text that speaks is no statement, where one is, read off the
/// game side's own fields: residue, or a text left aside under no
/// source.
fn unseen(game: &GameSide) -> Option<&'static str> {
    let left_aside = game.source.is_none()
        && [&game.note, &game.tab_name]
            .into_iter()
            .flatten()
            .any(|text| speaks(&text.reading));
    match (game.residue, left_aside) {
        (true, _) => Some("the price text in game is not where the index can see it"),
        (false, true) => Some(
            "no listing of the tab was received, so whether the index sees its price text is not known",
        ),
        (false, false) => None,
    }
}

/// The effective price (C81), read off a game side's own fields and
/// `seen`: where the game can speak or that is not known, the text it
/// would state were the tab public (the note, where it speaks or cannot
/// be read, else the tab name, where it speaks) stands at its level, and
/// is a statement only at a public tab whose note was read; elsewhere it
/// decides nothing where it would win.
fn effective(
    chain: &[PriceTarget],
    manual: Option<&ManualSide>,
    unreadable: Option<&Unreadable>,
    game: &GameSide,
    subject: &PriceTarget,
    seen: Option<bool>,
) -> Effective {
    let level_of = |t: &PriceTarget| chain.iter().position(|c| c == t).unwrap_or(chain.len());
    let game_from: Option<PriceTarget> = if seen == Some(false) {
        None
    } else if game.note_unread || says(&game.note) {
        Some(subject.clone())
    } else if says(&game.tab_name) {
        let id = game.tab.clone().unwrap_or_default();
        chain
            .iter()
            .find(|t| matches!(t, PriceTarget::Tab { id: i, .. } if *i == id))
            .cloned()
    } else {
        None
    };
    let certain = match seen {
        Some(true) => !game.note_unread,
        Some(false) => true,
        None => false,
    };
    let game_level = game_from.as_ref().map(level_of);
    let from_manual = |m: &ManualSide, why: String| Effective {
        kind: m.value.kind().into(),
        price: m.value.price().cloned(),
        side: Some(Side::Manual),
        from: Some(m.from.clone()),
        why,
    };
    let from_game = |why: String| Effective {
        kind: game.reading.kind().into(),
        price: game.reading.price().cloned(),
        side: Some(Side::Game),
        from: game_from.clone(),
        why,
    };
    let level_word = |t: &PriceTarget| match t {
        PriceTarget::Item { .. } => "item",
        PriceTarget::Substash { .. } => "substash",
        PriceTarget::Tab { .. } => "tab",
        PriceTarget::Character { .. } => "character",
    };
    // A row that cannot be read is a statement of unknown content: if it
    // could beat the game's statement, nothing is decided here.
    if let Some(u) = unreadable {
        let ul = level_of(&u.target);
        let could_decide = match game_level {
            None => true,
            Some(gl) => ul < gl,
        };
        if could_decide {
            return Effective {
                kind: "unresolved".into(),
                price: None,
                side: None,
                from: Some(u.target.clone()),
                why: format!(
                    "unresolved: the row on {} cannot be read ({}) and would decide{}",
                    u.target,
                    u.why,
                    if game_level.is_some() && certain {
                        " over the game's less specific statement"
                    } else {
                        ""
                    }
                ),
            };
        }
    }
    if let Some(gl) = game_level.filter(|_| !certain)
        && manual.is_none_or(|m| gl <= level_of(&m.from))
    {
        let why = if seen == Some(true) {
            format!(
                "unresolved: the note on {subject} cannot be read (it is no string) and would decide"
            )
        } else {
            let cause = if game.tab_name.is_some() {
                "no listing of the tab was received"
            } else if game.substash_name.is_some() {
                "the parent tab is not on record"
            } else {
                "the tab is not on record"
            };
            let what = match &game_from {
                Some(from) if !game.note_unread && !says(&game.note) => {
                    format!("the name of {from}")
                }
                _ => format!("the note on {subject}"),
            };
            let unread = if game.note_unread {
                "; if it is, the note still cannot be read (it is no string)"
            } else {
                ""
            };
            format!(
                "unresolved: {cause}, so whether the game states {what} is not known; a refresh of the realm's stash list may say whether the tab is public{unread}"
            )
        };
        return Effective {
            kind: "unresolved".into(),
            price: None,
            side: None,
            from: game_from,
            why,
        };
    }
    let game_level = if certain { game_level } else { None };
    match (manual, game_level) {
        (None, None) => Effective {
            kind: "none".into(),
            price: None,
            side: None,
            from: None,
            why: match unseen(game) {
                Some(unseen) => format!("nothing applies: {unseen}"),
                None => "nothing applies".into(),
            },
        },
        (Some(m), None) => from_manual(
            m,
            if let Some(unseen) = unseen(game) {
                format!("{} by hand (row on {}); {unseen}", m.value, m.from)
            } else {
                format!(
                    "{} by hand (row on {}); the game states nothing",
                    m.value, m.from
                )
            },
        ),
        (None, Some(_)) => from_game(match unreadable {
            Some(u) => format!(
                "{} in game: the game wins against the row on {}, readable or not, at its level",
                game.reading, u.target
            ),
            None => format!("{} in game; no row applies", game.reading),
        }),
        (Some(m), Some(gl)) => {
            let ml = level_of(&m.from);
            let gf = game_from.clone().unwrap_or_else(|| subject.clone());
            if ml < gl {
                from_manual(
                    m,
                    format!(
                        "{} by hand: the row on the {} is more specific than the game's {} name",
                        m.value,
                        level_word(&m.from),
                        level_word(&gf)
                    ),
                )
            } else if gl < ml {
                from_game(format!(
                    "{} in game: the {} is more specific than the row on the {}",
                    game.reading,
                    match game.source {
                        Some(Source::Note) => "note".to_string(),
                        _ => format!("{} name", level_word(&gf)),
                    },
                    level_word(&m.from)
                ))
            } else {
                from_game(format!(
                    "{} in game: the game wins a tie with the row on the {}",
                    game.reading,
                    level_word(&m.from)
                ))
            }
        }
    }
}

/// Resolve the listing state of one snapshot: every subject's two sides
/// and relation, the row accounting, the counts. Pure — the snapshot and
/// the shipped currency table in, the report out; the only failures are
/// a table this build cannot load and a realm word it does not know.
pub fn resolve(snapshot: &PricingSnapshot) -> Result<ListingReport, ListingError> {
    let table = currency::table().map_err(ListingError::Currency)?;
    let realm = Realm::parse(&snapshot.realm).ok_or_else(|| ListingError::UnknownRealm {
        realm: snapshot.realm.clone(),
    })?;
    let rows = index_rows(&snapshot.buyouts, &snapshot.unreadable_buyouts, realm);
    let tabs = tab_infos(&snapshot.tabs, realm);
    let tab_by_id: HashMap<&str, &TabInfo<'_>> =
        tabs.iter().map(|i| (i.tab.id.as_str(), i)).collect();
    let character_by_id: HashMap<&str, &CharacterSnapshot> = snapshot
        .characters
        .iter()
        .map(|c| (c.id.as_str(), c))
        .collect();

    let mut listings =
        Vec::with_capacity(tabs.len() + snapshot.characters.len() + snapshot.items.len());
    let mut counts = Counts::default();
    for info in &tabs {
        let subject = Subject {
            target: info.target.clone(),
            name: info.tab.name.clone(),
            type_line: String::new(),
            stack_size: None,
            tab_type: Some(info.tab.r#type.clone()),
            location: None,
            container: None,
            socketed_in: None,
            x: None,
            y: None,
            inventory_id: None,
            index: info.tab.idx,
            league_unknown: false,
        };
        let game = tab_game_side(info, table);
        // A name that reads as a price, public or not: the owner's
        // remove-only tabs are the case, and the public
        // count beside it says how many the index can see.
        if info.kind != TabKind::Folder
            && info.kind != TabKind::Substash
            && game
                .tab_name
                .as_ref()
                .is_some_and(|t| t.reading.price().is_some())
        {
            counts.priced_tabs += 1;
            if game.public == Some(true) {
                counts.priced_tabs_public += 1;
            }
        }
        if info.kind != TabKind::Folder
            && info.kind != TabKind::Substash
            && game
                .tab_name
                .as_ref()
                .is_some_and(|t| matches!(t.reading, GamePrice::Invalid { .. }))
        {
            counts.invalid_tab_names += 1;
        }
        let basis = Basis {
            response: info.tab.listed_response,
            at: info.tab.listed_at,
            at_age: None,
        };
        let seen = game.public;
        listings.push(listing(subject, &info.chain, &rows, game, seen, basis));
    }
    for c in &snapshot.characters {
        let subject = character_subject(c);
        let chain = [subject.target.clone()];
        let game = GameSide {
            reading: GamePrice::None,
            source: None,
            note: None,
            tab: None,
            tab_name: None,
            substash_name: None,
            public: None,
            residue: false,
            note_unread: false,
        };
        let basis = Basis {
            response: c.listed_response,
            at: c.listed_at,
            at_age: None,
        };
        listings.push(listing(subject, &chain, &rows, game, Some(false), basis));
    }
    counts.containers = listings.len();
    for item in &snapshot.items {
        let own = PriceTarget::Item {
            id: item.id.clone(),
        };
        let (location, chain, game, seen) = if item.location_kind == "character" {
            let location = PriceTarget::Character {
                id: item.location_id.clone(),
            };
            let chain = vec![own, location.clone()];
            let game = with_note(
                GameSide {
                    reading: GamePrice::None,
                    source: None,
                    note: None,
                    tab: None,
                    tab_name: None,
                    substash_name: None,
                    public: None,
                    residue: false,
                    note_unread: false,
                },
                Some(false),
                item.note.as_deref(),
                item.note_unread,
                table,
            );
            (location, chain, game, Some(false))
        } else {
            match tab_by_id.get(item.location_id.as_str()) {
                Some(info) => {
                    let mut chain = Vec::with_capacity(info.chain.len() + 1);
                    chain.push(own);
                    chain.extend(info.chain.iter().cloned());
                    let side = tab_game_side(info, table);
                    let seen = side.public;
                    let game = with_note(side, seen, item.note.as_deref(), item.note_unread, table);
                    (info.target.clone(), chain, game, seen)
                }
                None => {
                    // The snapshot's items are at its tabs by construction;
                    // an item that is not is reported, never dropped.
                    let location = PriceTarget::Tab {
                        realm,
                        id: item.location_id.clone(),
                    };
                    let chain = vec![own, location.clone()];
                    let game = with_note(
                        GameSide {
                            reading: GamePrice::None,
                            source: None,
                            note: None,
                            tab: None,
                            tab_name: None,
                            substash_name: None,
                            public: None,
                            residue: false,
                            note_unread: false,
                        },
                        None,
                        item.note.as_deref(),
                        item.note_unread,
                        table,
                    );
                    (location, chain, game, None)
                }
            }
        };
        let league_unknown = item.location_kind == "character"
            && character_by_id
                .get(item.location_id.as_str())
                .is_some_and(|c| c.league.is_none());
        let subject = item_subject(item, location, league_unknown);
        let basis = Basis {
            response: item.seen_response,
            at: Some(item.last_seen),
            at_age: None,
        };
        let l = listing(subject, &chain, &rows, game, seen, basis);
        counts.items += 1;
        if league_unknown {
            counts.league_unknown += 1;
        }
        *counts
            .by_relation
            .entry(l.relation.to_string())
            .or_default() += 1;
        let statement = if seen.is_none() && (says(&l.game.note) || says(&l.game.tab_name)) {
            "unresolved"
        } else {
            l.game.reading.kind()
        };
        *counts
            .by_game_statement
            .entry(statement.to_string())
            .or_default() += 1;
        if l.game
            .note
            .as_ref()
            .is_some_and(|n| matches!(n.reading, GamePrice::Invalid { .. }))
        {
            counts.invalid_notes += 1;
        }
        if GameText::InvalidTabName.holds(&l.game) {
            counts.invalid_tab_name_items += 1;
        }
        if l.game.reading.price().is_some() {
            counts.game_priced += 1;
        }
        if l.manual.as_ref().is_some_and(|m| m.inherited) {
            counts.inherited += 1;
        }
        *counts
            .by_effective
            .entry(l.effective.side_word().to_string())
            .or_default() += 1;
        if l.game.residue {
            counts.residue += 1;
        }
        listings.push(l);
    }
    for relation in Relation::ALL {
        counts.by_relation.entry(relation.to_string()).or_default();
    }
    for side in ["game", "manual", "none", "unresolved"] {
        counts.by_effective.entry(side.into()).or_default();
    }

    // C162: the report's non-folder containers, each with its own last
    // fetch (a container's basis is its listing, never its fetch)
    let places: Vec<(FetchedLocation, Option<i64>)> = tabs
        .iter()
        .filter(|info| info.kind != TabKind::Folder)
        .map(|info| {
            let at = FetchedLocation {
                kind: "stash".into(),
                id: info.tab.id.clone(),
                name: location_name(&info.tab.name),
                realm: snapshot.realm.clone(),
                league: Some(snapshot.league.clone()),
            };
            (at, info.tab.fetched_at)
        })
        .chain(snapshot.characters.iter().map(|c| {
            let at = FetchedLocation {
                kind: "character".into(),
                id: c.id.clone(),
                name: location_name(&c.name),
                realm: snapshot.realm.clone(),
                league: c.league.clone(),
            };
            (at, c.fetched_at)
        }))
        .collect();

    let mut accounting = rows.accounting;
    let subjects: std::collections::BTreeSet<&PriceTarget> =
        listings.iter().map(|l| &l.subject.target).collect();
    for (target, row) in &rows.by_target {
        if subjects.contains(target) {
            accounting.applied += 1;
        } else {
            accounting.unmatched.push(row.side(target, false));
        }
    }
    accounting.counted();

    let header = ReportHeader {
        schema: LISTING_SCHEMA,
        account_uuid: snapshot.account_uuid.clone(),
        account_name: snapshot.account_name.clone(),
        realm,
        league: snapshot.league.clone(),
        taken_at: snapshot.taken_at,
        taken_at_age: None,
        stash_listing_fetched_at_age: None,
        character_listing_fetched_at_age: None,
        stash_listing: snapshot.stash_listing,
        character_listing: snapshot.character_listing,
        note_parser_version: NOTE_PARSER_VERSION,
        currency_table_version: CURRENCY_TABLE_VERSION,
    };
    Ok(ListingReport {
        facts: Facts::of(&places, &header.bases()),
        header,
        counts,
        rows: accounting,
        listings,
    })
}

mod property {
    use super::*;
    use proptest::prelude::*;
    use serde_json::{Value, json};

    /// Texts a tab name or a note may carry: prices of each shape, `skip`,
    /// what reads as invalid, and free text.
    const TEXTS: [&str; 9] = [
        "~price 3 chaos",
        "~b/o 1/2 divine",
        "~skip",
        "~price",
        "Dump",
        "",
        "~price 5 nonsense",
        "~b/o 2 chaos",
        "~price 1.5 exalted",
    ];
    const TYPES: [&str; 5] = [
        "PremiumStash",
        "Folder",
        "MapStash",
        "UniqueStash",
        "QuadStash",
    ];

    fn metadata(public: u8) -> Value {
        match public {
            0 => Value::Null,
            1 => json!({ "public": true }),
            2 => json!({ "public": false }),
            _ => json!({ "public": "yes" }),
        }
    }

    /// A tab as a listing gave it, or — `public` past the listing's four
    /// flags — one fetched before any listing of it was received, whose
    /// store row carries no listing and so no metadata.
    fn tab(i: usize, parent: Option<usize>, r#type: usize, name: usize, public: u8) -> TabSnapshot {
        let listed = public < 4;
        TabSnapshot {
            id: format!("t{i}"),
            parent: parent.map(|p| format!("t{p}")),
            name: TEXTS[name].into(),
            r#type: TYPES[r#type].into(),
            idx: Some(i as i64),
            listed_at: listed.then_some(100),
            listed_response: listed.then_some(2),
            fetched_at: (i.is_multiple_of(2) || !listed).then_some(110),
            metadata: if listed {
                metadata(public)
            } else {
                Value::Null
            },
            item_count: 0,
        }
    }

    fn character(i: usize, league: bool) -> CharacterSnapshot {
        CharacterSnapshot {
            id: format!("c{i}"),
            name: format!("Exile{i}"),
            league: league.then(|| "Standard".to_string()),
            class: None,
            listed_at: Some(100),
            listed_response: Some(3),
            fetched_at: Some(120),
            listed: Value::Null,
            fetched: Value::Null,
        }
    }

    /// An item at a tab or a character of the frame, or at one of an id it
    /// does not hold; its note read, unread or absent.
    fn item(k: usize, character: bool, at: usize, note: Option<Option<usize>>) -> ItemSnapshot {
        ItemSnapshot {
            id: format!("i{k}"),
            location_kind: if character { "character" } else { "stash" }.into(),
            location_id: if character {
                format!("c{at}")
            } else {
                format!("t{at}")
            },
            container: Some("items".into()),
            socketed_in: None,
            name: String::new(),
            type_line: "Imperial Bow".into(),
            stack_size: None,
            x: Some(k as i64),
            y: Some(0),
            note: note.flatten().map(|n| TEXTS[n].to_string()),
            note_unread: note == Some(None),
            inventory_id: Some("Stash1".into()),
            inventory_id_unread: false,
            seen_response: Some(7),
            last_seen: 120,
        }
    }

    /// A row's address on every link a chain has — an item, a substash, a
    /// tab or folder, a character — and on another realm's tab, a key
    /// that does not read and a scope nobody knows.
    fn address(kind: u8, a: usize, b: usize) -> (String, String) {
        match kind {
            0 => ("item".into(), format!("i{a}")),
            1 => ("tab".into(), format!("pc/t{a}")),
            2 => ("substash".into(), format!("pc/t{b}/t{a}")),
            3 => ("character".into(), format!("c{a}")),
            4 => ("tab".into(), format!("xbox/t{a}")),
            5 => ("tab".into(), "pc".into()),
            _ => ("box".into(), format!("i{a}")),
        }
    }

    /// A row's value: each shape the kind reads, one a newer build wrote,
    /// and one it refuses.
    fn value(kind: u8) -> Value {
        match kind {
            0 => json!({ "version": 1, "type": "exact", "amount": "3", "currency": "chaos" }),
            1 => json!({ "version": 1, "type": "negotiable", "amount": "2", "currency": "divine" }),
            2 => json!({ "version": 1, "type": "no_price" }),
            3 => json!({ "version": 1, "type": "skip" }),
            4 => json!({ "version": 99, "type": "skip" }),
            _ => json!({ "version": 1, "type": "ignore" }),
        }
    }

    fn row((scope, key): (String, String), value: Value, revision: i64) -> AnnotationRow {
        AnnotationRow {
            scope,
            key,
            kind: "buyout".into(),
            value,
            revision,
            created_at: 50,
            created_at_age: None,
            updated_at: 60,
            updated_at_age: None,
            written_via: "test".into(),
            actor: None,
        }
    }

    fn snapshot() -> impl Strategy<Value = PricingSnapshot> {
        let tabs = prop::collection::vec(
            (
                prop::option::of(0usize..8),
                0..TYPES.len(),
                0..TEXTS.len(),
                0u8..5,
            ),
            0..7,
        );
        let characters = prop::collection::vec(any::<bool>(), 0..4);
        let items = prop::collection::vec(
            (
                any::<bool>(),
                0usize..8,
                prop::option::of(prop::option::of(0..TEXTS.len())),
            ),
            0..14,
        );
        let rows = prop::collection::vec((0u8..7, 0usize..14, 0usize..8, 0u8..6), 0..10);
        let unread = prop::collection::vec((0u8..7, 0usize..14, 0usize..8), 0..3);
        let realm = prop::sample::select(vec!["pc", "pc", "pc", "xbox", "nowhere"]);
        (tabs, characters, items, rows, unread, realm).prop_map(
            |(tabs, characters, items, rows, unread, realm)| PricingSnapshot {
                account_uuid: "u-1".into(),
                account_name: None,
                realm: realm.into(),
                league: "Standard".into(),
                taken_at: 200,
                stash_listing: None,
                tabs: tabs
                    .into_iter()
                    .enumerate()
                    .map(|(i, (parent, t, name, public))| tab(i, parent, t, name, public))
                    .collect(),
                character_listing: None,
                characters: characters
                    .into_iter()
                    .enumerate()
                    .map(|(i, league)| character(i, league))
                    .collect(),
                items: items
                    .into_iter()
                    .enumerate()
                    .map(|(k, (at_character, at, note))| item(k, at_character, at, note))
                    .collect(),
                buyouts: rows
                    .into_iter()
                    .enumerate()
                    .map(|(n, (kind, a, b, v))| row(address(kind, a, b), value(v), n as i64))
                    .collect(),
                unreadable_buyouts: unread
                    .into_iter()
                    .enumerate()
                    .map(|(n, (kind, a, b))| {
                        let (scope, key) = address(kind, a, b);
                        UnreadableRow {
                            scope,
                            key,
                            kind: "buyout".into(),
                            revision: 100 + n as i64,
                            fault: "key must be a string at line 1 column 2".into(),
                        }
                    })
                    .collect(),
            },
        )
    }

    /// The case the property must reach whatever its seed: an item whose
    /// note cannot be read in a public tab whose name prices, where the
    /// note would decide over the tab (C81), beside one in a private tab
    /// of the same name, whose name is residue and decides nothing.
    #[test]
    fn an_unread_note_in_a_public_priced_tab_is_answered_as_the_reference() {
        let snap = PricingSnapshot {
            account_uuid: "u-1".into(),
            account_name: None,
            realm: "pc".into(),
            league: "Standard".into(),
            taken_at: 200,
            stash_listing: None,
            tabs: vec![tab(0, None, 0, 0, 1), tab(1, None, 0, 0, 2)],
            character_listing: None,
            characters: Vec::new(),
            items: vec![item(0, false, 0, Some(None)), item(1, false, 1, Some(None))],
            buyouts: Vec::new(),
            unreadable_buyouts: Vec::new(),
        };
        let reference = resolve(&snap).expect("the reference resolves");
        assert_eq!(super::super::resolve(&snap).expect("resolves"), reference);
        let kinds: Vec<&str> = reference
            .listings
            .iter()
            .filter(|l| matches!(l.subject.target, PriceTarget::Item { .. }))
            .map(|l| l.effective.kind.as_str())
            .collect();
        assert_eq!(kinds, ["unresolved", "none"], "the case is the one meant");
    }

    /// The other case it must reach: a tab no listing was received for,
    /// named like a price, holding a ring noted like a price, one whose
    /// note cannot be read, and one with no note under a hand row on it:
    /// the first two unresolved by the tab's visibility, the third
    /// decided by its row.
    #[test]
    fn price_text_in_a_tab_never_listed_is_answered_as_the_reference() {
        let snap = PricingSnapshot {
            account_uuid: "u-1".into(),
            account_name: None,
            realm: "pc".into(),
            league: "Standard".into(),
            taken_at: 200,
            stash_listing: None,
            tabs: vec![tab(0, None, 0, 0, 4)],
            character_listing: None,
            characters: Vec::new(),
            items: vec![
                item(0, false, 0, Some(Some(0))),
                item(1, false, 0, Some(None)),
                item(2, false, 0, None),
            ],
            buyouts: vec![row(address(0, 2, 0), value(0), 1)],
            unreadable_buyouts: Vec::new(),
        };
        let reference = resolve(&snap).expect("the reference resolves");
        assert_eq!(super::super::resolve(&snap).expect("resolves"), reference);
        let kinds: Vec<&str> = reference
            .listings
            .iter()
            .filter(|l| matches!(l.subject.target, PriceTarget::Item { .. }))
            .map(|l| l.effective.kind.as_str())
            .collect();
        assert_eq!(
            kinds,
            ["unresolved", "unresolved", "exact"],
            "the case is the one meant"
        );
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(512))]

        /// The listing state asked of each item through its frame is the
        /// reference's, report for report: over tabs, substashes, folders
        /// and their children, characters with and without a league,
        /// items with notes read, unread and absent and at places the
        /// frame does not hold, rows on every link of a chain and rows
        /// that do not read.
        #[test]
        fn the_frame_answers_each_item_as_the_reference_resolve(snap in snapshot()) {
            prop_assert_eq!(super::super::resolve(&snap), resolve(&snap));
        }
    }
}
