use super::*;

/// `pc/Standard`, or `pc/` for characters with no league, as a place that
/// holds one tab.
fn at(word: &str) -> Place {
    let (realm, league) = word.split_once('/').unwrap();
    Place {
        tabs: 1,
        ..Place::at(
            Realm::parse(realm).unwrap(),
            (!league.is_empty()).then_some(league),
        )
    }
}

/// The candidates `places` are, beside what else is `known`.
fn listed(places: &[&str], known: &[&str]) -> Candidates {
    let at = |words: &[&str]| words.iter().map(|w| at(w)).collect::<Vec<_>>();
    Candidates {
        places: at(places),
        known: [at(places), at(known)].concat(),
        from_policy: false,
    }
}

/// What [`find`] found, in words: `pc/Standard`, or `several` or, where
/// the targets made the choice, `narrowed`, then each place, and `unheld`
/// where the league named is in none it was chosen from.
fn said(found: Found) -> String {
    let word = |p: &Place| match &p.league {
        Some(league) => format!("{}/{league}", p.realm),
        None => p.realm.to_string(),
    };
    match found {
        Found::One(place) => word(&place),
        Found::Nothing => "nothing".into(),
        Found::Several {
            places,
            narrowed,
            unheld,
        } => format!(
            "{} {}{}",
            if narrowed { "narrowed" } else { "several" },
            places.iter().map(word).collect::<Vec<_>>().join(" "),
            if unheld { " unheld" } else { "" },
        ),
    }
}

/// C235 (the unnamed place) and C236 (a request's places), the whole
/// rule as one table: what is named, the candidates, the places each
/// target is held in, and what is read. What is named is in every answer.
#[test]
fn c235_only_what_is_unnamed_is_resolved_over_what_is_held() {
    let two = ["pc/Std", "pc/New"];
    let realms = ["pc/Std", "xbox/Std"];
    // (realm, league, candidates, targets, found)
    type Row<'a> = (
        &'a str,
        &'a str,
        &'a [&'a str],
        &'a [&'a [&'a str]],
        &'a str,
    );
    let rows: &[Row] = &[
        // named whole: read as named, whatever is held
        ("xbox", "Old", &[], &[], "xbox/Old"),
        ("xbox", "Old", &two, &[&["pc/Std"]], "xbox/Old"),
        // nothing named
        ("", "", &[], &[], "nothing"),
        ("", "", &["poe2/New"], &[], "poe2/New"),
        ("", "", &two, &[], "several pc/Std pc/New"),
        // a character with no league is in no place, and holds its realm
        ("", "", &["pc/"], &[], "nothing"),
        ("", "", &["pc/", "pc/New"], &[], "pc/New"),
        ("", "New", &["pc/"], &[], "pc/New"),
        // a realm alone
        ("pc", "", &[], &[], "nothing"),
        ("xbox", "", &realms, &[], "xbox/Std"),
        ("pc", "", &two, &[], "several pc/Std pc/New"),
        ("sony", "", &realms, &[], "nothing"),
        // a league alone: where it is held, else the only realm held, else
        // each realm held with that league kept
        ("", "New", &[], &[], "nothing"),
        ("", "New", &two, &[], "pc/New"),
        ("", "Std", &realms, &[], "several pc/Std xbox/Std"),
        ("", "Old", &two, &[], "pc/Old"),
        ("", "Old", &realms, &[], "several pc/Old xbox/Old unheld"),
        // targets narrow
        ("", "", &two, &[&["pc/New"]], "pc/New"),
        ("", "", &two, &[&two], "narrowed pc/Std pc/New"),
        ("pc", "", &two, &[&["pc/New"]], "pc/New"),
        ("", "Old", &realms, &[&["xbox/Std"]], "xbox/Old"),
        // together: partly overlapping, one unknown, all unknown
        ("", "", &two, &[&two, &["pc/New"]], "pc/New"),
        ("", "", &two, &[&["pc/New"], &[]], "pc/New"),
        ("", "", &two, &[&[], &[]], "several pc/Std pc/New"),
        // held in no one place, or in none that agrees with what is
        // named: they narrow nothing, and refuse nothing
        (
            "",
            "",
            &two,
            &[&["pc/Std"], &["pc/New"]],
            "several pc/Std pc/New",
        ),
        ("xbox", "", &realms, &[&["pc/Std"]], "xbox/Std"),
        ("", "New", &two, &[&["pc/Std"]], "pc/New"),
        // a target's own place, which is no candidate
        ("", "", &["pc/New"], &[&["pc/Std"]], "pc/Std"),
    ];
    for (realm, league, held, targets, found) in rows {
        let got = looked(realm, league, &listed(held, &[]), targets);
        assert_eq!(got, *found, "{realm} {league} {held:?} {targets:?}");
    }
}

/// [`find`] for a request that takes a league, an empty word one unnamed.
fn looked(realm: &str, league: &str, list: &Candidates, targets: &[&[&str]]) -> String {
    let targets: Vec<Vec<Place>> = targets
        .iter()
        .map(|t| t.iter().map(|w| at(w)).collect())
        .collect();
    let league = (!league.is_empty()).then_some(league);
    said(find(Realm::parse(realm), league, true, list, &targets))
}

/// C236 (a request's places): over a policy's candidates, a target stands
/// where the facts hold it, and a league the facts hold and no candidate
/// has is that target's league, not one held nowhere.
#[test]
fn c236_a_target_is_read_where_the_facts_hold_it_whatever_the_policy_names() {
    let facts = ["pc/Std", "pc/New", "xbox/Std", "xbox/New"];
    let one = listed(&["pc/Set"], &facts);
    let realms = listed(&["pc/Set", "sony/Set"], &facts);
    for (league, list, targets, found) in [
        ("", &one, &[&["xbox/Std"][..]][..], "xbox/Std"),
        ("", &one, &[&["pc/Std"], &["pc/New"]], "pc/Set"),
        ("New", &one, &[&["xbox/New"]], "xbox/New"),
        ("New", &one, &[&["pc/New", "pc/Std"]], "pc/New"),
        (
            "New",
            &one,
            &[&["pc/New", "xbox/New"]],
            "narrowed pc/New xbox/New",
        ),
        // held in no New, the target narrows nothing
        ("New", &one, &[&["xbox/Std"]], "pc/New"),
        (
            "New",
            &realms,
            &[&["xbox/Std"]],
            "several pc/New sony/New unheld",
        ),
        // and what is named alone is settled over the candidates
        ("New", &one, &[], "pc/New"),
        ("Std", &realms, &[], "several pc/Std sony/Std unheld"),
    ] {
        assert_eq!(
            looked("", league, list, targets),
            found,
            "{league} {targets:?}"
        );
    }
    assert_eq!(looked("xbox", "", &one, &[]), "nothing");
}

/// A request that takes no league: the distinct realms of the candidates,
/// each once, so two leagues of one realm are one answer, and each is told
/// with what all its leagues hold.
#[test]
fn c235_a_request_that_takes_no_league_resolves_over_distinct_realms() {
    let find = |realm: &str, held: &[&str], targets: &[&[&str]]| {
        let targets: Vec<Vec<Place>> = targets
            .iter()
            .map(|t| t.iter().map(|w| at(w)).collect())
            .collect();
        let list = listed(held, &[]);
        said(find(Realm::parse(realm), None, false, &list, &targets))
    };
    assert_eq!(find("sony", &["pc/Std"], &[]), "sony");
    assert_eq!(find("", &[], &[]), "nothing");
    assert_eq!(find("", &["pc/Std", "pc/New"], &[]), "pc");
    assert_eq!(find("", &["poe2/"], &[]), "poe2");
    let held = ["pc/Std", "pc/New", "xbox/Std"];
    assert_eq!(find("", &held, &[&["xbox/Std"]]), "xbox");
    assert_eq!(find("", &held, &[]), "several pc xbox");
    let list = listed(&held, &["pc/"]);
    let tabs = |league| list.counted(Place::at(Realm::Pc, league)).tabs;
    assert_eq!(
        (tabs(None), tabs(Some("New")), tabs(Some("Old"))),
        (3, 1, 0)
    );
}

/// A read of stash tabs in a realm GGG serves no stash for is refused in
/// one sentence, its league named or not, with the places it could mean;
/// so is one that names no realm where the policy's places and the facts'
/// are all in such a realm. A stash realm's place beside them is read.
#[test]
fn a_read_of_tabs_where_ggg_serves_no_stash_is_one_refusal() {
    use acquisition_store::{Endpoint, FactsWriter};

    use crate::pricing::Refused;

    let mut store = FactsWriter::open_memory().unwrap();
    let account = Selector::typed("a");
    // nothing on disk: the realm whole is the place, read for its characters
    let refused = resolve(&store, None, Some(Realm::Poe2), None, &Asks::Tabs, &account);
    let refused = refused.unwrap_err();
    let RefusedKind::Place(needed) = &Refused::find(&refused).unwrap().kind else {
        panic!("{refused:?}");
    };
    assert_eq!(needed.listed, Listed::Tabless);
    let whole: Vec<_> = needed.places.0.iter().map(|p| p.said()).collect();
    assert_eq!(whole, ["poe2"]);
    // and so where no realm is named and its one character has no league
    let listed = Endpoint::Characters {
        realm: "poe2".into(),
    };
    let drifter = json!({ "characters": [{ "id": "d", "name": "Drifter" }] });
    store.record(&listed, &json!({}), 200, &drifter, 5).unwrap();
    let refused = resolve(&store, None, None, None, &Asks::Tabs, &account).unwrap_err();
    let refused = Refused::find(&refused).unwrap();
    assert!(
        refused
            .message
            .ends_with("; the store holds poe2: `realm` and `league` name another"),
        "{refused:?}"
    );
    let RefusedKind::Place(needed) = &refused.kind else {
        panic!("{refused:?}");
    };
    let whole: Vec<_> = needed.places.0.iter().map(|p| p.said()).collect();
    assert_eq!(
        (needed.listed, whole),
        (Listed::Tabless, vec!["poe2".to_string()])
    );
    let mages = json!({ "characters": [
        { "id": "m", "name": "Mage", "league": "Standard" },
        { "id": "n", "name": "Monk", "league": "Hardcore" } ] });
    store.record(&listed, &json!({}), 200, &mages, 10).unwrap();
    let policy =
        |realms: Value| SyncPolicy::from_value(&json!({ "version": 3, "realms": realms })).unwrap();
    let mage = json!({ "characters": "all", "max_age_seconds": 60 });
    let every = json!({ "tabs": "all", "max_age_seconds": 60 });
    let of_poe2 = policy(json!({ "poe2": { "leagues": { "Standard": mage } } }));
    let of_both = policy(json!({
        "pc": { "leagues": { "Settlers": every } },
        "poe2": { "leagues": { "Standard": mage } } }));
    let (poe2, none) = (Some(Realm::Poe2), None);
    let sentence =
        "GGG offers no stash tabs for Path of Exile 2, whose items are on its characters";
    // the sentence names the one game the rule holds for
    let stashless = Realm::ALL
        .into_iter()
        .filter(|r| !Family::Stashes.accepts(*r));
    assert_eq!(stashless.collect::<Vec<_>>(), [Realm::Poe2]);
    // (policy, realm, league, what the sentence adds, the places)
    for (policy, realm, league, more, places) in [
        (none, poe2, Some("Standard"), "", &["Standard"][..]),
        // held nowhere, it is read as named
        (none, poe2, Some("New"), "", &["New"]),
        (none, poe2, None, "", &["Hardcore", "Standard"]),
        // the facts' in the realm named, whatever another the policy names
        (Some(&of_both), poe2, Some("Hardcore"), "", &["Hardcore"]),
        (
            none,
            None,
            None,
            "; the store holds poe2 Hardcore, poe2 Standard: `realm` and `league` name another",
            &["Hardcore", "Standard"],
        ),
        (
            none,
            None,
            Some("Standard"),
            "; the store holds poe2 Hardcore, poe2 Standard: `realm` names another",
            &["Standard"],
        ),
        (
            Some(&of_poe2),
            None,
            None,
            "; the sync policy names poe2 Standard: `realm` and `league` name another",
            &["Standard"],
        ),
    ] {
        let refused = resolve(&store, policy, realm, league, &Asks::Tabs, &account).unwrap_err();
        let refused = Refused::find(&refused).unwrap();
        assert_eq!(refused.message, format!("{sentence}{more}"));
        let RefusedKind::Place(needed) = &refused.kind else {
            panic!("{refused:?}");
        };
        assert_eq!(needed.listed, Listed::Tabless);
        let at = |league: &&str| (Realm::Poe2, Some(league.to_string()));
        assert_eq!(
            needed
                .places
                .0
                .iter()
                .map(|p| (p.realm, p.league.clone()))
                .collect::<Vec<_>>(),
            places.iter().map(at).collect::<Vec<_>>(),
        );
    }

    // every other read of the place stands, and so does a stash realm's
    let place = |store: &Store, policy, realm, league, asks: &Asks<'_>| {
        let (realm, league) = resolve(store, policy, realm, league, asks, &account).unwrap();
        format!("{realm} {league}")
    };
    let standard = Some("Standard");
    assert_eq!(
        place(&store, none, poe2, standard, &Asks::League),
        "poe2 Standard"
    );
    assert_eq!(
        place(&store, Some(&of_both), None, None, &Asks::Tabs),
        "pc Settlers"
    );
    let stashes = Endpoint::Stashes {
        realm: "xbox".into(),
        league: "New".into(),
    };
    let tab = json!({ "stashes": [{ "id": "t", "name": "T", "type": "PremiumStash" }] });
    store.record(&stashes, &json!({}), 200, &tab, 10).unwrap();
    for policy in [none, Some(&of_poe2)] {
        assert_eq!(place(&store, policy, None, None, &Asks::Tabs), "xbox New");
    }
}

/// C240 (a refresh request's place is the store's holdings): a request
/// that names no place takes the only one the store holds a live tab or a
/// fetched character in, whatever a stored policy names, since no policy
/// is read; the old selection over the same store still takes the
/// policy's (C236). A character listed and never fetched holds no place,
/// and is reached by its id or in its place named whole. The refusals
/// speak of the store alone.
#[test]
fn c240_a_request_takes_the_stores_one_place_whatever_a_policy_names() {
    use acquisition_store::{Endpoint, FactsWriter};

    use crate::pricing::Refused;
    use crate::{RefreshRequest, RequestWords};

    let request = |words: Value| -> RefreshRequest {
        RefreshRequest::read(serde_json::from_value::<RequestWords>(words).unwrap()).unwrap()
    };
    let (tabs, characters) = (
        request(json!({ "tabs": {} })),
        request(json!({ "characters": {} })),
    );
    let account = Selector::typed("a");
    let mut store = FactsWriter::open_memory().unwrap();
    let place = |store: &Store, realm: &str, league: &str, request: &RefreshRequest| {
        let league = (!league.is_empty()).then_some(league);
        match resolve_request(store, Realm::parse(realm), league, request, &account) {
            Ok((realm, league)) => format!("{realm} {league}"),
            Err(refused) => {
                let refused = Refused::find(&refused).unwrap();
                assert!(!refused.message.contains("policy"), "{refused:?}");
                let RefusedKind::Place(needed) = &refused.kind else {
                    panic!("{refused:?}");
                };
                format!("{}: {}", needed.kind(), refused.message)
            }
        }
    };
    // nothing held: the request says so, and what names a place
    let none = "the store holds no tab and no fetched character in any league";
    assert_eq!(
        place(&store, "", "", &tabs),
        format!("refused: {none}: `realm` and `league` name one")
    );
    assert_eq!(
        place(&store, "", "New", &characters),
        format!("refused: {none}: `realm` names one of pc, xbox, sony, poe2")
    );
    // named whole, it is read as named
    assert_eq!(place(&store, "sony", "New", &tabs), "sony New");

    // the policy names one league and the store holds another
    let stashes = Endpoint::Stashes {
        realm: "xbox".into(),
        league: "New".into(),
    };
    let tab = json!({ "stashes": [{ "id": "t", "name": "T", "type": "PremiumStash" }] });
    store.record(&stashes, &json!({}), 200, &tab, 10).unwrap();
    let every = json!({ "tabs": "all", "characters": "all", "max_age_seconds": 60 });
    let policy = SyncPolicy::from_value(&json!({
        "version": 3, "realms": { "pc": { "leagues": { "Settlers": every } } } }))
    .unwrap();
    let selection = PlanSelection {
        tabs: Some(Selection::All),
        characters: Vec::new(),
        deep: false,
    };
    let old = resolve(
        &store,
        Some(&policy),
        None,
        None,
        &Asks::Selection(&selection),
        &account,
    );
    assert_eq!(old.unwrap(), (Realm::Pc, "Settlers".to_string()));
    assert_eq!(place(&store, "", "", &tabs), "xbox New");

    // characters listed and never fetched hold nothing: the place stands,
    // for a request of characters too
    let listed = Endpoint::Characters { realm: "pc".into() };
    let heroes = json!({ "characters": [
        { "id": "c-std", "name": "Std", "league": "Standard" },
        { "id": "c-hc", "name": "Hc", "league": "Hardcore" },
        { "id": "c-none", "name": "Void" } ] });
    store.record(&listed, &json!({}), 200, &heroes, 20).unwrap();
    assert_eq!(place(&store, "", "", &tabs), "xbox New");
    assert_eq!(place(&store, "", "", &characters), "xbox New");
    // one of them is reached by its id, or by its place named whole; its
    // realm named alone is no place the store holds
    let by_id = request(json!({ "characters": { "ids": ["c-hc"] } }));
    assert_eq!(place(&store, "", "", &by_id), "pc Hardcore");
    assert_eq!(place(&store, "pc", "Hardcore", &characters), "pc Hardcore");
    assert_eq!(
        place(&store, "pc", "", &characters),
        "refused: the store holds xbox New, none in pc: `league` names one"
    );

    // fetched, a character holds its league: two places, and the request
    // is refused with both, each as the store holds it
    let fetched = Endpoint::Character {
        realm: "pc".into(),
        name: "Std".into(),
    };
    let body = json!({ "character": { "id": "c-std", "name": "Std", "league": "Standard",
                                      "equipment": [], "inventory": [] } });
    store.record(&fetched, &json!({}), 200, &body, 30).unwrap();
    let several = "several_places: the store holds pc Standard, xbox New: \
                   `realm` and `league` name one";
    assert_eq!(place(&store, "", "", &characters), several);
    // a request of tabs is refused alike: a place is held by either
    assert_eq!(place(&store, "", "", &tabs), several);
    assert_eq!(place(&store, "xbox", "", &tabs), "xbox New");
    assert_eq!(place(&store, "pc", "", &characters), "pc Standard");
    // and a tab named by its id narrows them to where it is held
    let by_id = request(json!({ "tabs": { "ids": ["t"] } }));
    assert_eq!(place(&store, "", "", &by_id), "xbox New");
}
