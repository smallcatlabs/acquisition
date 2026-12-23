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

/// What [`find`] found, in words: `pc/Standard`, or `several` or, where
/// the targets made the choice, `narrowed`, then each place.
fn said(found: Found) -> String {
    let word = |p: &Place| match &p.league {
        Some(league) => format!("{}/{league}", p.realm),
        None => p.realm.to_string(),
    };
    match found {
        Found::One(place) => word(&place),
        Found::Nothing => "nothing".into(),
        Found::Several { places, narrowed } => format!(
            "{} {}",
            if narrowed { "narrowed" } else { "several" },
            places.iter().map(word).collect::<Vec<_>>().join(" ")
        ),
    }
}

/// C235 (the unnamed place) and C236 (where a place is held), the whole
/// rule as one table: what is named, what is held, the places each target
/// is held in, and what is read. What is named is in every answer.
#[test]
fn c235_only_what_is_unnamed_is_resolved_over_what_is_held() {
    let two = ["pc/Std", "pc/New"];
    let realms = ["pc/Std", "xbox/Std"];
    // (realm, league, held, targets, found)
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
        ("", "Old", &realms, &[], "several pc/Old xbox/Old"),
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
        // a target's own place, of no tab or character counted
        ("", "", &["pc/New"], &[&["pc/Std"]], "pc/Std"),
    ];
    for (realm, league, held, targets, found) in rows {
        let held: Vec<Place> = held.iter().map(|w| at(w)).collect();
        let targets: Vec<Vec<Place>> = targets
            .iter()
            .map(|t| t.iter().map(|w| at(w)).collect())
            .collect();
        let realm = Realm::parse(realm);
        let league = (!league.is_empty()).then_some(*league);
        let got = said(find(
            realm,
            league,
            true,
            Family::Characters,
            &held,
            &targets,
        ));
        assert_eq!(got, *found, "{realm:?} {league:?} {held:?} {targets:?}");
    }
    // a target's place in a realm the endpoints refuse is no candidate, as
    // a place held there is none, and the target still counts as known
    let tabs = |held: &[&str], targets: &[&str]| {
        let held: Vec<Place> = held.iter().map(|w| at(w)).collect();
        let targets: Vec<Vec<Place>> = targets.iter().map(|w| vec![at(w)]).collect();
        said(find(None, None, true, Family::Stashes, &held, &targets))
    };
    assert_eq!(tabs(&["pc/New", "poe2/Std"], &["poe2/Std"]), "pc/New");
    let apart = tabs(&two, &["poe2/Std", "pc/New"]);
    assert_eq!(apart, "several pc/Std pc/New");
}

/// A request that takes no league: the distinct realms of what is held,
/// each once with what holds it summed, so two leagues of one realm are
/// one answer.
#[test]
fn c235_a_request_that_takes_no_league_resolves_over_distinct_realms() {
    let find = |realm: &str, held: &[&str], targets: &[&[&str]]| {
        let held: Vec<Place> = held.iter().map(|w| at(w)).collect();
        let targets: Vec<Vec<Place>> = targets
            .iter()
            .map(|t| t.iter().map(|w| at(w)).collect())
            .collect();
        find(
            Realm::parse(realm),
            None,
            false,
            Family::Characters,
            &held,
            &targets,
        )
    };
    assert_eq!(said(find("sony", &["pc/Std"], &[])), "sony");
    assert_eq!(said(find("", &[], &[])), "nothing");
    assert_eq!(said(find("", &["pc/Std", "pc/New"], &[])), "pc");
    assert_eq!(said(find("", &["poe2/"], &[])), "poe2");
    let held = ["pc/Std", "pc/New", "xbox/Std"];
    assert_eq!(said(find("", &held, &[&["xbox/Std"]])), "xbox");
    let Found::Several { places, .. } = find("", &held, &[]) else {
        panic!("two realms are held");
    };
    assert_eq!(
        places
            .iter()
            .map(|p| (p.said(), p.tabs))
            .collect::<Vec<_>>(),
        [("pc".to_string(), 2), ("xbox".to_string(), 1)]
    );
}
