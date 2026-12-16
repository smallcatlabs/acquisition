use super::*;
use serde_json::{Value, json};

fn tab(id: &str, parent: Option<&str>, name: &str, r#type: &str, metadata: Value) -> TabSnapshot {
    TabSnapshot {
        id: id.into(),
        parent: parent.map(str::to_string),
        name: name.into(),
        r#type: r#type.into(),
        idx: None,
        listed_at: Some(100),
        listed_response: Some(2),
        fetched_at: Some(110),
        metadata,
        item_count: 0,
    }
}

fn item(id: &str, kind: &str, location: &str, note: Option<&str>) -> ItemSnapshot {
    ItemSnapshot {
        id: id.into(),
        location_kind: kind.into(),
        location_id: location.into(),
        container: Some(
            if kind == "stash" {
                "items"
            } else {
                "equipment"
            }
            .into(),
        ),
        socketed_in: None,
        name: String::new(),
        type_line: "Imperial Bow".into(),
        stack_size: None,
        x: Some(0),
        y: Some(0),
        note: note.map(str::to_string),
        note_unread: false,
        inventory_id_unread: false,
        inventory_id: Some(
            if kind == "stash" {
                "Stash1"
            } else {
                "BodyArmour"
            }
            .into(),
        ),
        seen_response: Some(7),
        last_seen: 120,
    }
}

fn row(scope: &str, key: &str, value: Value, revision: i64) -> AnnotationRow {
    AnnotationRow {
        scope: scope.into(),
        key: key.into(),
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

fn exact(amount: &str, currency: &str) -> Value {
    json!({ "version": 1, "type": "exact", "amount": amount, "currency": currency })
}

/// The stash in miniature: a folder named like a price holding a
/// public priced tab, a plain tab, a public priced map tab with a
/// substash, an unpriced unique tab with a substash, one character.
/// C151 — a row the store could not parse is one kind of unreadable
/// with a row the buyout kind refuses: the item it names resolves unresolved,
/// so its public tab's price never wins past it (C81, the checklist's
/// "fall-through past an unreadable row"); the accounting lists it
/// with the parse fault as why, bounded as the status bounds every
/// list, under one total with the kind-refused rows; a row of another
/// realm counts there and names no subject.
#[test]
fn c151_a_row_the_store_could_not_parse_leaves_its_item_unresolved_and_is_accounted() {
    let unparsed = |scope: &str, key: &str, revision: i64| acquisition_store::UnreadableRow {
        scope: scope.into(),
        key: key.into(),
        kind: "buyout".into(),
        revision,
        fault: "key must be a string at line 1 column 2".into(),
    };
    let mut snap = snapshot();
    snap.buyouts.retain(|r| r.key != "i-plain");
    snap.unreadable_buyouts = vec![
        unparsed("item", "i-plain", 9), // above the public tab price
        unparsed("tab", "xbox/c9", 2),  // another realm
    ];
    let report = resolve(&snap).unwrap();
    let l = get(&report, &item_target("i-plain"));
    assert!(l.game.reading.price().is_some(), "the tab names a price");
    assert_eq!(l.effective.kind, "unresolved", "{}", l.effective.why);
    assert_eq!(l.effective.side, None);
    assert_eq!(
        l.manual_problem.as_deref(),
        Some("the row on item/i-plain cannot be read: key must be a string at line 1 column 2")
    );
    // Beside the rows the kind already refuses in this snapshot: one
    // accounting, one total.
    let base = resolve(&snapshot()).unwrap().rows;
    let rows = &report.rows;
    assert_eq!(rows.total, snap.buyouts.len() + 2, "every row counted once");
    assert_eq!(rows.unreadable_total, base.unreadable_total + 1);
    let mine = rows
        .unreadable
        .iter()
        .find(|p| p.key == "i-plain")
        .expect("the unparsed row is accounted");
    assert_eq!(
        (mine.scope.as_str(), mine.revision, mine.why.as_str()),
        ("item", 9, "key must be a string at line 1 column 2")
    );
    assert_eq!(rows.other_realm, base.other_realm + 1);
    // Eleven such rows: the status lists ten under the whole count.
    let mut snap = snapshot();
    snap.unreadable_buyouts = (0..11)
        .map(|n| unparsed("item", &format!("i-x{n}"), 1))
        .collect();
    let status = resolve(&snap).unwrap().status(false, 300);
    assert_eq!(
        (status.rows.unreadable.len(), status.rows.unreadable_total),
        (10, base.unreadable_total + 11)
    );
    assert_eq!(
        resolve(&snap)
            .unwrap()
            .status(true, 300)
            .rows
            .unreadable
            .len(),
        base.unreadable_total + 11
    );
}

fn snapshot() -> PricingSnapshot {
    let public = json!({ "public": true });
    PricingSnapshot {
        account_uuid: "u-1".into(),
        account_name: Some("tom".into()),
        realm: "pc".into(),
        league: "Standard".into(),
        taken_at: 200,
        stash_listing: Some(ListingBasis {
            response_id: 2,
            fetched_at: 100,
        }),
        tabs: vec![
            tab(
                "f1",
                None,
                "~price 9 chaos",
                "Folder",
                json!({ "folder": true }),
            ),
            tab(
                "c1",
                Some("f1"),
                "~price 3 chaos (A)",
                "PremiumStash",
                public.clone(),
            ),
            tab(
                "t1",
                None,
                "Dump",
                "PremiumStash",
                json!({ "colour": "ff0000" }),
            ),
            tab(
                "m1",
                None,
                "~price 1 divine (Remove-only)",
                "MapStash",
                public.clone(),
            ),
            tab(
                "s1",
                Some("m1"),
                "1 (Remove-only)",
                "MapStash",
                json!({ "items": 5, "map": {} }),
            ),
            tab("u1", None, "Uniques", "UniqueStash", Value::Null),
            tab(
                "s2",
                Some("u1"),
                "Belts",
                "UniqueStash",
                json!({ "items": 2 }),
            ),
        ],
        character_listing: Some(ListingBasis {
            response_id: 3,
            fetched_at: 101,
        }),
        characters: vec![CharacterSnapshot {
            id: "ch1".into(),
            name: "Exile".into(),
            league: Some("Standard".into()),
            listed_at: Some(101),
            listed_response: Some(3),
            fetched_at: Some(111),
            listed: json!({ "id": "ch1", "name": "Exile", "league": "Standard" }),
            fetched: json!({ "id": "ch1", "name": "Exile" }),
        }],
        items: vec![
            item("i-worn", "character", "ch1", Some("~b/o 2 divine")),
            item("i-exact", "stash", "c1", Some("~price 5 chaos")),
            item("i-plain", "stash", "c1", None),
            item("i-invalid", "stash", "c1", Some("~price  chaos")),
            item("i-fifty", "stash", "c1", Some("50")),
            item("i-skip", "stash", "c1", Some("~skip ")),
            item("i-dump", "stash", "t1", None),
            item("i-sub", "stash", "s1", None),
            item("i-sub2", "stash", "s2", None),
        ],
        unreadable_buyouts: Vec::new(),
        buyouts: vec![
            row("item", "i-plain", exact("3", "chaos"), 1),
            row(
                "item",
                "i-exact",
                json!({ "version": 1, "type": "skip" }),
                2,
            ),
            row("tab", "pc/f1", json!({ "version": 1, "type": "skip" }), 3),
            row("tab", "pc/m1", exact("1", "divine"), 4),
            row(
                "substash",
                "pc/u1/s2",
                json!({ "version": 1, "type": "negotiable", "amount": "7", "currency": "chaos" }),
                5,
            ),
            row("character", "ch1", exact("2222", "jewellers"), 6),
            row("tab", "xbox/c1", exact("1", "chaos"), 7),
            row("item", "i-elsewhere", exact("1", "chaos"), 8),
            row("tab", "pc", exact("1", "chaos"), 9),
            row(
                "item",
                "i-dump",
                json!({ "version": 2, "type": "exact" }),
                10,
            ),
        ],
    }
}

fn item_target(id: &str) -> PriceTarget {
    PriceTarget::Item { id: id.into() }
}

fn tab_target(id: &str) -> PriceTarget {
    PriceTarget::Tab {
        realm: Realm::Pc,
        id: id.into(),
    }
}

fn get<'a>(report: &'a ListingReport, target: &PriceTarget) -> &'a Listing {
    report
        .find(target)
        .unwrap_or_else(|| panic!("no listing for {target}"))
}

/// C69 (a listing's two sides; retired, its rule and reason are this
/// comment): a listing is two independent resolutions, their relation,
/// and the effective price (C81, the most specific statement). The
/// manual side resolves by C70's rules (tab coverage); the game side
/// reads the note, then the tab name, as a price (exact, negotiable or a
/// ratio) or `skip`; any other text has no effect and is shown as
/// written, and past such a note the tab applies (T18, a note the site
/// cannot read; T11, a tab priced by its name). The relation is manual-only, game-only, agree,
/// conflict or none. Each result carries both sides with causes,
/// revisions, basis, versions and the raw texts. The four statements are
/// resolved apart because fused into one they would need locks, and the
/// site's display states are not modelled. This test holds the two
/// sides, the five relations and what a result carries; `game_side.rs`
/// holds each reading of a note and a tab name.
#[test]
fn c69_two_sides_resolve_independently_and_the_relation_names_both() {
    let report = resolve(&snapshot()).unwrap();
    assert_eq!(report.header.note_parser_version, NOTE_PARSER_VERSION);
    assert_eq!(report.header.currency_table_version, CURRENCY_TABLE_VERSION);
    assert_eq!(report.header.stash_listing.map(|b| b.response_id), Some(2));

    // A note in front of a priced, public tab: the note applies, and
    // beats the item's own row on a tie (C81).
    let l = get(&report, &item_target("i-exact"));
    assert_eq!(l.game.source, Some(Source::Note));
    assert_eq!(l.game.reading.to_string(), "5 chaos");
    assert_eq!(l.game.note.as_ref().unwrap().text, "~price 5 chaos");
    assert_eq!(l.game.tab_name.as_ref().unwrap().text, "~price 3 chaos (A)");
    assert_eq!(
        l.game.tab_name.as_ref().unwrap().reading.to_string(),
        "3 chaos"
    );
    assert_eq!(l.game.public, Some(true));
    assert_eq!(l.manual.as_ref().unwrap().value, Buyout::Skip);
    assert_eq!(l.relation, Relation::Conflict);
    assert_eq!(l.why, "by hand: skip; in game: 5 chaos");
    assert_eq!(
        l.basis,
        Basis {
            response: Some(7),
            at: Some(120),
            at_age: None,
        }
    );

    // No note: the tab name applies, and it agrees with the own row.
    let l = get(&report, &item_target("i-plain"));
    assert_eq!(l.game.source, Some(Source::TabName));
    assert_eq!(l.game.reading.to_string(), "3 chaos");
    assert_eq!(l.game.note, None);
    assert_eq!(l.relation, Relation::Agree);
    assert_eq!(l.why, "by hand and in game: 3 chaos");
    assert_eq!(l.manual.as_ref().unwrap().revision, 1);

    // The dialog's residue reads `invalid`, has no effect, and the tab
    // applies — as the site does (T18); the note is still shown.
    let l = get(&report, &item_target("i-invalid"));
    assert!(
        matches!(
            l.game.note.as_ref().unwrap().reading,
            GamePrice::Invalid { .. }
        ),
        "{:?}",
        l.game.note
    );
    assert_eq!(l.game.note.as_ref().unwrap().text, "~price  chaos");
    assert_eq!(l.game.source, Some(Source::TabName));
    assert_eq!(l.game.reading.to_string(), "3 chaos");
    assert_eq!(l.relation, Relation::Conflict); // beside the folder's skip
    assert_eq!(l.why, "by hand: skip; in game: 3 chaos");

    // A note that is not a price note: the tab name applies.
    let l = get(&report, &item_target("i-fifty"));
    assert_eq!(l.game.note.as_ref().unwrap().reading, GamePrice::None);
    assert_eq!(l.game.source, Some(Source::TabName));
    assert_eq!(l.game.reading.to_string(), "3 chaos");

    // `~skip` beside an inherited `skip`: both leave it out.
    let l = get(&report, &item_target("i-skip"));
    assert_eq!(l.game.reading, GamePrice::Skip);
    assert_eq!(l.relation, Relation::Agree);

    // A character item: the note is read and shown, but a character
    // is not a public tab, so it is residue, not a statement (C81).
    let l = get(&report, &item_target("i-worn"));
    assert_eq!(
        l.game.note.as_ref().unwrap().reading.to_string(),
        "2 divine b/o"
    );
    assert_eq!(l.game.reading, GamePrice::None);
    assert!(l.game.residue);
    assert_eq!(l.game.tab, None);
    assert_eq!(l.game.public, None);
    assert_eq!(l.relation, Relation::ManualOnly);
    assert_eq!(l.why, "by hand: 2222 jewellers; the game states nothing");

    // An unreadable own row and nothing in game: the relation is
    // `none`, and the sentence names the row, not "no row applies".
    let l = get(&report, &item_target("i-dump"));
    assert_eq!(l.relation, Relation::None);
    assert_eq!(
        l.why,
        "the row on item/i-dump cannot be read and the game states nothing"
    );
    assert_eq!(l.game.public, Some(false));
    assert!(!l.game.residue);

    // The counts are the items' — containers are not items.
    assert_eq!(report.counts.items, 9);
    assert_eq!(report.counts.containers, 8);
    assert_eq!(report.counts.by_relation["conflict"], 3);
    assert_eq!(report.counts.by_relation["agree"], 3);
    assert_eq!(report.counts.by_relation["manual_only"], 2);
    assert_eq!(report.counts.by_relation["game_only"], 0);
    assert_eq!(report.counts.by_relation["none"], 1);
    assert_eq!(report.counts.invalid_notes, 1);
    assert_eq!(report.counts.by_game_statement["exact"], 5);
    assert_eq!(report.counts.by_game_statement["skip"], 1);
    assert_eq!(report.counts.by_game_statement["none"], 3);
    assert_eq!(report.counts.game_priced, 5);
    assert_eq!(report.counts.residue, 1);

    // Each count's members are a list's selection under the count's own
    // word, whatever their relation: the residue a character's
    // `manual_only` item, the invalid note one the tab's price decides.
    let selected = |text: GameText| {
        let view = report
            .list_view(ListFilter {
                game_text: Some(text),
                ..ListFilter::default()
            })
            .unwrap();
        let ids: Vec<String> = view
            .items
            .iter()
            .map(|l| l.subject.target.to_string())
            .collect();
        (view.total, ids)
    };
    assert_eq!(
        selected(GameText::Residue),
        (report.counts.residue, vec!["item/i-worn".to_string()])
    );
    assert_eq!(
        selected(GameText::InvalidNote),
        (
            report.counts.invalid_notes,
            vec!["item/i-invalid".to_string()]
        )
    );

    // The folder's row gone, nothing by hand applies to the non-price
    // note's item, and the tab name speaks alone: `game_only`.
    let mut snap = snapshot();
    snap.buyouts.retain(|r| r.key != "pc/f1");
    let report = resolve(&snap).unwrap();
    let l = get(&report, &item_target("i-fifty"));
    assert_eq!(l.manual, None);
    assert_eq!(l.relation, Relation::GameOnly);
    assert_eq!(l.why, "in game: 3 chaos; no row applies");
    assert_eq!(report.counts.by_relation["game_only"], 3);
}

/// C81 — a note the store could not read is a statement of unknown
/// content at item level, so nothing decides: unresolved beside a
/// game tab price and beside the item's own row alike, the row and
/// the tab still shown. Found by the search's generators.
#[test]
fn c81_a_note_that_cannot_be_read_leaves_the_price_unresolved() {
    let mut snap = snapshot();
    for item in snap.items.iter_mut() {
        if item.id == "i-plain" || item.id == "i-invalid" {
            item.note = None;
            item.note_unread = true;
        }
    }
    let report = resolve(&snap).unwrap();
    for id in ["i-plain", "i-invalid"] {
        let l = get(&report, &item_target(id));
        assert!(l.game.note_unread && l.game.note.is_none());
        assert_eq!(
            (l.effective.side, l.effective.kind.as_str()),
            (None, "unresolved"),
            "{id}"
        );
        assert_eq!(l.effective.from, Some(item_target(id)));
        assert!(
            l.effective
                .why
                .starts_with(&format!("unresolved: the note on item/{id} cannot be read")),
            "{}",
            l.effective.why
        );
        assert!(l.why.ends_with("; the note cannot be read"), "{}", l.why);
        assert_eq!(l.obstacle(), Some(Obstacle::Note), "{id}");
    }
    // where the game side cannot speak — the character's item, an item
    // in the non-public tab — an unread note is residue at most, and
    // the effective price is what it was without it
    let baseline = resolve(&snapshot()).unwrap();
    let mut muted = snapshot();
    let mut gated = Vec::new();
    for item in muted.items.iter_mut() {
        let private = item.location_kind == "character" || item.location_id == "t1";
        if private {
            item.note = None;
            item.note_unread = true;
            gated.push(item_target(&item.id));
        }
    }
    assert!(gated.len() >= 2, "{gated:?}");
    let gated_report = resolve(&muted).unwrap();
    for target in &gated {
        let (now, was) = (get(&gated_report, target), get(&baseline, target));
        assert!(now.game.note_unread);
        // the decision, not the sentence, which now says the note
        // cannot be read
        let decision = |e: &Effective| (e.kind.clone(), e.price.clone(), e.side, e.from.clone());
        assert_eq!(
            decision(&now.effective),
            decision(&was.effective),
            "{target}"
        );
    }
    // the row on `i-plain` is still reported, and the tab price on
    // `i-invalid`'s tab: nothing is hidden by the unread note
    assert_eq!(
        get(&report, &item_target("i-plain"))
            .manual
            .as_ref()
            .map(|m| m.value.kind()),
        Some("exact")
    );
    assert!(
        get(&report, &item_target("i-invalid"))
            .game
            .tab_name
            .is_some()
    );
    assert_eq!(report.counts.by_effective["unresolved"], 3);
}

/// C81 (the most specific statement; retired, its rule and reason are
/// this comment): the effective price is the most specific statement,
/// the game's on a tie, and only a public tab's game side is a
/// statement. The levels are C70's (tab coverage); the game speaks at
/// item level (a note) and tab level (a name, C80, the nameable tab). A
/// note or name in a non-public tab is invisible to the index (T1, the
/// two indexed channels): residue, shown, never a side. A prior forum
/// post is never a side: the snapshot `resolve` reads carries none (T6).
/// A row that cannot be read, at a level that could decide, leaves the
/// price unresolved, never the game's by default. A price reaches the
/// world only through the site's index, and a page must not contradict
/// what the site already shows. This test holds the levels, the tie,
/// residue and an unreadable row; the test above holds a note the store
/// could not read.
#[test]
fn c81_the_effective_price_is_the_most_specific_statement_and_the_games_on_a_tie() {
    let report = resolve(&snapshot()).unwrap();
    let eff = |t: PriceTarget| get(&report, &t).effective.clone();
    // A game note beats the item's own row (a tie at item level).
    let e = eff(item_target("i-exact"));
    assert_eq!(
        (e.side, e.to_string()),
        (Some(Side::Game), "5 chaos".into())
    );
    assert_eq!(e.from, Some(item_target("i-exact")));
    assert!(
        e.why
            .ends_with("the game wins a tie with the row on the item"),
        "{}",
        e.why
    );
    // An item row beats a game tab price.
    let e = eff(item_target("i-plain"));
    assert_eq!((e.side, e.kind.as_str()), (Some(Side::Manual), "exact"));
    assert!(
        e.why
            .contains("the row on the item is more specific than the game's tab name"),
        "{}",
        e.why
    );
    // A game tab price beats a folder row (an invalid note has no effect).
    let e = eff(item_target("i-invalid"));
    assert_eq!(
        (e.side, e.to_string()),
        (Some(Side::Game), "3 chaos".into())
    );
    assert_eq!(e.from, Some(tab_target("c1")));
    assert!(
        e.why
            .contains("the tab name is more specific than the row on the tab"),
        "{}",
        e.why
    );
    // Game `skip` beside the folder's `skip`: the game's, by level.
    let e = eff(item_target("i-skip"));
    assert_eq!((e.side, e.kind.as_str()), (Some(Side::Game), "skip"));
    // A substash item under a public priced parent: the parent's name
    // and the parent's row tie at tab level; the game wins.
    let e = eff(item_target("i-sub"));
    assert_eq!(
        (e.side, e.to_string()),
        (Some(Side::Game), "1 divine".into())
    );
    assert_eq!(e.from, Some(tab_target("m1")));
    // A substash row is more specific than the parent's name: the
    // substash's own listing takes its row, its item inherits it.
    let s2 = PriceTarget::Substash {
        realm: Realm::Pc,
        parent: "u1".into(),
        id: "s2".into(),
    };
    let e = eff(item_target("i-sub2"));
    assert_eq!(
        (e.side, e.to_string()),
        (Some(Side::Manual), "7 chaos b/o".into())
    );
    assert_eq!(e.from, Some(s2));
    // A character's items: the note is residue, the row applies, and
    // the sentence says why the game's text does not.
    let e = eff(item_target("i-worn"));
    assert_eq!(
        (e.side, e.to_string()),
        (Some(Side::Manual), "2222 jewellers".into())
    );
    assert!(
        e.why.contains("not where the index can see it"),
        "{}",
        e.why
    );
    // An unreadable own row and no game statement: unresolved, naming
    // the row — never "nothing applies".
    let e = eff(item_target("i-dump"));
    assert_eq!((e.side, e.kind.as_str()), (None, "unresolved"));
    assert_eq!(e.from, Some(item_target("i-dump")));
    assert!(
        e.why
            .starts_with("unresolved: the row on item/i-dump cannot be read"),
        "{}",
        e.why
    );
    // Containers resolve the same way: the tab's own name beats the
    // folder's row; the folder itself has only its row.
    let e = eff(tab_target("c1"));
    assert_eq!(
        (e.side, e.to_string()),
        (Some(Side::Game), "3 chaos".into())
    );
    let e = eff(tab_target("f1"));
    assert_eq!((e.side, e.kind.as_str()), (Some(Side::Manual), "skip"));
    assert_eq!(report.counts.by_effective["game"], 5);
    assert_eq!(report.counts.by_effective["manual"], 3);
    assert_eq!(report.counts.by_effective["none"], 0);
    assert_eq!(report.counts.by_effective["unresolved"], 1);
    // A public tab's price text is a statement; the same text on a
    // non-public tab is residue: the manual row applies alone.
    let mut snap = snapshot();
    snap.tabs[1].metadata = Value::Null; // c1 no longer public
    let report = resolve(&snap).unwrap();
    let l = get(&report, &item_target("i-exact"));
    assert_eq!(l.game.reading, GamePrice::None);
    assert!(l.game.residue);
    assert_eq!(l.game.note.as_ref().unwrap().reading.to_string(), "5 chaos");
    assert_eq!(l.relation, Relation::ManualOnly);
    assert_eq!(l.effective.side, Some(Side::Manual));
    assert_eq!(l.effective.kind, "skip");
    // An unreadable row that could beat the game's statement leaves
    // the price unresolved; one the game beats by level does not.
    let unreadable =
        |scope: &str, key: &str| row(scope, key, json!({ "version": 9, "type": "exact" }), 20);
    let mut snap = snapshot();
    snap.buyouts.retain(|r| r.key != "i-plain");
    snap.buyouts.push(unreadable("item", "i-plain")); // above the public tab price
    snap.buyouts.push(unreadable("substash", "pc/m1/s1")); // above the parent's price
    let report = resolve(&snap).unwrap();
    for id in ["i-plain", "i-sub"] {
        let l = get(&report, &item_target(id));
        assert!(l.game.reading.price().is_some(), "{id}");
        assert_eq!(l.effective.kind, "unresolved", "{id}: {}", l.effective.why);
        assert_eq!(l.effective.side, None);
        assert!(l.manual_problem.is_some(), "{id}");
    }
    assert_eq!(
        get(&report, &item_target("i-plain")).effective.from,
        Some(item_target("i-plain"))
    );
    let mut snap = snapshot();
    snap.buyouts.retain(|r| r.key != "pc/f1");
    snap.buyouts.push(unreadable("tab", "pc/f1")); // below the tab's price
    let report = resolve(&snap).unwrap();
    let l = get(&report, &item_target("i-fifty"));
    assert_eq!(l.effective.side, Some(Side::Game));
    assert!(
        l.effective.why.contains("readable or not"),
        "{}",
        l.effective.why
    );
    assert!(l.manual_problem.is_some());
    // An item's show view carries no item sets.
    let view = report.show_view(&item_target("i-fifty")).unwrap();
    assert!(view.items_here.is_empty() && view.items_covered_below.is_empty());
    // The relation sentence names the unreadable row beside a game
    // statement too, and the default list never hides an unresolved
    // item behind its relation word; `effective` selects by side.
    assert_eq!(
        l.why,
        "in game: 3 chaos; the row on tab/pc/f1 cannot be read"
    );
    let report = resolve(&snapshot()).unwrap();
    let default = report.list_view(ListFilter::default()).unwrap();
    assert!(
        default
            .items
            .iter()
            .any(|l| l.subject.target == item_target("i-dump"))
    );
    let unresolved = report
        .list_view(ListFilter {
            effective: Some("unresolved".into()),
            ..ListFilter::default()
        })
        .unwrap();
    assert_eq!(
        unresolved
            .items
            .iter()
            .map(|l| l.subject.target.to_string())
            .collect::<Vec<_>>(),
        ["item/i-dump"]
    );
    // Every effective side selects on its own, `none` included: the
    // default suppression of relation `none` does not run under a
    // selector, or `--effective none` could never find anything.
    let mut snap = snapshot();
    snap.buyouts.retain(|r| r.key != "i-dump"); // i-dump: nothing applies
    let report = resolve(&snap).unwrap();
    let by_side = |side: &str| -> Vec<String> {
        report
            .list_view(ListFilter {
                effective: Some(side.into()),
                ..ListFilter::default()
            })
            .unwrap()
            .items
            .iter()
            .map(|l| l.subject.target.to_string())
            .collect()
    };
    assert_eq!(by_side("game").len(), 5);
    assert_eq!(by_side("manual").len(), 3);
    assert_eq!(by_side("none"), ["item/i-dump"]);
    assert_eq!(by_side("unresolved"), Vec::<String>::new());
    assert_eq!(
        by_side("game").len() + by_side("manual").len() + by_side("none").len(),
        report.counts.items
    );
}

/// C53 — the JSON shape is the contract: the resolved fixture must
/// serialize to exactly the committed document. A difference is
/// either additive (regenerate with `ACQ_UPDATE_FIXTURES=1`) or a
/// schema bump (`LISTING_SCHEMA`), decided by reading the diff.
#[test]
fn the_report_json_matches_the_committed_fixture() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/reference/listing-report-schema-3.json"
    );
    // aged at a fixed time, an hour after the snapshot: every view's
    // words (C163) are the contract's too
    let report = resolve(&snapshot()).unwrap();
    let report = report.clone().aged(report.header.taken_at + 3_600);
    // Bytes, not parsed values: a `Value` compares its objects in any
    // key order, so a file in a stale order would pass, and the next
    // regeneration would move it with nothing it describes changed.
    let actual =
        serde_json::to_string_pretty(&serde_json::to_value(&report).unwrap()).unwrap() + "\n";
    if std::env::var_os("ACQ_UPDATE_FIXTURES").is_some() {
        std::fs::write(path, &actual).unwrap();
    }
    let committed = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let expected: Value = serde_json::from_str(&committed).unwrap();
    assert_eq!(expected["schema"], json!(LISTING_SCHEMA));
    assert!(
        actual == committed,
        "the report's JSON changed, its values or its key order; additive → ACQ_UPDATE_FIXTURES=1, else bump LISTING_SCHEMA"
    );
    let back: ListingReport = serde_json::from_value(expected).unwrap();
    assert_eq!(back, report);
}

/// C70 (a priced tab covers its children; retired, its rule and reason
/// are this comment): a priced tab covers that tab and its children, as
/// a policy id does (C37, a tab covers its children). A substash row
/// overrides its parent's for that substash; an item row overrides both;
/// a character row covers its items. Coverage is the manual side's
/// inheritance only and says nothing of eligibility (C74, the shop
/// render). Tab-scoped intent has one shape for both kinds. This test
/// holds the walk by specificity (the own row, else the substash's, else
/// the tab's, else the folder's; a row's existence, never its type) and
/// a character's row; the chain the walk takes, item then substash then
/// tab, is the coverage test's below, and an unreadable substash row
/// that stops the walk before its parent's is C81's test. The shop's
/// real-scale count in `shop.rs` blocks the items a substash row covers.
#[test]
fn c70_the_manual_side_resolves_by_specificity() {
    let report = resolve(&snapshot()).unwrap();
    let from = |id: &str| {
        let l = get(&report, &item_target(id));
        let m = l
            .manual
            .as_ref()
            .unwrap_or_else(|| panic!("{id} has no manual side"));
        (m.from.clone(), m.inherited, m.value.to_string())
    };
    assert_eq!(
        from("i-plain"),
        (item_target("i-plain"), false, "3 chaos".into())
    );
    assert_eq!(from("i-fifty"), (tab_target("f1"), true, "skip".into()));
    assert_eq!(from("i-sub"), (tab_target("m1"), true, "1 divine".into()));
    assert_eq!(
        from("i-sub2"),
        (
            PriceTarget::Substash {
                realm: Realm::Pc,
                parent: "u1".into(),
                id: "s2".into()
            },
            true,
            "7 chaos b/o".into()
        )
    );
    assert_eq!(
        from("i-worn"),
        (
            PriceTarget::Character { id: "ch1".into() },
            true,
            "2222 jewellers".into()
        )
    );
    assert_eq!(
        get(&report, &item_target("i-sub")).relation,
        Relation::Agree
    );
    assert_eq!(
        get(&report, &item_target("i-sub2")).relation,
        Relation::ManualOnly
    );
    // A container's own listing walks the same chain: the substash
    // under the priced map tab inherits it; the folder child inherits
    // the folder's row.
    let s1 = PriceTarget::Substash {
        realm: Realm::Pc,
        parent: "m1".into(),
        id: "s1".into(),
    };
    assert_eq!(
        get(&report, &s1).manual.as_ref().unwrap().from,
        tab_target("m1")
    );
    assert_eq!(
        get(&report, &tab_target("c1"))
            .manual
            .as_ref()
            .unwrap()
            .from,
        tab_target("f1")
    );
    assert_eq!(report.counts.inherited, 6);
    // An unreadable row that would apply stops the walk: the item
    // under it has no manual side and says why, and does not fall
    // through to the tab.
    let l = get(&report, &item_target("i-dump"));
    assert_eq!(l.manual, None);
    assert!(
        l.manual_problem.as_deref().unwrap().contains("item/i-dump"),
        "{:?}",
        l.manual_problem
    );
}

/// C80 (the nameable tab; retired, its rule and reason are this
/// comment): the game side's tab for a nested item is the tab a user can
/// name and publish. A substash reads its parent's name and `public` and
/// reports its own name beside them; a folder child reads itself; a
/// folder's name is never a price, for the folder or through it. A
/// substash has no settable name or `public` of its own, and a folder is
/// a grouping, not a tab.
#[test]
fn c80_a_substash_reads_its_parent_a_folder_child_itself_and_a_folder_never() {
    let report = resolve(&snapshot()).unwrap();
    let l = get(&report, &item_target("i-sub"));
    assert_eq!(l.game.tab.as_deref(), Some("m1"));
    assert_eq!(
        l.game.tab_name.as_ref().unwrap().text,
        "~price 1 divine (Remove-only)"
    );
    assert_eq!(l.game.reading.to_string(), "1 divine");
    assert_eq!(l.game.substash_name.as_deref(), Some("1 (Remove-only)"));
    assert_eq!(l.game.public, Some(true));
    let l = get(&report, &item_target("i-sub2"));
    assert_eq!(l.game.tab.as_deref(), Some("u1"));
    assert_eq!(l.game.reading, GamePrice::None);
    assert_eq!(l.game.substash_name.as_deref(), Some("Belts"));
    assert_eq!(l.game.public, Some(false));
    // The folder child reads its own name, not the folder's.
    let l = get(&report, &item_target("i-plain"));
    assert_eq!(l.game.tab.as_deref(), Some("c1"));
    assert_eq!(l.game.reading.to_string(), "3 chaos");
    // The folder itself: named like a price, read as nothing.
    let l = get(&report, &tab_target("f1"));
    assert_eq!(l.subject.tab_type.as_deref(), Some("Folder"));
    assert_eq!(l.game.reading, GamePrice::None);
    assert_eq!(l.game.tab_name, None);
    assert_eq!(l.game.public, None);
    assert_eq!(l.relation, Relation::ManualOnly);
    // Priced tabs count the tabs a user can name: not folders, not substashes.
    assert_eq!(report.counts.priced_tabs, 2);
    assert_eq!(report.counts.priced_tabs_public, 2);
    // A substash whose parent is not on record reads nothing and says so.
    let mut snap = snapshot();
    snap.tabs
        .push(tab("s9", Some("gone"), "9", "MapStash", Value::Null));
    snap.items.push(item("i-orphan", "stash", "s9", None));
    let report = resolve(&snap).unwrap();
    let l = get(&report, &item_target("i-orphan"));
    assert_eq!(l.game.tab, None);
    assert_eq!(l.game.substash_name.as_deref(), Some("9"));
    assert_eq!(l.game.public, None);
}

/// C53 — every nothing says which nothing: rows of another realm are
/// counted, readable rows naming nothing in these facts are listed,
/// unreadable rows are listed with why; and the report is its own
/// contract — it re-reads exactly.
#[test]
fn rows_are_accounted_for_and_the_report_round_trips() {
    let report = resolve(&snapshot()).unwrap();
    assert_eq!(report.rows.total, 10);
    assert_eq!(report.rows.applied, 6);
    assert_eq!(report.rows.other_realm, 1);
    let unmatched: Vec<&PriceTarget> = report.rows.unmatched.iter().map(|m| &m.from).collect();
    assert_eq!(unmatched, [&item_target("i-elsewhere")]);
    assert!(report.rows.unmatched.iter().all(|m| !m.inherited));
    let unreadable: Vec<(&str, &str)> = report
        .rows
        .unreadable
        .iter()
        .map(|p| (p.key.as_str(), p.why.as_str()))
        .collect();
    assert_eq!(unreadable.len(), 2, "{unreadable:?}");
    assert_eq!(unreadable[0].0, "pc");
    assert!(
        unreadable[0].1.contains("is not a tab key"),
        "{}",
        unreadable[0].1
    );
    assert_eq!(unreadable[1].0, "i-dump");
    assert!(
        unreadable[1].1.contains("a newer build wrote it"),
        "{}",
        unreadable[1].1
    );

    let text = serde_json::to_string(&report).unwrap();
    let back: ListingReport = serde_json::from_str(&text).unwrap();
    assert_eq!(back, report);
    assert_eq!(report.summary().listings.len(), 0);
    assert_eq!(report.summary().counts, report.counts);
    assert_eq!(report.items_in(&tab_target("c1")).count(), 5);
    // A realm word the snapshot carries that Realm does not know is
    // an error, never a report with every tab row set aside.
    let mut snap = snapshot();
    snap.realm = "ps5".into();
    assert!(matches!(
        resolve(&snap),
        Err(ListingError::UnknownRealm { .. })
    ));
}

/// C53, the read economy: a container's two sets
/// list ten each by default, counted whole beside the rows — the
/// total, how many listed and left out, and the relation breakdown
/// made before the cut — `limit` lists more, and `expand`, the audit
/// request, holds every item the default left out. A parent map tab of thirteen
/// items of its own over a substash of fifteen.
#[test]
fn c53_a_containers_two_sets_list_ten_beside_their_whole_counts_and_expand_holds_every_omitted_item()
 {
    use acquisition_store::bound::LISTED;
    let mut snap = snapshot();
    snap.items
        .extend((0..13).map(|i| item(&format!("i-m{i:02}"), "stash", "m1", None)));
    snap.items.extend(
        (0..14).map(|i| item(&format!("i-s{i:02}"), "stash", "s1", Some("~price 2 chaos"))),
    );
    let report = resolve(&snap).unwrap();
    let m1 = tab_target("m1");
    let whole = report.show_view(&m1).unwrap();
    let ids = |set: &[Listing]| -> Vec<String> {
        set.iter().map(|l| l.subject.target.to_string()).collect()
    };
    let view = whole.clone().bounded(None, false);
    for (set, counts, all) in [
        (&view.items_here, &view.items_here_counts, &whole.items_here),
        (
            &view.items_covered_below,
            &view.items_covered_below_counts,
            &whole.items_covered_below,
        ),
    ] {
        assert!(all.len() > LISTED, "{}", all.len());
        assert_eq!(set.len(), LISTED);
        assert_eq!(
            (counts.total, counts.returned, counts.left_out),
            (all.len(), LISTED, all.len() - LISTED)
        );
        // the breakdown is the whole set's, never the sample's
        let summed: usize = counts.by_relation.values().sum();
        assert_eq!(summed + counts.unresolved, all.len(), "{counts:?}");
        assert_eq!(ids(set), ids(&all[..LISTED]), "the head, in order");
    }
    assert_eq!(view.items_here_counts.total, 13);
    assert_eq!(view.items_covered_below_counts.total, 15);
    assert_eq!(
        view.items_here_counts.by_relation,
        whole.items_here_counts.by_relation
    );

    let more = whole.clone().bounded(Some(12), false);
    assert_eq!(more.items_here.len(), 12);
    assert_eq!(more.items_covered_below_counts.left_out, 3);

    // the audit request: every item the default left out, in it
    let audit = whole.clone().bounded(Some(2), true);
    for (shown, all, listed) in [
        (&view.items_here, &whole.items_here, &audit.items_here),
        (
            &view.items_covered_below,
            &whole.items_covered_below,
            &audit.items_covered_below,
        ),
    ] {
        let listed = ids(listed);
        let omitted: Vec<String> = ids(all)
            .into_iter()
            .filter(|id| !ids(shown).contains(id))
            .collect();
        assert!(!omitted.is_empty());
        assert!(omitted.iter().all(|id| listed.contains(id)), "{omitted:?}");
        assert_eq!(listed.len(), all.len());
    }
    assert_eq!(audit.items_here_counts.left_out, 0);
}

/// C53, the read economy (no exemption): the status's three row lists
/// — rows naming nothing here, rows that cannot be read, rows of
/// another league — each hold ten beside a count of the whole, and
/// `expand` lists each whole; the whole report keeps every row.
#[test]
fn c53_the_status_lists_ten_of_each_row_list_beside_its_whole_count() {
    use acquisition_store::bound::LISTED;
    let mut snap = snapshot();
    let skip = json!({ "version": 1, "type": "skip" });
    for i in 0..12 {
        snap.buyouts.push(row(
            "item",
            &format!("i-gone-{i:02}"),
            skip.clone(),
            100 + i,
        ));
        snap.buyouts.push(row(
            "item",
            &format!("i-else-{i:02}"),
            skip.clone(),
            200 + i,
        ));
        // a tab key with no realm cannot be read
        snap.buyouts
            .push(row("tab", &format!("k{i:02}"), skip.clone(), 300 + i));
    }
    let mut report = resolve(&snap).unwrap();
    report
        .place_other_leagues(|t| {
            Ok::<_, std::convert::Infallible>(t.to_string().starts_with("item/i-else-"))
        })
        .unwrap();
    let whole = &report.rows;
    // the fixture's own: one row naming nothing, two unreadable
    assert_eq!(
        (
            whole.unmatched.len(),
            whole.unreadable.len(),
            whole.other_league.len()
        ),
        (13, 14, 12)
    );
    assert_eq!(
        (
            whole.unmatched_total,
            whole.unreadable_total,
            whole.other_league_total
        ),
        (13, 14, 12)
    );
    let status = report.status(false, 0);
    let rows = &status.rows;
    assert_eq!(
        (
            rows.unmatched.len(),
            rows.unreadable.len(),
            rows.other_league.len()
        ),
        (LISTED, LISTED, LISTED)
    );
    assert_eq!(
        (
            rows.unmatched_total,
            rows.unreadable_total,
            rows.other_league_total
        ),
        (13, 14, 12)
    );
    // the first ten of the whole, each worded at the status's time (C163)
    let aged = report.clone().aged(0);
    assert_eq!(&rows.unmatched[..], &aged.rows.unmatched[..LISTED]);
    // the whole-set counts stand as they are
    assert_eq!(
        (rows.total, rows.applied, rows.other_realm),
        (whole.total, whole.applied, whole.other_realm)
    );
    assert!(status.listings.is_empty());
    assert_eq!(report.status(true, 0).rows, aged.rows);
}

/// C53 (an age the text prints stands in words beside its epoch,
/// made at the answer's own time) and C163 (every time a document
/// carries has its words beside it): `status` says the snapshot and the
/// two listings it was resolved over, `show` and `list` those and each
/// listing's hand row and the fact its texts came from — each in the
/// store's words at the time given, beside its epoch — and the report
/// as [`resolve`] makes it, which no answer prints, carries none.
#[test]
fn c53_status_and_show_say_the_ages_their_texts_print() {
    let report = resolve(&snapshot()).unwrap();
    let now = report.header.taken_at + 3_600;
    let said = |at: Option<i64>| Some(acquisition_store::age::ago(now, at));
    let status = report.status(false, now);
    let h = &status.header;
    assert_eq!(h.taken_at_age.as_deref(), Some("60m ago"));
    assert_eq!(
        h.stash_listing_fetched_at_age,
        said(h.stash_listing.map(|l| l.fetched_at))
    );
    assert_eq!(
        h.character_listing_fetched_at_age,
        said(h.character_listing.map(|l| l.fetched_at))
    );
    let unaged = serde_json::to_value(&report).unwrap();
    assert!(unaged.get("taken_at_age").is_none(), "{unaged}");

    let item = report
        .listings
        .iter()
        .find(|l| l.subject.is_item() && l.manual.is_some())
        .expect("an item a hand row prices")
        .subject
        .target
        .clone();
    let shown = report.show_view(&item).unwrap().aged(now);
    let doc = serde_json::to_value(&shown).unwrap();
    assert_eq!(doc["taken_at_age"], "60m ago", "{doc}");
    assert_eq!(
        shown.header.stash_listing_fetched_at_age,
        said(h.stash_listing.map(|l| l.fetched_at))
    );
    let manual = shown.listing.manual.as_ref().unwrap();
    assert_eq!(manual.updated_at_age, said(Some(manual.updated_at)));
    assert_eq!(shown.listing.basis.at_age, said(shown.listing.basis.at));
    let container = shown.container.as_ref().expect("the item's container");
    assert_eq!(container.basis.at_age, said(container.basis.at));

    let list = report.list_view(ListFilter::default()).unwrap().aged(now);
    assert_eq!(list.header.taken_at_age.as_deref(), Some("60m ago"));
    assert!(!list.items.is_empty() && !list.containers.is_empty());
    for l in list.items.iter().chain(&list.containers) {
        assert_eq!(l.basis.at_age, said(l.basis.at), "{:?}", l.subject);
        if let Some(manual) = &l.manual {
            assert_eq!(manual.updated_at_age, said(Some(manual.updated_at)));
        }
    }
}

/// A league with nothing on record: no listing, no location, no item.
fn bare() -> PricingSnapshot {
    PricingSnapshot {
        stash_listing: None,
        character_listing: None,
        tabs: Vec::new(),
        characters: Vec::new(),
        items: Vec::new(),
        buyouts: Vec::new(),
        ..snapshot()
    }
}

/// C117: a tab no listing was received for has no `public` to read, so
/// a price in its name or its item's note is neither the statement nor
/// residue — residue says the site does not see the text, which is not
/// known. Such a text is the game's candidate at its level, the game's on
/// a tie: where it would win, the price is unresolved by the tab's
/// visibility, from where the text sits, and its words name the refresh
/// of the stash list that settles it; a more specific readable row still
/// decides, and a more specific unreadable one leaves it unresolved by
/// itself. Plain text there decides nothing, as anywhere. The count by
/// game statement puts text that speaks there under `unresolved`.
#[test]
fn c117_price_text_in_a_tab_no_listing_was_received_for_is_neither_statement_nor_residue() {
    let unlisted = |id: &str, name: &str| TabSnapshot {
        listed_at: None,
        listed_response: None,
        ..tab(id, None, name, "PremiumStash", Value::Null)
    };
    let mut unread = item("unread_hand", "stash", "x2", None);
    unread.note_unread = true;
    let snap = PricingSnapshot {
        tabs: vec![
            tab(
                "n1",
                None,
                "~price 4 chaos",
                "PremiumStash",
                json!({ "public": false }),
            ),
            unlisted("x1", "~price 4 chaos"),
            unlisted("x2", "Plain"),
        ],
        items: vec![
            item("hidden", "stash", "n1", Some("~price 5 chaos")),
            item("hidden_hand", "stash", "n1", Some("~price 5 chaos")),
            item("unknown", "stash", "x2", Some("~price 5 chaos")),
            item("unknown_hand", "stash", "x2", Some("~price 5 chaos")),
            unread,
            item("bare", "stash", "x2", None),
            item("named", "stash", "x1", None),
            item("named_hand", "stash", "x1", None),
            item("named_unreadable", "stash", "x1", None),
        ],
        buyouts: vec![
            row("item", "hidden_hand", exact("3", "chaos"), 1),
            row("item", "unknown_hand", exact("3", "chaos"), 2),
            row("item", "unread_hand", exact("3", "chaos"), 3),
            row("item", "named_hand", exact("3", "chaos"), 4),
            row(
                "item",
                "named_unreadable",
                json!({ "version": 9, "type": "auction" }),
                5,
            ),
        ],
        ..bare()
    };
    let report = resolve(&snap).expect("resolves");
    for (tab_id, item_id) in [("n1", "hidden"), ("x2", "unknown"), ("x1", "named")] {
        for at in [tab_target(tab_id), item_target(item_id)] {
            let l = get(&report, &at);
            assert_eq!(l.game.reading, GamePrice::None, "{at}");
            let known = tab_id == "n1";
            assert_eq!(l.game.public, known.then_some(false), "{at}");
            assert_eq!(l.game.residue, known, "{at}");
        }
    }
    // the tab known not public: residue, and the rows decide
    let unseen = "the price text in game is not where the index can see it";
    for id in ["hidden", "hidden_hand"] {
        let l = get(&report, &item_target(id));
        assert!(l.effective.why.ends_with(unseen), "{}", l.effective.why);
        assert_eq!(l.obstacle(), None);
    }
    let not_listed = Some(Obstacle::Visibility(NotKnown::NotListed));
    // a note that speaks, with no row and under a readable row on the
    // item; a note that cannot be read, under one: the note would decide
    for id in ["unknown", "unknown_hand", "unread_hand"] {
        let l = get(&report, &item_target(id));
        assert_eq!(l.effective.kind, "unresolved", "{id}");
        assert_eq!(l.effective.side, None, "{id}");
        assert_eq!(l.effective.from, Some(item_target(id)), "{id}");
        assert_eq!(l.obstacle(), not_listed, "{id}");
        let why = &l.effective.why;
        for fact in ["no listing of the tab was received", "stash list"] {
            assert!(why.contains(fact), "{id}: {why}");
        }
        assert_eq!(
            why.contains("still cannot be read"),
            id == "unread_hand",
            "{why}"
        );
        // the relation's kind stands; its sentence says the game's
        // statement is not known, never that the site cannot see it
        assert!(l.why.contains("is not known"), "{}", l.why);
        for claim in ["states nothing", "cannot see", "not where the index"] {
            assert!(
                !l.why.contains(claim) && !why.contains(claim),
                "{claim}: {l:?}"
            );
        }
    }
    assert_eq!(
        get(&report, &item_target("unknown")).relation,
        Relation::None
    );
    assert_eq!(
        get(&report, &item_target("unknown_hand")).relation,
        Relation::ManualOnly
    );
    // a tab name that speaks, with no note and no row: from the tab
    let l = get(&report, &item_target("named"));
    assert_eq!(l.effective.kind, "unresolved");
    assert_eq!(l.effective.from, Some(tab_target("x1")));
    assert_eq!(l.obstacle(), not_listed);
    // a readable row on the item is more specific than the tab's name
    let l = get(&report, &item_target("named_hand"));
    assert_eq!(
        (l.effective.side, l.effective.from.clone()),
        (Some(Side::Manual), Some(item_target("named_hand")))
    );
    assert_eq!(l.obstacle(), None);
    // and an unreadable one leaves the price unresolved by itself
    let l = get(&report, &item_target("named_unreadable"));
    assert_eq!(l.effective.kind, "unresolved");
    assert_eq!(l.effective.from, Some(item_target("named_unreadable")));
    assert_eq!(l.obstacle(), Some(Obstacle::Row));
    // plain text, no note, no row: nothing applies, as anywhere
    let l = get(&report, &item_target("bare"));
    assert_eq!((l.effective.kind.as_str(), l.obstacle()), ("none", None));
    assert_eq!(l.effective.why, "nothing applies");
    // the game's statement is not known wherever a text speaks there,
    // whatever decides the price; plain text there is none
    for (id, statement) in [
        ("unknown", "unresolved"),
        ("unknown_hand", "unresolved"),
        ("named_hand", "unresolved"),
        ("named_unreadable", "unresolved"),
        ("unread_hand", "none"),
        ("bare", "none"),
        ("hidden_hand", "none"),
    ] {
        assert_eq!(
            get(&report, &item_target(id)).game_statement(),
            statement,
            "{id}"
        );
    }
    // text that speaks where its tab's visibility is not known is
    // counted apart; plain text there stays under none, an unread note
    // in a plain tab among it, as the two in the tab known not public
    let statements = &report.counts.by_game_statement;
    assert_eq!(statements.get("unresolved"), Some(&5), "{statements:?}");
    assert_eq!(statements.get("none"), Some(&4), "{statements:?}");
    assert_eq!(report.counts.residue, 2);
}

fn character(id: &str, league: Option<&str>, fetched_at: Option<i64>) -> CharacterSnapshot {
    CharacterSnapshot {
        id: id.into(),
        name: id.to_uppercase(),
        league: league.map(str::to_string),
        listed_at: Some(101),
        listed_response: Some(3),
        fetched_at,
        listed: Value::Null,
        fetched: Value::Null,
    }
}

fn place(f: &Option<FetchedLocation>) -> Option<(&str, &str)> {
    f.as_ref().map(|l| (l.kind.as_str(), l.id.as_str()))
}

/// C162 — a status's facts are the report's non-folder containers, each
/// with its own last fetch (never its listing time): two tabs fetched
/// apart, one never fetched and a league-less character never fetched
/// are four places, two fetched, the extremes the two tabs', the folder
/// left out, and the lists' oldest the older of the two listings.
#[test]
fn c162_a_status_counts_its_containers_and_spans_their_fetches() {
    let mut never = tab("t3", None, "Never", "PremiumStash", Value::Null);
    never.fetched_at = None;
    let mut newer = tab("t2", None, "Newer", "PremiumStash", Value::Null);
    newer.fetched_at = Some(150);
    let snap = PricingSnapshot {
        stash_listing: Some(ListingBasis {
            response_id: 2,
            fetched_at: 100,
        }),
        character_listing: Some(ListingBasis {
            response_id: 3,
            fetched_at: 101,
        }),
        tabs: vec![
            tab("f1", None, "Sale", "Folder", Value::Null),
            tab("t1", None, "Dump", "PremiumStash", Value::Null),
            newer,
            never,
        ],
        characters: vec![character("ch2", None, None)],
        ..bare()
    };
    let report = resolve(&snap).unwrap();
    let f = &report.facts;
    assert_eq!((f.places, f.tabs, f.characters, f.fetched), (4, 3, 1, 2));
    // `counts.containers` counts the folder too, and is not this count
    assert_eq!(report.counts.containers, 5);
    assert_eq!(f.span.oldest_fetch, Some(110));
    assert_eq!(place(&f.span.oldest_fetch_location), Some(("stash", "t1")));
    assert_eq!(f.span.newest_fetch, Some(150));
    assert_eq!(place(&f.span.newest_fetch_location), Some(("stash", "t2")));
    assert_eq!(f.span.list_seen, Some(100));
    assert!(f.span.oldest_fetch_age.is_none() && f.span.list_seen_age.is_none());
    let now = 3_800;
    let said = |at: i64| Some(acquisition_store::age::ago(now, Some(at)));
    let aged = report.status(false, now).facts;
    assert_eq!(aged.span.oldest_fetch_age, said(110));
    assert_eq!(aged.span.newest_fetch_age, said(150));
    assert_eq!(aged.span.list_seen_age, said(100));

    // a substash is a place of its own, fetched apart from its parent
    // (the character, never fetched, stays the third)
    let mut sub = tab("s1", Some("m1"), "1", "MapStash", Value::Null);
    sub.fetched_at = Some(170);
    let snap = PricingSnapshot {
        tabs: vec![tab("m1", None, "Maps", "MapStash", Value::Null), sub],
        ..snap
    };
    let f = resolve(&snap).unwrap().facts;
    assert_eq!((f.places, f.fetched), (3, 2));
    assert_eq!(place(&f.span.newest_fetch_location), Some(("stash", "s1")));
}

/// C162 — no items is not no locations: a league whose two listed tabs
/// were fetched empty spans their fetches; one whose only tab was
/// fetched directly, never listed, has no list seen (`never`); one with
/// nothing on record has no place and no list; one with a character
/// listing and no stash listing reads the character listing's.
#[test]
fn c162_a_status_with_no_items_still_says_its_locations_and_lists() {
    let mut a = tab("t1", None, "A", "PremiumStash", Value::Null);
    a.fetched_at = Some(130);
    let snap = PricingSnapshot {
        stash_listing: Some(ListingBasis {
            response_id: 2,
            fetched_at: 100,
        }),
        tabs: vec![a, tab("t2", None, "B", "PremiumStash", Value::Null)],
        ..bare()
    };
    let report = resolve(&snap).unwrap();
    assert_eq!(report.counts.items, 0);
    let f = &report.facts;
    assert_eq!((f.places, f.fetched), (2, 2));
    assert_eq!(
        (f.span.oldest_fetch, f.span.newest_fetch),
        (Some(110), Some(130))
    );
    assert_eq!(f.span.list_seen, Some(100));

    let mut direct = tab("t9", None, "Direct", "PremiumStash", Value::Null);
    direct.listed_at = None;
    direct.listed_response = None;
    let snap = PricingSnapshot {
        tabs: vec![direct],
        ..bare()
    };
    let report = resolve(&snap).unwrap();
    let f = &report.facts;
    assert_eq!((f.places, f.fetched), (1, 1));
    assert_eq!(f.span.list_seen, None);
    let aged = report.status(false, 1_000).facts;
    assert_eq!(aged.span.list_seen_age.as_deref(), Some("never"));

    let f = resolve(&bare()).unwrap().facts;
    assert_eq!((f.places, f.fetched), (0, 0));
    assert_eq!((f.span.oldest_fetch, f.span.list_seen), (None, None));

    let snap = PricingSnapshot {
        character_listing: Some(ListingBasis {
            response_id: 3,
            fetched_at: 101,
        }),
        characters: vec![character("ch1", Some("Standard"), Some(140))],
        ..bare()
    };
    let f = resolve(&snap).unwrap().facts;
    assert_eq!((f.places, f.characters, f.fetched), (1, 1, 1));
    assert_eq!(f.span.list_seen, Some(101));
    assert_eq!(
        place(&f.span.oldest_fetch_location),
        Some(("character", "ch1"))
    );
}

/// C162, C53 — the report carries its facts unaged (the committed
/// fixture holds them so); `status` says their ages at the answer's
/// time, in the document, and `list` and `show` carry the header alone.
#[test]
fn c162_the_status_serializes_its_facts_aged_and_list_and_show_carry_none() {
    let report = resolve(&snapshot()).unwrap();
    let now = report.header.taken_at + 3_600;
    let doc = serde_json::to_value(report.status(false, now)).unwrap();
    let facts = &doc["facts"];
    // the fixture's six tabs but its folder, and its character
    assert_eq!(facts["places"], 7, "{facts}");
    assert_eq!(facts["tabs"], 6, "{facts}");
    assert_eq!(facts["characters"], 1, "{facts}");
    assert_eq!(facts["fetched"], 7, "{facts}");
    assert_eq!(facts["oldest_fetch"], 110, "{facts}");
    assert_eq!(facts["oldest_fetch_age"], "61m ago", "{facts}");
    assert_eq!(facts["oldest_fetch_location"]["id"], "c1", "{facts}");
    assert_eq!(facts["oldest_fetch_location"]["name"], "~price 3 chaos (A)");
    assert_eq!(facts["newest_fetch"], 111, "{facts}");
    assert_eq!(facts["newest_fetch_age"], "61m ago", "{facts}");
    assert_eq!(facts["newest_fetch_location"]["kind"], "character");
    assert_eq!(facts["list_seen"], 100, "{facts}");
    assert_eq!(facts["list_seen_age"], "61m ago", "{facts}");
    let unaged = serde_json::to_value(&report).unwrap();
    assert!(
        unaged["facts"].get("oldest_fetch_age").is_none(),
        "{unaged}"
    );
    let back: ListingReport = serde_json::from_value(doc).unwrap();
    assert_eq!(back.facts.span.list_seen, Some(100));

    let list = serde_json::to_value(report.list_view(ListFilter::default()).unwrap()).unwrap();
    assert!(list.get("facts").is_none(), "{list}");
    let show = serde_json::to_value(report.show_view(&tab_target("t1")).unwrap()).unwrap();
    assert!(show.get("facts").is_none(), "{show}");
}

/// C70 — every listing carries its chain, so a target's coverage is
/// a query: a folder covers its tabs' items without holding any, a
/// parent tab covers its substashes' items beside its own, an
/// ordinary tab's two sets are one.
#[test]
fn c70_a_targets_coverage_is_every_listing_whose_chain_holds_it() {
    let report = resolve(&snapshot()).unwrap();
    let ids = |it: Box<dyn Iterator<Item = &Listing> + '_>| -> Vec<String> {
        it.map(|l| l.subject.target.to_string()).collect()
    };
    let f1 = tab_target("f1");
    assert_eq!(ids(Box::new(report.items_in(&f1))), Vec::<String>::new());
    assert_eq!(
        ids(Box::new(report.items_covered_by(&f1))),
        [
            "item/i-exact",
            "item/i-plain",
            "item/i-invalid",
            "item/i-fifty",
            "item/i-skip"
        ]
    );
    let m1 = tab_target("m1");
    assert_eq!(ids(Box::new(report.items_in(&m1))), Vec::<String>::new());
    assert_eq!(ids(Box::new(report.items_covered_by(&m1))), ["item/i-sub"]);
    let c1 = tab_target("c1");
    assert_eq!(
        ids(Box::new(report.items_in(&c1))),
        ids(Box::new(report.items_covered_by(&c1)))
    );
    let l = get(&report, &item_target("i-sub"));
    assert_eq!(
        l.chain.iter().map(ToString::to_string).collect::<Vec<_>>(),
        ["item/i-sub", "substash/pc/m1/s1", "tab/pc/m1"]
    );
    let l = get(&report, &item_target("i-worn"));
    assert_eq!(
        l.chain.iter().map(ToString::to_string).collect::<Vec<_>>(),
        ["item/i-worn", "character/ch1"]
    );
    // The views carry both sets and refuse a container not on record.
    let view = report.show_view(&f1).unwrap();
    assert!(view.items_here.is_empty());
    assert_eq!(view.items_covered_below.len(), 5);
    assert_eq!(view.container, None);
    let view = report.show_view(&item_target("i-sub")).unwrap();
    assert_eq!(
        view.container.as_ref().map(|c| c.subject.name.as_str()),
        Some("1 (Remove-only)")
    );
    let view = report
        .list_view(ListFilter {
            covered_by: Some(m1.clone()),
            ..ListFilter::default()
        })
        .unwrap();
    assert_eq!(ids(Box::new(view.items.iter())), ["item/i-sub"]);
    assert_eq!(
        ids(Box::new(view.containers.iter())),
        ["tab/pc/m1", "substash/pc/m1/s1"]
    );
    assert_eq!(view.items_on_record, 9);
    assert_eq!(
        report.list_view(ListFilter {
            r#in: Some(tab_target("nope")),
            ..ListFilter::default()
        }),
        None
    );
    // A view is its own contract: it re-reads exactly.
    let text = serde_json::to_string(&view).unwrap();
    assert_eq!(serde_json::from_str::<ListView>(&text).unwrap(), view);
    let show = report.show_view(&m1).unwrap();
    let text = serde_json::to_string(&show).unwrap();
    assert_eq!(serde_json::from_str::<ShowView>(&text).unwrap(), show);
    assert_eq!(
        text.matches(&format!("\"schema\":{LISTING_SCHEMA}"))
            .count(),
        1,
        "{text}"
    );
}

/// A character the listing gave no league is carried by every
/// league's snapshot (the planner's rule); its items are flagged and
/// counted here, never silently attributed.
#[test]
fn a_league_less_characters_items_are_flagged_in_every_leagues_report() {
    let mut snap = snapshot();
    snap.characters.push(CharacterSnapshot {
        id: "ch-none".into(),
        name: "Drifter".into(),
        league: None,
        listed_at: Some(101),
        listed_response: Some(3),
        fetched_at: Some(111),
        listed: json!({ "id": "ch-none", "name": "Drifter" }),
        fetched: Value::Null,
    });
    snap.items.push(item(
        "i-drift",
        "character",
        "ch-none",
        Some("~price 1 chaos"),
    ));
    for league in ["Standard", "Hardcore"] {
        snap.league = league.into();
        let report = resolve(&snap).unwrap();
        let l = get(&report, &item_target("i-drift"));
        assert!(l.subject.league_unknown, "{league}");
        assert!(
            get(
                &report,
                &PriceTarget::Character {
                    id: "ch-none".into()
                }
            )
            .subject
            .league_unknown
        );
        assert!(!get(&report, &item_target("i-worn")).subject.league_unknown);
        assert_eq!(report.counts.league_unknown, 1);
        assert_eq!(report.counts.items, 10);
    }
    // The flag is absent from JSON when false, present when true.
    let report = resolve(&snap).unwrap();
    let text = serde_json::to_string(&report).unwrap();
    assert_eq!(text.matches("\"league_unknown\":true").count(), 2, "{text}");
    assert!(!text.contains("\"league_unknown\":false"));
}

/// The real-scale fixture: the owner's pc/Standard league as
/// `redact-pricing` wrote it — 402
/// tabs, 41 characters, 1,977 items, 16 rows — resolved whole. The
/// counts are read against the file, not against themselves.
mod real_scale {
    use std::collections::BTreeSet;
    use std::time::Instant;

    use super::*;
    use crate::real_scale_fixture::{self, OWNERS_TEST_TAB};

    fn counts(pairs: &[(&str, usize)]) -> BTreeMap<String, usize> {
        pairs.iter().map(|(k, n)| (k.to_string(), *n)).collect()
    }

    /// The fixture's one row of a scope, as a target.
    fn the_row(s: &PricingSnapshot, scope: &str) -> PriceTarget {
        let mut all = rows(s, scope);
        assert_eq!(all.len(), 1, "one {scope} row");
        all.pop().unwrap()
    }

    /// The fixture's rows of one scope, as targets.
    fn rows(s: &PricingSnapshot, scope: &str) -> Vec<PriceTarget> {
        s.buyouts
            .iter()
            .filter(|r| r.scope == scope)
            .map(|r| PriceTarget::from_address(&r.scope, &r.key).unwrap())
            .collect()
    }

    /// C69, C81 — every fact of the owner's league has one listing,
    /// every reference resolves within the file, every count sums to
    /// the items, and the game side reads what the file holds: 50
    /// notes, all in the one public tab, are 49 statements and the
    /// dialog's one residue; 16 `~` tab names are 14 prices and the
    /// two lot ratios a tab name cannot carry (T19); 16 rows are 5
    /// applied and 11 naming another league's facts. The resolve's time
    /// is printed, never asserted (C137): 7 ms in a debug build.
    #[test]
    fn c69_at_real_scale_every_fact_has_one_listing_and_the_counts_are_the_files() {
        let s = real_scale_fixture::snapshot();
        let t = Instant::now();
        let r = resolve(&s).unwrap();
        let took = t.elapsed();
        eprintln!("resolve took {took:?}");

        assert_eq!(
            r.listings.len(),
            s.tabs.len() + s.characters.len() + s.items.len()
        );
        assert_eq!(r.counts.containers, s.tabs.len() + s.characters.len());
        assert_eq!(r.counts.items, s.items.len());
        assert_eq!((r.counts.containers, r.counts.items), (443, 1977));
        let containers: BTreeSet<&PriceTarget> = r
            .listings
            .iter()
            .filter(|l| !l.subject.is_item())
            .map(|l| &l.subject.target)
            .collect();
        assert_eq!(containers.len(), r.counts.containers);
        let mut seen = BTreeSet::new();
        for l in &r.listings {
            assert!(
                seen.insert(&l.subject.target),
                "{} listed twice",
                l.subject.target
            );
            assert_eq!(l.chain[0], l.subject.target);
            for c in &l.chain[1..] {
                assert!(
                    containers.contains(c),
                    "{}: chain names {c}",
                    l.subject.target
                );
            }
            if let Some(loc) = &l.subject.location {
                assert!(
                    containers.contains(loc),
                    "{}: sits in {loc}",
                    l.subject.target
                );
                assert!(l.subject.is_item());
                assert_eq!(l.chain.get(1), Some(loc));
            }
        }

        let c = &r.counts;
        let sum = |m: &BTreeMap<String, usize>| m.values().sum::<usize>();
        assert_eq!(sum(&c.by_relation), c.items);
        assert_eq!(sum(&c.by_effective), c.items);
        assert_eq!(sum(&c.by_game_statement), c.items);
        let items = || r.listings.iter().filter(|l| l.subject.is_item());
        for rel in Relation::ALL {
            assert_eq!(
                c.by_relation[rel.as_str()],
                items().filter(|l| l.relation == rel).count(),
                "{rel}"
            );
        }
        for side in ["game", "manual", "none", "unresolved"] {
            assert_eq!(
                c.by_effective[side],
                items().filter(|l| l.effective.side_word() == side).count(),
                "{side}"
            );
        }
        assert_eq!(
            c.by_relation,
            counts(&[
                ("agree", 0),
                ("conflict", 49),
                ("game_only", 0),
                ("manual_only", 39),
                ("none", 1889)
            ])
        );
        assert_eq!(
            c.by_effective,
            counts(&[
                ("game", 49),
                ("manual", 39),
                ("none", 1889),
                ("unresolved", 0)
            ])
        );
        assert_eq!(
            c.by_game_statement,
            counts(&[
                ("exact", 46),
                ("negotiable", 2),
                ("none", 1928),
                ("skip", 1)
            ])
        );
        assert_eq!(c.game_priced, 48);
        assert_eq!(c.invalid_notes, 1);
        assert_eq!(c.residue, 0);
        assert_eq!(c.inherited, 86);
        assert_eq!(c.league_unknown, 0);
        assert!(s.characters.iter().all(|ch| ch.league.is_some()));

        // Against the file: every note sits in the one public tab
        // with a row on it, so each is a statement or the residue.
        let noted = s.items.iter().filter(|i| i.note.is_some()).count();
        assert_eq!(noted, 50);
        assert_eq!(noted, 46 + 2 + 1 + c.invalid_notes);
        let test_tab = real_scale_fixture::owners_test_tab(&s);
        assert!(
            items()
                .filter(|l| l.game.note.is_some())
                .all(|l| l.subject.location.as_ref() == Some(&test_tab))
        );
        assert_eq!(
            s.tabs
                .iter()
                .filter(|t| t.metadata["public"] == Value::Bool(true))
                .count(),
            13
        );
        // The `~` names: 14 prices, none public but one, and the two
        // lot ratios that read as nothing in a tab name (T19).
        let tilde: Vec<&Listing> = r
            .listings
            .iter()
            .filter(|l| l.subject.name.starts_with('~'))
            .collect();
        assert_eq!(tilde.len(), 16);
        let priced: Vec<&Listing> = tilde
            .iter()
            .copied()
            .filter(|l| {
                l.game
                    .tab_name
                    .as_ref()
                    .is_some_and(|t| t.reading.price().is_some())
            })
            .collect();
        assert_eq!(priced.len(), 14);
        assert_eq!((c.priced_tabs, c.priced_tabs_public), (14, 1));
        assert_eq!(
            priced
                .iter()
                .filter(|l| l.game.public == Some(true))
                .count(),
            1
        );
        for l in tilde.iter().filter(|l| !priced.contains(l)) {
            assert!(l.subject.name.contains('/'), "{}", l.subject.name);
            assert!(
                matches!(
                    l.game.tab_name.as_ref().map(|t| &t.reading),
                    Some(GamePrice::Invalid { .. })
                ),
                "{}: {:?}",
                l.subject.name,
                l.game.tab_name
            );
        }

        // The rows: every one accounted for, none unreadable under
        // this build, the unmatched ones naming another league's
        // items (10) and a tab no longer listed (1) — real data.
        let rows = &r.rows;
        assert_eq!(rows.total, s.buyouts.len());
        assert_eq!((rows.total, rows.applied, rows.other_realm), (16, 5, 0));
        assert_eq!(
            rows.total,
            rows.applied + rows.other_realm + rows.unmatched.len() + rows.unreadable.len()
        );
        assert!(rows.unreadable.is_empty(), "{:?}", rows.unreadable);
        assert_eq!(rows.unmatched.len(), 11);
        assert_eq!(
            rows.unmatched
                .iter()
                .filter(|m| matches!(m.from, PriceTarget::Item { .. }))
                .count(),
            10
        );
        assert!(rows.unmatched.iter().all(|m| r.find(&m.from).is_none()));
    }

    /// C70, C80, C81 — the owner's five applied rows land where the
    /// rules say: the tab row covers the test tab's 80 items, 78 by
    /// inheritance and 2 under their own rows, and the 49 game
    /// statements among them decide over it (a note is level 0, the
    /// tab row level 2); the substash row covers its 5 items under a
    /// parent that holds nothing itself and is not public; the
    /// character's `skip` row covers its 3 items. `list`'s default
    /// selection is exactly these 88, in the four containers on their
    /// chains — the substash's parent among them, since its name is
    /// the one C80 reads.
    #[test]
    fn c70_at_real_scale_the_owners_rows_cover_what_the_rules_say() {
        let s = real_scale_fixture::snapshot();
        let r = resolve(&s).unwrap();
        let tab = real_scale_fixture::owners_test_tab(&s);
        let tab_listing = r.find(&tab).unwrap();
        assert_eq!(tab_listing.subject.name, OWNERS_TEST_TAB);
        assert_eq!(tab_listing.game.public, Some(true));
        let own_row = tab_listing.manual.as_ref().unwrap();
        assert!(!own_row.inherited);
        assert_eq!(own_row.from, tab);

        // An ordinary tab's two sets are one (C70).
        let here: Vec<&Listing> = r.items_in(&tab).collect();
        let covered: Vec<&Listing> = r.items_covered_by(&tab).collect();
        assert_eq!(here.len(), 80);
        assert_eq!(
            here.iter().map(|l| &l.subject.target).collect::<Vec<_>>(),
            covered
                .iter()
                .map(|l| &l.subject.target)
                .collect::<Vec<_>>()
        );
        let item_rows: Vec<PriceTarget> = rows(&s, "item")
            .into_iter()
            .filter(|t| r.find(t).is_some())
            .collect();
        assert_eq!(item_rows.len(), 2);
        let mut inherited = 0;
        let mut game_decided = 0;
        for l in &here {
            let m = l.manual.as_ref().expect("a row covers every item here");
            if m.inherited {
                inherited += 1;
                assert_eq!(m.from, tab);
                assert_eq!(l.chain, [l.subject.target.clone(), tab.clone()]);
            } else {
                assert_eq!(m.from, l.subject.target);
                assert!(item_rows.contains(&l.subject.target));
            }
            assert_eq!(l.game.public, Some(true));
            assert!(!l.game.residue);
            match l.game.reading {
                GamePrice::Exact(_) | GamePrice::Negotiable(_) | GamePrice::Skip => {
                    game_decided += 1;
                    assert_eq!(l.relation, Relation::Conflict, "{}", l.why);
                    assert_eq!(l.effective.side, Some(Side::Game), "{}", l.effective.why);
                    assert_eq!(l.effective.from.as_ref(), Some(&l.subject.target));
                }
                GamePrice::Invalid { .. } => panic!("a tab name read as a price"),
                GamePrice::None => {
                    assert_eq!(l.relation, Relation::ManualOnly, "{}", l.why);
                    assert_eq!(l.effective.side, Some(Side::Manual), "{}", l.effective.why);
                    assert_eq!(l.effective.from.as_ref(), Some(&m.from));
                }
            }
        }
        assert_eq!((inherited, game_decided), (78, 49));
        // The dialog's residue (T18): the note is shown, reads invalid,
        // has no effect, and the tab row applies.
        let residue: Vec<&Listing> = here
            .iter()
            .copied()
            .filter(|l| {
                l.game
                    .note
                    .as_ref()
                    .is_some_and(|n| matches!(n.reading, GamePrice::Invalid { .. }))
            })
            .collect();
        assert_eq!(residue.len(), 1);
        assert_eq!(residue[0].game.note.as_ref().unwrap().text, "~price  chaos");
        assert_eq!(residue[0].game.reading, GamePrice::None);
        assert_eq!(residue[0].relation, Relation::ManualOnly);
        assert_eq!(residue[0].effective.from.as_ref(), Some(&tab));

        // The substash row (C70, C80).
        let substash = the_row(&s, "substash");
        let PriceTarget::Substash { realm, parent, .. } = &substash else {
            unreachable!()
        };
        let parent = PriceTarget::Tab {
            realm: *realm,
            id: parent.clone(),
        };
        let sub_listing = r.find(&substash).unwrap();
        let parent_listing = r.find(&parent).unwrap();
        assert_eq!(parent_listing.subject.name, "Maps (Remove-only)");
        assert_eq!(parent_listing.subject.tab_type.as_deref(), Some("MapStash"));
        assert_ne!(parent_listing.game.public, Some(true));
        assert!(parent_listing.manual.is_none());
        let in_sub: Vec<&Listing> = r.items_in(&substash).collect();
        assert_eq!(in_sub.len(), 5);
        for l in &in_sub {
            let m = l.manual.as_ref().unwrap();
            assert!(m.inherited);
            assert_eq!(m.from, substash);
            assert_eq!(
                l.chain,
                [l.subject.target.clone(), substash.clone(), parent.clone()]
            );
            assert_eq!(l.relation, Relation::ManualOnly);
            assert_eq!(l.effective.side, Some(Side::Manual));
            assert_eq!(l.game.reading, GamePrice::None);
            assert_eq!(
                l.game.substash_name.as_deref(),
                Some(sub_listing.subject.name.as_str())
            );
        }
        assert_eq!(r.items_in(&parent).count(), 0);
        let below: Vec<&Listing> = r.items_covered_by(&parent).collect();
        assert!(in_sub.iter().all(|l| below.contains(l)));
        assert!(below.len() > in_sub.len(), "the parent's other substashes");

        // The character's `skip` row.
        let character = the_row(&s, "character");
        let in_char: Vec<&Listing> = r.items_in(&character).collect();
        assert_eq!(in_char.len(), 3);
        for l in &in_char {
            let m = l.manual.as_ref().unwrap();
            assert!(m.inherited);
            assert_eq!(m.from, character);
            assert_eq!(l.chain, [l.subject.target.clone(), character.clone()]);
            assert_eq!(l.effective.kind, "skip");
            assert_eq!(l.effective.side, Some(Side::Manual));
            assert_eq!(l.game.public, None);
            assert!(!l.subject.league_unknown);
        }
        assert_eq!(r.counts.inherited, 78 + 5 + 3);

        // `list`'s default selection, every one of it (C53: the
        // default lists ten), and the containers it carries.
        let view = r
            .list_view(ListFilter {
                expand: true,
                ..ListFilter::default()
            })
            .unwrap();
        assert_eq!(view.items.len(), 80 + 5 + 3);
        let mut containers: Vec<&PriceTarget> =
            view.containers.iter().map(|c| &c.subject.target).collect();
        containers.sort();
        let mut expected = vec![&tab, &substash, &parent, &character];
        expected.sort();
        assert_eq!(containers, expected);
        assert_eq!(view.items_on_record, 1977);
        let show = r.show_view(&parent).unwrap();
        assert!(show.items_here.is_empty());
        assert_eq!(show.items_covered_below.len(), below.len());
        let show = r.show_view(&tab).unwrap();
        assert_eq!(show.items_here.len(), 80);
        assert!(show.items_covered_below.is_empty());
    }

    /// C53, C70 — the report is its own contract at scale (1.8 MB of
    /// JSON re-reads exactly, `status` is the counts alone), and
    /// `show` of every one of the 443 containers holds its two sets
    /// (C70): what sits here plus what its children hold is what a
    /// row on it covers; a folder holds nothing itself; a substash
    /// and a character have nothing below.
    #[test]
    fn c53_at_real_scale_the_report_round_trips_and_every_container_shows_its_two_sets() {
        let s = real_scale_fixture::snapshot();
        let r = resolve(&s).unwrap();
        let text = serde_json::to_string(&r).unwrap();
        let back: ListingReport = serde_json::from_str(&text).unwrap();
        assert_eq!(back, r);
        assert_eq!(r.summary().counts, r.counts);
        assert!(r.summary().listings.is_empty());

        let t = Instant::now();
        let mut below_total = 0;
        for c in r.listings.iter().filter(|l| !l.subject.is_item()) {
            let target = &c.subject.target;
            let v = r.show_view(target).unwrap();
            assert_eq!(v.listing, *c);
            assert!(v.container.is_none());
            assert_eq!(
                v.items_here.len() + v.items_covered_below.len(),
                r.items_covered_by(target).count(),
                "{target}"
            );
            assert!(
                v.items_here
                    .iter()
                    .all(|l| l.subject.location.as_ref() == Some(target))
            );
            assert!(
                v.items_covered_below
                    .iter()
                    .all(|l| l.subject.location.as_ref() != Some(target))
            );
            if c.subject.tab_type.as_deref() == Some(acquisition_store::FOLDER_TAB_TYPE) {
                assert!(v.items_here.is_empty(), "{target}: a folder holds nothing");
            }
            if !matches!(target, PriceTarget::Tab { .. }) {
                assert!(v.items_covered_below.is_empty(), "{target}");
            }
            below_total += v.items_covered_below.len();
        }
        // What sits below anything is counted once per container
        // above it: an item in a substash under a folder's tab is
        // below both.
        assert!(below_total > 0);
        let took = t.elapsed();
        eprintln!("443 show views took {took:?}");
    }
}

/// An item's listing is a function of its id, its note, whether the note
/// was read, its container's reading and the frame's rows alone
/// ([`Frame::item_in`]): what lets a caller that holds a container's
/// prices keep them while the reading and the rows stand.
mod container {
    use super::*;
    use proptest::prelude::*;

    /// Texts a tab name or a note may carry: a price of each shape,
    /// `skip`, what reads as invalid, and free text.
    const TEXTS: [&str; 5] = [
        "~price 3 chaos",
        "~b/o 1/2 divine",
        "~skip",
        "~price",
        "Dump",
    ];
    const TYPES: [&str; 3] = ["PremiumStash", "Folder", "MapStash"];
    const TABS: usize = 5;
    const CHARACTERS: usize = 3;

    type Tab = (Option<usize>, usize, usize, u8);

    fn pricing_tab(i: usize, (parent, r#type, name, public): Tab) -> PricingTab {
        PricingTab {
            id: format!("t{i}"),
            parent: parent.map(|p| format!("t{p}")),
            name: TEXTS[name].into(),
            r#type: TYPES[r#type].into(),
            idx: Some(i as i64),
            listed_at: Some(100),
            listed_response: Some(2),
            fetched_at: Some(110),
            metadata: match public {
                0 => Value::Null,
                1 => json!({ "public": true }),
                _ => json!({ "public": false }),
            },
        }
    }

    fn character(i: usize, league: bool) -> CharacterSnapshot {
        CharacterSnapshot {
            id: format!("c{i}"),
            name: format!("Exile{i}"),
            league: league.then(|| "Standard".to_string()),
            listed_at: Some(100),
            listed_response: Some(3),
            fetched_at: Some(120),
            listed: Value::Null,
            fetched: Value::Null,
        }
    }

    /// A row on every link a chain has, on another realm's tab, and at an
    /// address that does not read; each value the kind reads, and one a
    /// newer build wrote.
    fn row(kind: u8, a: usize, b: usize, value: u8, revision: i64) -> AnnotationRow {
        let (scope, key) = match kind {
            0 => ("item".to_string(), format!("i{a}")),
            1 => ("tab".into(), format!("pc/t{a}")),
            2 => ("substash".into(), format!("pc/t{b}/t{a}")),
            3 => ("character".into(), format!("c{a}")),
            4 => ("tab".into(), format!("xbox/t{a}")),
            _ => ("tab".into(), "pc".into()),
        };
        AnnotationRow {
            scope,
            key,
            kind: "buyout".into(),
            value: match value {
                0 => json!({ "version": 1, "type": "exact", "amount": "3", "currency": "chaos" }),
                1 => json!({ "version": 1, "type": "no_price" }),
                2 => json!({ "version": 99, "type": "skip" }),
                _ => json!({ "version": 1, "type": "skip" }),
            },
            revision,
            created_at: 50,
            created_at_age: None,
            updated_at: 60,
            updated_at_age: None,
            written_via: "test".into(),
            actor: None,
        }
    }

    fn tab() -> impl Strategy<Value = Tab> {
        (
            prop::option::of(0..TABS),
            0..TYPES.len(),
            0..TEXTS.len(),
            0u8..3,
        )
    }

    /// One frame's tabs and characters, and another's made from them with
    /// some of each replaced: the containers the change reaches read
    /// otherwise, and the rest alike.
    #[allow(clippy::type_complexity)]
    fn two() -> impl Strategy<Value = ((Vec<Tab>, Vec<bool>), (Vec<Tab>, Vec<bool>))> {
        let tabs = prop::collection::vec((tab(), any::<bool>(), tab()), 0..=TABS);
        let characters = prop::collection::vec(
            (any::<bool>(), any::<bool>(), any::<bool>()),
            0..=CHARACTERS,
        );
        (tabs, characters).prop_map(|(tabs, characters)| {
            let one = (
                tabs.iter().map(|(t, _, _)| *t).collect(),
                characters.iter().map(|(l, _, _)| *l).collect(),
            );
            let other = (
                tabs.iter()
                    .map(|(t, keep, other)| if *keep { *t } else { *other })
                    .collect(),
                characters
                    .iter()
                    .map(|(l, keep, other)| if *keep { *l } else { *other })
                    .collect(),
            );
            (one, other)
        })
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(512))]

        /// Two frames over one set of rows, their tabs and characters
        /// partly the same: at every container the two read alike — a
        /// tab, a substash, a folder's child, a character with and
        /// without a league, an id neither holds — every item with a note
        /// read, unread or absent is listed alike, whole, by each frame
        /// and through `item` as through `item_in`.
        #[test]
        fn frames_that_read_a_container_alike_over_equal_rows_list_its_items_alike(
            (one, other) in two(),
            realms in (prop::sample::select(vec!["pc", "pc", "xbox"]),
                       prop::sample::select(vec!["pc", "pc", "xbox"])),
            rows in prop::collection::vec((0u8..6, 0usize..4, 0usize..TABS, 0u8..4), 0..8),
            unread in prop::collection::vec((0u8..6, 0usize..4, 0usize..TABS), 0..2),
            notes in prop::collection::vec(prop::option::of(prop::option::of(0..TEXTS.len())), 1..4),
        ) {
            let buyouts: Vec<AnnotationRow> = rows
                .iter()
                .enumerate()
                .map(|(n, (kind, a, b, v))| row(*kind, *a, *b, *v, n as i64))
                .collect();
            let unreadable: Vec<UnreadableRow> = unread
                .iter()
                .enumerate()
                .map(|(n, (kind, a, b))| {
                    let AnnotationRow { scope, key, .. } = row(*kind, *a, *b, 0, 0);
                    UnreadableRow {
                        scope,
                        key,
                        kind: "buyout".into(),
                        revision: 100 + n as i64,
                        fault: "key must be a string at line 1 column 2".into(),
                    }
                })
                .collect();
            let made = |(tabs, characters): &(Vec<Tab>, Vec<bool>)| {
                (
                    tabs.iter()
                        .enumerate()
                        .map(|(i, t)| pricing_tab(i, *t))
                        .collect::<Vec<_>>(),
                    characters
                        .iter()
                        .enumerate()
                        .map(|(i, l)| character(i, *l))
                        .collect::<Vec<_>>(),
                )
            };
            let (one, other) = (made(&one), made(&other));
            let a = Frame::new(realms.0, &one.0, &one.1, &buyouts, &unreadable).unwrap();
            let b = Frame::new(realms.1, &other.0, &other.1, &buyouts, &unreadable).unwrap();
            let places = (0..=TABS)
                .map(|i| ("stash", format!("t{i}")))
                .chain((0..=CHARACTERS).map(|i| ("character", format!("c{i}"))));
            for (kind, id) in places {
                let (at_a, at_b) = (a.container(kind, &id), b.container(kind, &id));
                if at_a != at_b {
                    continue;
                }
                for (k, note) in notes.iter().enumerate() {
                    let item = format!("i{k}");
                    let text = note.flatten().map(|n| TEXTS[n]);
                    let unread = *note == Some(None);
                    let listed = a.item_in(&item, &at_a, text, unread);
                    prop_assert_eq!(&listed, &b.item_in(&item, &at_b, text, unread));
                    prop_assert_eq!(&listed, &a.item(&item, kind, &id, text, unread));
                    prop_assert_eq!(&listed, &b.item(&item, kind, &id, text, unread));
                }
            }
        }
    }
}
