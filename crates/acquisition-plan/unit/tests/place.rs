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

/// The candidates `places` are.
fn listed(places: &[&str]) -> Vec<Place> {
    places.iter().map(|w| at(w)).collect()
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
        // a target's own place, which is no candidate: a character listed
        // and never fetched, its league named or not
        ("", "", &["pc/New"], &[&["pc/Std"]], "pc/Std"),
        ("", "New", &["pc/Std"], &[&["xbox/New"]], "xbox/New"),
        ("", "New", &["pc/Std"], &[&["pc/New", "pc/Old"]], "pc/New"),
        ("", "", &["pc/Set"], &[&["pc/Std"], &["pc/New"]], "pc/Set"),
    ];
    for (realm, league, held, targets, found) in rows {
        let got = looked(realm, league, &listed(held), targets);
        assert_eq!(got, *found, "{realm} {league} {held:?} {targets:?}");
    }
}

/// [`find`] for a request that takes a league, an empty word one unnamed.
fn looked(realm: &str, league: &str, list: &[Place], targets: &[&[&str]]) -> String {
    let targets: Vec<Vec<Place>> = targets
        .iter()
        .map(|t| t.iter().map(|w| at(w)).collect())
        .collect();
    let league = (!league.is_empty()).then_some(league);
    said(find(Realm::parse(realm), league, true, list, &targets))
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
        let list = listed(held);
        said(find(Realm::parse(realm), None, false, &list, &targets))
    };
    assert_eq!(find("sony", &["pc/Std"], &[]), "sony");
    assert_eq!(find("", &[], &[]), "nothing");
    assert_eq!(find("", &["pc/Std", "pc/New"], &[]), "pc");
    assert_eq!(find("", &["poe2/"], &[]), "poe2");
    let held = ["pc/Std", "pc/New", "xbox/Std"];
    assert_eq!(find("", &held, &[&["xbox/Std"]]), "xbox");
    assert_eq!(find("", &held, &[]), "several pc xbox");
    let list = listed(&[&held[..], &["pc/"]].concat());
    let tabs = |league| counted(&list, Place::at(Realm::Pc, league)).tabs;
    assert_eq!(
        (tabs(None), tabs(Some("New")), tabs(Some("Old"))),
        (3, 1, 0)
    );
}

/// A read of stash tabs in a realm GGG serves no stash for is refused in
/// one sentence, its league named or not, with the places it could mean;
/// so is one that names no realm where every place held is in such a
/// realm. A stash realm's place beside them is read.
#[test]
fn a_read_of_tabs_where_ggg_serves_no_stash_is_one_refusal() {
    use acquisition_store::{Endpoint, FactsWriter};

    use crate::pricing::Refused;

    let mut store = FactsWriter::open_memory().unwrap();
    let account = Selector::typed("a");
    // a character of PoE2 fetched, in `league` or in none
    let fetched = |store: &mut FactsWriter, name: &str, league: Option<&str>| {
        let endpoint = Endpoint::Character {
            realm: "poe2".into(),
            name: name.into(),
        };
        let mut character = json!({ "id": name, "name": name, "equipment": [], "inventory": [] });
        if let Some(league) = league {
            character["league"] = json!(league);
        }
        let body = json!({ "character": character });
        store.record(&endpoint, &json!({}), 200, &body, 5).unwrap();
    };
    // nothing on disk: the realm whole is the place, read for its characters
    let refused = resolve(&store, Some(Realm::Poe2), None, &Asks::Tabs, &account);
    let refused = refused.unwrap_err();
    let RefusedKind::Place(needed) = &Refused::find(&refused).unwrap().kind else {
        panic!("{refused:?}");
    };
    assert_eq!(needed.listed, Listed::Tabless);
    let whole: Vec<_> = needed.places.0.iter().map(|p| p.said()).collect();
    assert_eq!(whole, ["poe2"]);
    // and so where no realm is named and its one character has no league
    fetched(&mut store, "Drifter", None);
    let refused = resolve(&store, None, None, &Asks::Tabs, &account).unwrap_err();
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
    fetched(&mut store, "Mage", Some("Standard"));
    fetched(&mut store, "Monk", Some("Hardcore"));
    let poe2 = Some(Realm::Poe2);
    let sentence =
        "GGG offers no stash tabs for Path of Exile 2, whose items are on its characters";
    // the sentence names the one game the rule holds for
    let stashless = Realm::ALL
        .into_iter()
        .filter(|r| !Family::Stashes.accepts(*r));
    assert_eq!(stashless.collect::<Vec<_>>(), [Realm::Poe2]);
    // (realm, league, what the sentence adds, the places)
    for (realm, league, more, places) in [
        (poe2, Some("Standard"), "", &["Standard"][..]),
        // held nowhere, it is read as named
        (poe2, Some("New"), "", &["New"]),
        (poe2, None, "", &["Hardcore", "Standard"]),
        (
            None,
            None,
            "; the store holds poe2 Hardcore, poe2 Standard, poe2: `realm` and `league` name another",
            &["Hardcore", "Standard"],
        ),
        (
            None,
            Some("Standard"),
            "; the store holds poe2 Hardcore, poe2 Standard, poe2: `realm` names another",
            &["Standard"],
        ),
    ] {
        let refused = resolve(&store, realm, league, &Asks::Tabs, &account).unwrap_err();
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
    let place = |store: &Store, realm, league, asks: &Asks<'_>| {
        let (realm, league) = resolve(store, realm, league, asks, &account).unwrap();
        format!("{realm} {league}")
    };
    let standard = place(&store, poe2, Some("Standard"), &Asks::League);
    assert_eq!(standard, "poe2 Standard");
    let stashes = Endpoint::Stashes {
        realm: "xbox".into(),
        league: "New".into(),
    };
    let tab = json!({ "stashes": [{ "id": "t", "name": "T", "type": "PremiumStash" }] });
    store.record(&stashes, &json!({}), 200, &tab, 10).unwrap();
    assert_eq!(place(&store, None, None, &Asks::Tabs), "xbox New");
}

/// C236 (a request's places), over a store as it fills: a bare read, a job
/// sent by hand and a refresh take the same place or meet the same
/// refusal, with nothing held, characters listed and never fetched, one
/// place held, and two, each half named and not. A listed character makes
/// its league no place, and is a target by its id or its name all the
/// same.
#[test]
fn c236_a_read_a_job_and_a_refresh_take_one_place_or_meet_one_refusal() {
    use acquisition_store::{Endpoint, FactsWriter};

    use crate::pricing::Refused;
    use crate::{RefreshRequest, RequestWords};

    let request = |words: Value| -> RefreshRequest {
        RefreshRequest::read(serde_json::from_value::<RequestWords>(words).unwrap()).unwrap()
    };
    let account = Selector::typed("a");
    let said = |refused: anyhow::Error| {
        let refused = Refused::find(&refused).unwrap();
        let RefusedKind::Place(needed) = &refused.kind else {
            panic!("{refused:?}");
        };
        format!("{}: {}", needed.kind(), refused.message)
    };
    let word = |settled: Result<(Realm, String)>| match settled {
        Ok((realm, league)) => format!("{realm} {league}"),
        Err(refused) => said(refused),
    };
    let refreshes = [
        json!({ "tabs": {} }),
        json!({ "characters": {} }),
        json!({ "tabs": {}, "characters": {} }),
    ]
    .map(&request);
    // each row of a store's table, asked every way there is: (the realm
    // named, the league named, what every one of them answers); `REALMS`
    // ends a refusal that offers what is sent the realms its endpoints take
    let every = |store: &Store, rows: &[(&str, &str, &str)]| {
        for (realm, league, answer) in rows {
            let at = (Realm::parse(realm), (!league.is_empty()).then_some(*league));
            let read = answer.replace(" of REALMS", "");
            for asks in [Asks::League, Asks::Tabs] {
                let got = word(resolve(store, at.0, at.1, &asks, &account));
                assert_eq!(got, read, "{asks:?} of {realm:?} {league:?}");
            }
            let sent = |family: Family| {
                let takes = Realm::ALL.into_iter().filter(|r| family.accepts(*r));
                let takes: Vec<_> = takes.map(Realm::as_str).collect();
                answer.replace("REALMS", &takes.join(", "))
            };
            let got = word(resolve(store, at.0, at.1, &Asks::Stashes, &account));
            assert_eq!(got, sent(Family::Stashes), "a job of {realm:?} {league:?}");
            for request in &refreshes {
                let got = word(resolve_request(store, at.0, at.1, request, &account));
                let sent = sent(request.family());
                assert_eq!(got, sent, "{request:?} of {realm:?} {league:?}");
            }
        }
    };
    // a job on characters, which takes a realm alone
    let realm = |store: &Store, name: Option<&str>| match resolve_realm(store, None, name, &account)
    {
        Ok(realm) => realm.to_string(),
        Err(refused) => said(refused),
    };
    let by_id = |facet: &str, id: &str| request(json!({ facet: { "ids": [id] } }));
    let refreshed =
        |store: &Store, request| word(resolve_request(store, None, None, &request, &account));

    let mut store = FactsWriter::open_memory().unwrap();
    let none = "refused: the store holds no tab and no fetched character in any league";
    let both = format!("{none}: `realm` and `league` name one");
    let a_league = format!("{none}: `league` names one");
    let a_realm = format!("{none}: `realm` names one of REALMS");
    let nothing: [(&str, &str, &str); 4] = [
        ("", "", &both),
        ("pc", "", &a_league),
        ("", "New", &a_realm),
        ("sony", "New", "sony New"),
    ];
    let of_all = format!("{none}: `realm` names one of pc, xbox, sony, poe2");
    every(&store, &nothing);
    assert_eq!(realm(&store, None), of_all);

    // characters listed alone hold nothing, and each is a target
    let listed = Endpoint::Characters { realm: "pc".into() };
    let heroes = json!({ "characters": [
        { "id": "c-std", "name": "Std", "league": "Standard" },
        { "id": "c-hc", "name": "Hc", "league": "Hardcore" },
        { "id": "c-none", "name": "Void" } ] });
    store.record(&listed, &json!({}), 200, &heroes, 10).unwrap();
    every(&store, &nothing);
    assert_eq!(realm(&store, None), of_all);
    assert_eq!(realm(&store, Some("Hc")), "pc");
    assert_eq!(
        refreshed(&store, by_id("characters", "c-hc")),
        "pc Hardcore"
    );

    // one place held, by a tab listed and never fetched
    let stashes = Endpoint::Stashes {
        realm: "xbox".into(),
        league: "New".into(),
    };
    let tab = json!({ "stashes": [{ "id": "t", "name": "T", "type": "PremiumStash" }] });
    store.record(&stashes, &json!({}), 200, &tab, 20).unwrap();
    every(
        &store,
        &[
            ("", "", "xbox New"),
            ("xbox", "", "xbox New"),
            ("", "New", "xbox New"),
            // held nowhere, a league is read in the only realm held
            ("", "Hardcore", "xbox Hardcore"),
            ("pc", "Hardcore", "pc Hardcore"),
            (
                "pc",
                "",
                "refused: the store holds xbox New, none in pc: `league` names one",
            ),
        ],
    );
    assert_eq!(realm(&store, None), "xbox");
    assert_eq!(realm(&store, Some("Hc")), "pc");
    assert_eq!(
        refreshed(&store, by_id("characters", "c-hc")),
        "pc Hardcore"
    );

    // fetched, a character holds its league: two places held
    let fetched = Endpoint::Character {
        realm: "pc".into(),
        name: "Std".into(),
    };
    let body = json!({ "character": { "id": "c-std", "name": "Std", "league": "Standard",
                                      "equipment": [], "inventory": [] } });
    store.record(&fetched, &json!({}), 200, &body, 30).unwrap();
    every(
        &store,
        &[
            (
                "",
                "",
                "several_places: the store holds pc Standard, xbox New: \
                 `realm` and `league` name one",
            ),
            ("pc", "", "pc Standard"),
            ("xbox", "", "xbox New"),
            ("", "Standard", "pc Standard"),
            (
                "",
                "Old",
                "several_places: no realm held has the league Old, and several realms are held \
                 (pc, xbox): `realm` names one",
            ),
            (
                "sony",
                "",
                "refused: the store holds pc Standard, xbox New, none in sony: `league` names one",
            ),
        ],
    );
    assert_eq!(
        realm(&store, None),
        "several_places: the store holds pc, xbox: `realm` names one"
    );
    // and a tab named by its id narrows them to where it is held
    assert_eq!(refreshed(&store, by_id("tabs", "t")), "xbox New");
    let job = resolve(&store, None, None, &Asks::Stash("t"), &account);
    assert_eq!(word(job), "xbox New");
}
