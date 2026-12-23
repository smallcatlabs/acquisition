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
