use super::*;

/// A bare `leagues: 0` beside tabs in seven leagues reads as a
/// contradiction: `league_list` says whether the list was ever fetched,
/// and a fetch that listed none is a fetch, its count still none.
#[test]
fn the_league_list_is_never_fetched_until_a_fetch_even_one_that_lists_none() {
    let mut s = FactsWriter::open_memory().unwrap();
    let status = s.status().unwrap();
    assert_eq!(
        (status.leagues, status.league_list.as_str()),
        (0, "never fetched")
    );
    s.record(
        &Endpoint::Leagues,
        &json!({}),
        200,
        &json!({ "leagues": [] }),
        50,
    )
    .unwrap();
    let status = s.status().unwrap();
    assert_eq!(
        (status.leagues, status.league_list.as_str()),
        (0, "fetched")
    );
}

fn leagues(ids: &[&str]) -> Value {
    json!({ "leagues": ids.iter().map(|id| json!({ "id": id, "realm": "pc" })).collect::<Vec<_>>() })
}

/// C126 (a league the list lacks is a note; retired, its rule and reason
/// at `acquisition-cli/tests/new_league.rs`): this file holds the list as
/// the latest successful response's, never an accumulated table. So a
/// league the game retired is not held, though the `leagues` table, which
/// upserts, still has its row, and a failed response leaves the list it
/// follows.
#[test]
fn a_league_that_left_the_list_is_not_held() {
    let mut s = FactsWriter::open_memory().unwrap();
    s.record(
        &Endpoint::Leagues,
        &json!({}),
        200,
        &leagues(&["Standard", "Mercenaries"]),
        50,
    )
    .unwrap();
    s.record(
        &Endpoint::Leagues,
        &json!({}),
        200,
        &leagues(&["Standard", "Rehearsal"]),
        60,
    )
    .unwrap();
    assert_eq!(
        s.league_list().unwrap(),
        Some(LeagueList {
            fetched_at: 60,
            ids: vec!["Standard".into(), "Rehearsal".into()],
            entries: entries(&["Standard", "Rehearsal"]),
        })
    );
    assert_eq!(
        s.status().unwrap().leagues,
        3,
        "the table keeps the retired row"
    );
    // A failed response is no list: the one before it stands.
    s.record(&Endpoint::Leagues, &json!({}), 503, &leagues(&["Gone"]), 70)
        .unwrap();
    assert_eq!(
        s.league_list().unwrap().map(|l| (l.fetched_at, l.ids)),
        Some((60, vec!["Standard".into(), "Rehearsal".into()]))
    );
}

/// C126: the list is the response recorded last, never the one whose
/// fetch time is largest: a clock set back between two fetches still
/// reads the later list.
#[test]
fn the_later_list_is_read_though_its_clock_ran_back() {
    let mut s = FactsWriter::open_memory().unwrap();
    s.record(
        &Endpoint::Leagues,
        &json!({}),
        200,
        &leagues(&["Standard", "Mercenaries"]),
        100,
    )
    .unwrap();
    s.record(
        &Endpoint::Leagues,
        &json!({}),
        200,
        &leagues(&["Standard", "Rehearsal"]),
        99,
    )
    .unwrap();
    assert_eq!(
        s.league_list().unwrap(),
        Some(LeagueList {
            fetched_at: 99,
            ids: vec!["Standard".into(), "Rehearsal".into()],
            entries: entries(&["Standard", "Rehearsal"]),
        })
    );
}

/// C126: no list before a fetch; a fetch that listed none is a list,
/// fetched, holding nothing.
#[test]
fn a_list_fetched_empty_is_a_fetched_list() {
    let mut s = FactsWriter::open_memory().unwrap();
    assert_eq!(s.league_list().unwrap(), None);
    s.record(&Endpoint::Leagues, &json!({}), 200, &leagues(&[]), 70)
        .unwrap();
    assert_eq!(
        s.league_list().unwrap(),
        Some(LeagueList {
            fetched_at: 70,
            ids: vec![],
            entries: vec![],
        })
    );
}

fn entries(ids: &[&str]) -> Vec<LeagueEntry> {
    ids.iter()
        .map(|id| LeagueEntry {
            id: id.to_string(),
            realm: "pc".into(),
            started_at: None,
        })
        .collect()
}

/// C126's match by realm and league: the list keeps each entry's realm,
/// so `Standard` for pc is not `Standard` for xbox; an entry with no
/// realm is pc's, the realm the list is asked for, and names no other
/// realm's league.
#[test]
fn c126_the_list_holds_a_league_in_its_own_realm_and_a_realmless_entry_in_pc() {
    let mut s = FactsWriter::open_memory().unwrap();
    s.record(
        &Endpoint::Leagues,
        &json!({}),
        200,
        &json!({ "leagues": [ { "id": "Standard", "realm": "pc", "startAt": "2013-01-23T21:00:00Z" },
                              { "id": "Hardcore" } ] }),
        50,
    )
    .unwrap();
    let list = s.league_list().unwrap().unwrap();
    // each entry's start as GGG gives it, none where it gives none
    assert_eq!(
        list.entries,
        vec![
            LeagueEntry {
                id: "Standard".into(),
                realm: "pc".into(),
                started_at: Some(1_358_974_800),
            },
            LeagueEntry {
                id: "Hardcore".into(),
                realm: "pc".into(),
                started_at: None,
            },
        ]
    );
    assert!(list.holds("pc", "Standard"));
    assert!(!list.holds("xbox", "Standard"));
    assert!(list.holds("pc", "Hardcore"));
    assert!(!list.holds("poe2", "Hardcore"));
    assert!(!list.holds("pc", "Mirage"));
}

/// `store status` keeps the union's count and the fetched word (C53,
/// additive) and says the latest list beside them: its count and its
/// fetch, `never` before one.
#[test]
fn status_says_the_latest_list_beside_the_union() {
    let mut s = FactsWriter::open_memory().unwrap();
    let never = s.status().unwrap().league_list_latest;
    assert_eq!(
        (never.count, never.fetched_at, never.fetched_at_age.as_str()),
        (None, None, "never")
    );
    s.record(
        &Endpoint::Leagues,
        &json!({}),
        200,
        &leagues(&["Standard", "Mercenaries"]),
        50,
    )
    .unwrap();
    s.record(
        &Endpoint::Leagues,
        &json!({}),
        200,
        &leagues(&["Standard"]),
        60,
    )
    .unwrap();
    let st = s.status().unwrap();
    assert_eq!((st.leagues, st.league_list.as_str()), (2, "fetched"));
    assert_eq!(
        (
            st.league_list_latest.count,
            st.league_list_latest.fetched_at
        ),
        (Some(1), Some(60))
    );
}

fn item(id: &str, name: &str, x: i64) -> Value {
    json!({ "id": id, "name": name, "typeLine": "Imperial Bow", "baseType": "Imperial Bow", "x": x, "y": 0, "w": 2, "h": 4, "inventoryId": "Stash1", "league": "Standard" })
}

fn stash(id: &str, items: Vec<Value>) -> Value {
    json!({ "stash": { "id": id, "name": format!("tab {id}"), "type": "PremiumStash", "index": 0, "metadata": { "colour": "7c5436" }, "items": items } })
}

fn stash_ep(id: &str) -> Endpoint {
    Endpoint::Stash {
        realm: "pc".into(),
        league: "Standard".into(),
        id: id.into(),
        sub: None,
    }
}

/// The response's envelope as stored, read back.
fn envelope_of(s: &Store, response: i64) -> Value {
    let env: String = s
        .conn
        .query_row(
            "SELECT envelope FROM responses WHERE id = ?1",
            [response],
            |r| r.get(0),
        )
        .unwrap();
    serde_json::from_str(&env).unwrap()
}

/// An item as the response held it, from the rows: its own row's json
/// with each socketed gem's row put back under `socketedItems`.
fn item_from_rows(s: &Store, id: &str, gems: &[&str]) -> Value {
    let mut json = s.item(id).unwrap().unwrap().json;
    if !gems.is_empty() {
        json["socketedItems"] = gems
            .iter()
            .map(|g| s.item(g).unwrap().unwrap().json)
            .collect();
    }
    json
}

/// C29 (bodies as received, items lifted; retired, its rule and reason
/// are this comment): a body is stored as received except where the
/// ingest lifts it, and `items` is the only place to look for an item.
/// Every item array, each `socketedItems` among them, is lifted into
/// `items` but for a granted skill (C57), one row per GGG item id, keyed
/// by its location's full
/// coordinate (realm, league for a stash, kind, id); a tab's `children`
/// become tab rows, its fetch being its substashes' listing (C54). A
/// fetch of a location a listing has retired is withheld: membership is
/// the listing's, and only a listing revives a location. Raw and parsed
/// both would duplicate every body, and raw alone would make every query
/// a body scan and give user state no key. This test and
/// `character_arrays_share_one_location` hold the envelope and the rows
/// giving back the response; `a_withheld_fetch_is_marked_counted_exactly_and_still_validated`
/// the withheld fetch.
#[test]
fn stash_items_are_lifted_and_the_envelope_keeps_the_count() {
    let mut s = FactsWriter::open_memory().unwrap();
    let mut socketed = item("i1", "Foo", 0);
    socketed["socketedItems"] = json!([item("g1", "Gem", 0)]);
    let body = stash("a", vec![socketed, item("i2", "Bar", 2)]);
    let ing = s
        .record(
            &stash_ep("a"),
            &json!({"league":"Standard","id":"a"}),
            200,
            &body,
            100,
        )
        .unwrap();
    assert_eq!((ing.items, ing.added), (3, 3));
    // C29 (bodies as received but at the item seams): the envelope with
    // its count taken out and the rows put back is the response.
    let mut back = envelope_of(&s, ing.response_id);
    back["stash"]
        .as_object_mut()
        .unwrap()
        .shift_remove("_split");
    back["stash"]["items"] = json!([
        item_from_rows(&s, "i1", &["g1"]),
        item_from_rows(&s, "i2", &[])
    ]);
    assert_eq!(back, body);
    let env = envelope_of(&s, ing.response_id);
    assert!(env["stash"].get("items").is_none());
    assert_eq!(env["stash"]["_split"]["items"], 2);
    assert_eq!(env["stash"]["metadata"]["colour"], "7c5436");
    let tabs = s.tabs("pc", "Standard").unwrap();
    assert_eq!(tabs.len(), 1);
    assert_eq!((tabs[0].id.as_str(), tabs[0].item_count), ("a", 3));
    assert!(s.item("i1").unwrap().unwrap().removed_at.is_none());
}

#[test]
fn move_change_remove_become_events() {
    let mut s = FactsWriter::open_memory().unwrap();
    let p = json!({});
    s.record(
        &stash_ep("a"),
        &p,
        200,
        &stash("a", vec![item("i1", "Foo", 0), item("i2", "Bar", 2)]),
        100,
    )
    .unwrap();
    s.record(&stash_ep("b"), &p, 200, &stash("b", vec![]), 100)
        .unwrap();
    // i2 moves a→b (b fetched first: appears in b as moved), i1 changes.
    let ing = s
        .record(
            &stash_ep("b"),
            &p,
            200,
            &stash("b", vec![item("i2", "Bar", 5)]),
            200,
        )
        .unwrap();
    assert_eq!((ing.moved, ing.changed, ing.added), (1, 1, 0));
    let mut i1 = item("i1", "Foo", 0);
    i1["note"] = json!("~b/o 1 chaos");
    let ing = s
        .record(&stash_ep("a"), &p, 200, &stash("a", vec![i1]), 201)
        .unwrap();
    assert_eq!((ing.changed, ing.removed, ing.moved), (1, 0, 0));
    let ev = s.events_since(200, 100).unwrap();
    let kinds: Vec<_> = ev
        .iter()
        .map(|e| (e.item_id.as_str(), e.kind.as_str()))
        .collect();
    // newest first: the change at 201, then the two events of the
    // ingest at 200 in their reverse order
    assert_eq!(
        kinds,
        vec![("i1", "changed"), ("i2", "changed"), ("i2", "moved")]
    );
    assert_eq!(ev[2].from_location.as_deref(), Some("stash/pc/Standard/a"));
    // Now i1 disappears from a entirely.
    let ing = s
        .record(&stash_ep("a"), &p, 200, &stash("a", vec![]), 300)
        .unwrap();
    assert_eq!(ing.removed, 1);
    assert_eq!(s.item("i1").unwrap().unwrap().removed_at, Some(300));
    // And comes back: a move event from its removed state.
    let ing = s
        .record(
            &stash_ep("b"),
            &p,
            200,
            &stash("b", vec![item("i2", "Bar", 5), item("i1", "Foo", 0)]),
            400,
        )
        .unwrap();
    assert_eq!((ing.moved, ing.changed), (1, 1));
    assert_eq!(s.status().unwrap().items, 2);
}

#[test]
fn an_item_without_an_id_is_malformed_and_poisons_nothing() {
    let mut s = FactsWriter::open_memory().unwrap();
    let p = json!({});
    s.record(
        &stash_ep("a"),
        &p,
        200,
        &stash("a", vec![item("i1", "Foo", 0)]),
        100,
    )
    .unwrap();
    // A fetch whose items lack ids is refused whole: the held item is
    // neither removed nor half-replaced, and no response row lands.
    // What does land is the body itself, verbatim, in `refused` — the
    // error names the row and the item's position — so the finding
    // can be read without another fetch (N44: otherwise its refusals
    // leave nothing to look at).
    let body = stash("a", vec![json!({ "name": "NoId", "typeLine": "?" })]);
    let err = s.record(&stash_ep("a"), &p, 200, &body, 200).unwrap_err();
    let malformed = err
        .downcast_ref::<MalformedBody>()
        .unwrap_or_else(|| panic!("{err:#}"));
    assert_eq!(
        malformed.at,
        Some(ItemAt {
            array: "items",
            index: 0,
            socketed: None
        })
    );
    assert_eq!(malformed.kept, Some(1));
    assert_eq!(
        err.to_string(),
        "malformed stash response: missing an `id` on an item at `items[0]` — body kept verbatim, as refused body 1"
    );
    assert!(s.item("i1").unwrap().unwrap().removed_at.is_none());
    let st = s.status().unwrap();
    assert_eq!((st.responses, st.refused_bodies), (1, 1));
    let kept = s.refused(1).unwrap().unwrap();
    assert_eq!(kept.body, Some(body));
    assert_eq!(
        (kept.endpoint.as_str(), kept.fetched_at, kept.status),
        ("stash", 200, 200)
    );
    assert_eq!(
        kept.reason,
        "malformed stash response: missing an `id` on an item at `items[0]`"
    );
    let listed = s.refused_list(10).unwrap();
    assert_eq!(listed.len(), 1);
    assert!(listed[0].body.is_none());
    assert!(s.refused(2).unwrap().is_none());
    // Same for a socketed gem without an id, at its own position.
    let mut bow = item("bow", "Bow", 0);
    bow["socketedItems"] = json!([{ "id": "g0" }, { "typeLine": "Nameless" }]);
    let err = s
        .record(
            &stash_ep("a"),
            &p,
            200,
            &stash("a", vec![item("i1", "Foo", 0), bow]),
            300,
        )
        .unwrap_err();
    let malformed = err
        .downcast_ref::<MalformedBody>()
        .unwrap_or_else(|| panic!("{err:#}"));
    assert_eq!(
        malformed.at,
        Some(ItemAt {
            array: "items",
            index: 1,
            socketed: Some(1)
        })
    );
    assert_eq!(malformed.kept, Some(2));
    assert!(s.item("i1").unwrap().unwrap().removed_at.is_none());
    assert!(s.item("bow").unwrap().is_none());
    // A refused character body names the array it was in — the
    // question a PoE2 `skills` refusal left open.
    let err = s
            .record(
                &Endpoint::Character {
                    realm: "poe2".into(),
                    name: "Hero".into(),
                },
                &json!({ "realm": "poe2", "name": "Hero" }),
                200,
                &json!({ "character": { "id": "c1", "name": "Hero", "equipment": [ item("eq1", "Helm", 0) ], "skills": [ item("s0", "Spark", 0), { "typeLine": "Default Attack" } ] } }),
                400,
            )
            .unwrap_err();
    let malformed = err
        .downcast_ref::<MalformedBody>()
        .unwrap_or_else(|| panic!("{err:#}"));
    assert_eq!(
        malformed.at,
        Some(ItemAt {
            array: "skills",
            index: 1,
            socketed: None
        })
    );
    assert_eq!(s.status().unwrap().refused_bodies, 3);
    assert!(s.characters(None, None).unwrap().is_empty());
    assert_eq!(s.refused(3).unwrap().unwrap().params["realm"], "poe2");
}

/// C145 (a present key of the wrong type is malformed; retired, its rule
/// and reason are this comment): a present
/// key of the wrong type is a malformed body at every seam; an absent
/// optional key is the documented empty, while a listing's required
/// array, absent, is refused as well. `items`, `children`, `socketedItems`,
/// `leagues`, a character's item arrays, a listing's `stashes` or
/// `characters`, present and not an array, refuses the body (C30, a
/// refused body is evidence): kept verbatim in `refused`, retiring
/// nothing, never read as an empty list. The item-id check recurses as
/// the ingest does; a body whose evidence cannot be kept is still refused
/// as malformed, never as a raw storage error; a stash body's own id is
/// checked against the location its params name. An empty list retires
/// every fact its key's location holds, so one type slip would read as a
/// cleared tab, a lost character or a dropped league, and cost a
/// refetch. This test holds each seam's refusal; the next three the
/// absent key, a character's absent arrays and the recursion; the last
/// the evidence that cannot be kept.
#[test]
fn c145_a_present_key_of_the_wrong_type_is_malformed_and_retires_nothing() {
    let mut s = FactsWriter::open_memory().unwrap();
    let p = json!({});
    let hero = Endpoint::Character {
        realm: "pc".into(),
        name: "Hero".into(),
    };
    let mut gem = item("g1", "Gem", 0);
    gem["socketedItems"] = json!([item("g2", "Support", 0)]);
    let mut bow = item("eq1", "Bow", 0);
    bow["socketedItems"] = json!([gem]);
    let maps = json!({ "stash": { "id": "m", "name": "Maps", "type": "MapStash",
            "items": [], "children": [ { "id": "m-1", "name": "", "type": "MapStash" } ] } });
    let stashes = Endpoint::Stashes {
        realm: "pc".into(),
        league: "Standard".into(),
    };
    let characters = Endpoint::Characters { realm: "pc".into() };
    s.record(
        &stashes,
        &p,
        200,
        &json!({ "stashes": [
            { "id": "a", "name": "tab a", "type": "PremiumStash", "index": 0 },
            { "id": "m", "name": "Maps", "type": "MapStash", "index": 1 } ] }),
        90,
    )
    .unwrap();
    s.record(
        &characters,
        &p,
        200,
        &json!({ "characters": [ { "id": "c-hero", "name": "Hero", "league": "Standard" } ] }),
        90,
    )
    .unwrap();
    s.record(
        &stash_ep("a"),
        &p,
        200,
        &stash("a", vec![item("i1", "Foo", 0)]),
        100,
    )
    .unwrap();
    s.record(&stash_ep("m"), &p, 200, &maps, 100).unwrap();
    s.record(
        &hero,
        &p,
        200,
        &json!({ "character": { "id": "c-hero", "name": "Hero", "equipment": [bow] } }),
        100,
    )
    .unwrap();
    s.record(&Endpoint::Leagues, &p, 200, &leagues(&["Standard"]), 100)
        .unwrap();
    let before = s.status().unwrap();
    let list_before = s.league_list().unwrap();

    let mut deep = item("eq1", "Bow", 0);
    deep["socketedItems"] = json!([{ "id": "g1", "typeLine": "Gem", "socketedItems": 7 }]);
    let cases: Vec<(Endpoint, Value, &str)> = vec![
        (
            stash_ep("a"),
            json!({ "stash": { "id": "a", "name": "tab a", "type": "PremiumStash", "items": {} } }),
            "malformed stash response: missing an `items` array",
        ),
        (
            stash_ep("m"),
            json!({ "stash": { "id": "m", "name": "Maps", "type": "MapStash", "items": [], "children": "m-1" } }),
            "malformed stash response: missing a `children` array",
        ),
        (
            hero.clone(),
            json!({ "character": { "id": "c-hero", "name": "Hero", "equipment": [deep] } }),
            "malformed character response: missing a `socketedItems` array at `equipment[0].socketedItems[0]`",
        ),
        (
            Endpoint::Leagues,
            json!({ "leagues": { "id": "Standard" } }),
            "malformed leagues response: missing a `leagues` array",
        ),
        (
            stash_ep("a"),
            json!({ "stash": { "id": "b", "name": "tab b", "type": "PremiumStash", "items": [] } }),
            "malformed stash response: missing a `stash.id` naming the tab the request named",
        ),
        (
            hero.clone(),
            json!({ "character": { "id": "c-hero", "name": "Hero", "equipment": {} } }),
            "malformed character response: missing an `equipment` array",
        ),
        (
            stashes.clone(),
            json!({ "stashes": {} }),
            "malformed stashes response: missing a `stashes` array",
        ),
        (
            characters.clone(),
            json!({ "characters": {} }),
            "malformed characters response: missing a `characters` array",
        ),
    ];
    for (n, (ep, body, words)) in cases.into_iter().enumerate() {
        let err = s.record(&ep, &p, 200, &body, 200).unwrap_err();
        let malformed = err
            .downcast_ref::<MalformedBody>()
            .unwrap_or_else(|| panic!("{err:#}"));
        let row = n as i64 + 1;
        assert_eq!(malformed.kept, Some(row), "{err}");
        assert!(err.to_string().starts_with(words), "{err}");
        assert_eq!(s.refused(row).unwrap().unwrap().body, Some(body));
    }
    let after = s.status().unwrap();
    assert_eq!(after.responses, before.responses, "no response row landed");
    assert_eq!(after.items, before.items, "no item was retired");
    assert_eq!(after.refused_bodies, 8);
    for live in ["i1", "eq1", "g1", "g2"] {
        assert!(
            s.item(live).unwrap().unwrap().removed_at.is_none(),
            "{live}"
        );
    }
    let substash: Option<i64> = s
        .conn
        .query_row("SELECT removed_at FROM tabs WHERE id = 'm-1'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(substash, None, "the substash stands");
    let tabs: Vec<String> = s
        .tabs("pc", "Standard")
        .unwrap()
        .into_iter()
        .map(|t| t.id)
        .collect();
    assert_eq!(tabs, ["a", "m", "m-1"], "the listed tabs stand");
    assert_eq!(
        s.characters(None, None).unwrap().len(),
        1,
        "the listed character stands"
    );
    assert_eq!(
        s.league_list().unwrap(),
        list_before,
        "the league list stands"
    );
}

/// C145: an absent key is the documented empty — a tab fetched with no
/// `children` lists no substash, and a body with no `items` holds none.
#[test]
fn c145_an_absent_key_is_the_documented_empty() {
    let mut s = FactsWriter::open_memory().unwrap();
    let body = json!({ "stash": { "id": "f", "name": "Folder", "type": "Folder" } });
    let ing = s.record(&stash_ep("f"), &json!({}), 200, &body, 1).unwrap();
    assert_eq!(ing.items, 0);
}

/// C145 (an absent key is the documented empty): a character fetch
/// whose item arrays are all absent reconciles its location as a fetch
/// with empty arrays does, so the items it no longer holds are retired.
/// With no seam pushed, `i` would stay live after a fetch that showed
/// the character empty, where an explicit `equipment: []` retires it.
#[test]
fn c145_a_character_fetch_with_every_item_array_absent_retires_its_items() {
    let mut s = FactsWriter::open_memory().unwrap();
    let p = json!({});
    let ep = Endpoint::Character {
        realm: "pc".into(),
        name: "Hero".into(),
    };
    s.record(
        &ep,
        &p,
        200,
        &json!({ "character": { "id": "c", "equipment": [ item("i", "Helm", 0) ] } }),
        100,
    )
    .unwrap();
    assert!(s.item("i").unwrap().unwrap().removed_at.is_none());

    let ing = s
        .record(&ep, &p, 200, &json!({ "character": { "id": "c" } }), 200)
        .unwrap();
    assert_eq!(ing.removed, 1, "{ing:?}");
    assert_eq!(s.item("i").unwrap().unwrap().removed_at, Some(200));
}

/// C145: the id check recurses as the ingest does: a gem two levels
/// down without an id is refused before anything lands, at the
/// position of the item and the first-level gem it is under.
#[test]
fn c145_the_id_check_recurses_as_the_ingest_does() {
    let mut s = FactsWriter::open_memory().unwrap();
    let mut bow = item("bow", "Bow", 0);
    bow["socketedItems"] = json!([{ "id": "g1", "typeLine": "Gem",
            "socketedItems": [ { "typeLine": "Nameless" } ] }]);
    let err = s
        .record(&stash_ep("a"), &json!({}), 200, &stash("a", vec![bow]), 1)
        .unwrap_err();
    let malformed = err
        .downcast_ref::<MalformedBody>()
        .unwrap_or_else(|| panic!("{err:#}"));
    assert_eq!(malformed.missing, "an `id` on an item");
    assert_eq!(
        malformed.at,
        Some(ItemAt {
            array: "items",
            index: 0,
            socketed: Some(0)
        })
    );
    assert!(s.item("bow").unwrap().is_none(), "nothing landed");
}

/// C145: a refusal whose evidence cannot be kept — the `refused` insert
/// fails — is still `MalformedBody`, saying the body is lost, never
/// the raw storage error the daemon would not recognise as a refusal.
#[test]
fn c145_a_refusal_whose_evidence_cannot_be_kept_stays_malformed() {
    let mut s = FactsWriter::open_memory().unwrap();
    s.conn
            .execute_batch(
                "CREATE TRIGGER no_evidence BEFORE INSERT ON refused BEGIN SELECT RAISE(ABORT, 'disk full'); END",
            )
            .unwrap();
    let body = json!({ "stash": { "id": "a", "items": {} } });
    let err = s
        .record(&stash_ep("a"), &json!({}), 200, &body, 1)
        .unwrap_err();
    let malformed = err
        .downcast_ref::<MalformedBody>()
        .unwrap_or_else(|| panic!("a refusal, not the storage error: {err:#}"));
    assert_eq!((malformed.kept, malformed.not_kept), (None, true));
    assert_eq!(
        err.to_string(),
        "malformed stash response: missing an `items` array — the body could not be kept as evidence"
    );
}

#[test]
fn volatile_fields_are_not_changes() {
    let mut s = FactsWriter::open_memory().unwrap();
    let p = json!({});
    let mut a = item("i1", "Veiled", 0);
    a["veiledMods"] = json!(["Prefix04"]);
    s.record(&stash_ep("a"), &p, 200, &stash("a", vec![a.clone()]), 1)
        .unwrap();
    // the identifier drawn anew, and in the shape GGG sends now (N63)
    a["veiledMods"] = json!([
        {"description": "Veiled Prefix", "image": "Prefix01", "flags": {"veiled": true}}
    ]);
    let ing = s
        .record(&stash_ep("a"), &p, 200, &stash("a", vec![a.clone()]), 2)
        .unwrap();
    assert_eq!(ing.changed, 0);
    // A body read in another key order is the same item. Under
    // serde_json's preserve_order a row keeps the order it was read in,
    // so a refetch that orders the keys otherwise, or a row stored
    // sorted before the feature, compares as values, never as text.
    let reversed: serde_json::Map<String, Value> = a
        .as_object()
        .unwrap()
        .iter()
        .rev()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let reversed = Value::Object(reversed);
    assert_ne!(reversed.to_string(), a.to_string(), "the order differs");
    let ing = s
        .record(&stash_ep("a"), &p, 200, &stash("a", vec![reversed]), 3)
        .unwrap();
    assert_eq!(ing.changed, 0);
}

#[test]
fn socketed_gems_are_rows_of_their_own() {
    let mut s = FactsWriter::open_memory().unwrap();
    let mut bow = item("bow", "Bow", 0);
    bow["socketedItems"] = json!([{ "id": "gem1", "typeLine": "Determination", "baseType": "Determination", "socket": 0 }]);
    let ing = s
        .record(&stash_ep("a"), &json!({}), 200, &stash("a", vec![bow]), 1)
        .unwrap();
    assert_eq!(ing.items, 2);
    let gem = s.item("gem1").unwrap().unwrap();
    assert_eq!(gem.socketed_in.as_deref(), Some("bow"));
    assert_eq!(gem.location_id, "a");
    assert!(
        s.item("bow")
            .unwrap()
            .unwrap()
            .json
            .get("socketedItems")
            .is_none()
    );
    assert!(gem.removed_at.is_none());
    // Re-fetch with the gem unsocketed and gone: the gem is removed, the bow unchanged.
    let ing = s
        .record(
            &stash_ep("a"),
            &json!({}),
            200,
            &stash("a", vec![item("bow", "Bow", 0)]),
            2,
        )
        .unwrap();
    assert_eq!((ing.removed, ing.changed), (1, 0));
}

#[test]
fn stash_list_and_substashes_fill_the_tabs_table() {
    let mut s = FactsWriter::open_memory().unwrap();
    let list = json!({ "stashes": [
        { "id": "f1", "name": "Folder", "type": "Folder", "index": 0, "children": [ { "id": "c1", "name": "In folder", "type": "PremiumStash", "index": 1 } ] },
        { "id": "m1", "name": "Maps", "type": "MapStash", "index": 2 },
        { "id": "gone", "name": "Old", "type": "PremiumStash", "index": 3 },
    ]});
    let ep = Endpoint::Stashes {
        realm: "pc".into(),
        league: "Standard".into(),
    };
    s.record(&ep, &json!({}), 200, &list, 10).unwrap();
    let tabs = s.tabs("pc", "Standard").unwrap();
    assert_eq!(
        tabs.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(),
        vec!["f1", "c1", "m1", "gone"]
    );
    assert_eq!(tabs[1].parent.as_deref(), Some("f1"));
    // Fetching the map tab lists substash stubs; fetching one substash lands items under it.
    let map = json!({ "stash": { "id": "m1", "name": "Maps", "type": "MapStash", "items": [], "children": [
            { "id": "s1", "name": "", "type": "MapStash", "parent": "m1", "metadata": { "items": 1, "map": { "name": "Tier 16" } } } ] } });
    s.record(&stash_ep("m1"), &json!({}), 200, &map, 11)
        .unwrap();
    let sub = Endpoint::Stash {
        realm: "pc".into(),
        league: "Standard".into(),
        id: "m1".into(),
        sub: Some("s1".into()),
    };
    let ing = s.record(&sub, &json!({}), 200, &json!({ "stash": { "id": "s1", "name": "", "type": "MapStash", "parent": "m1", "items": [item("map1", "", 0)] } }), 12).unwrap();
    assert_eq!(ing.added, 1);
    let tabs = s.tabs("pc", "Standard").unwrap();
    let s1 = tabs.iter().find(|t| t.id == "s1").unwrap();
    assert_eq!((s1.parent.as_deref(), s1.item_count), (Some("m1"), 1));
    // The next list drops "gone": removed, but the substash (never listed) survives.
    let list2 = json!({ "stashes": [ { "id": "f1", "name": "Folder", "type": "Folder", "index": 0, "children": [ { "id": "c1", "name": "In folder", "type": "PremiumStash", "index": 1 } ] }, { "id": "m1", "name": "Maps", "type": "MapStash", "index": 2 } ] });
    s.record(&ep, &json!({}), 200, &list2, 20).unwrap();
    let ids: Vec<_> = s
        .tabs("pc", "Standard")
        .unwrap()
        .into_iter()
        .map(|t| t.id)
        .collect();
    assert_eq!(ids, vec!["f1", "c1", "m1", "s1"]);
}

#[test]
fn character_arrays_share_one_location() {
    let mut s = FactsWriter::open_memory().unwrap();
    let body = json!({ "character": { "id": "c-hero", "name": "Hero", "league": "Standard", "class": "Witch", "level": 90,
            "inventory": [ item("inv1", "Bag", 0) ], "equipment": [ item("eq1", "Helm", 0) ], "jewels": [] } });
    let ep = Endpoint::Character {
        realm: "pc".into(),
        name: "Hero".into(),
    };
    let ing = s
        .record(&ep, &json!({"name":"Hero"}), 200, &body, 1)
        .unwrap();
    assert_eq!(ing.added, 2);
    // C29: a character's envelope with its counts taken out and each
    // array's rows put back is the response, the empty array included.
    let mut back = envelope_of(&s, ing.response_id);
    let character = back["character"].as_object_mut().unwrap();
    assert_eq!(
        character.shift_remove("_split"),
        Some(json!({ "inventory": 1, "equipment": 1, "jewels": 0 }))
    );
    character.insert("inventory".into(), json!([item_from_rows(&s, "inv1", &[])]));
    character.insert("equipment".into(), json!([item_from_rows(&s, "eq1", &[])]));
    character.insert("jewels".into(), json!([]));
    assert_eq!(back, body);
    let inv = s.item("inv1").unwrap().unwrap();
    assert_eq!(
        (inv.location_kind.as_str(), inv.location_id.as_str()),
        ("character", "c-hero")
    );
    assert_eq!(inv.container.as_deref(), Some("inventory"));
    let ing = s.record(&ep, &json!({"name":"Hero"}), 200, &json!({ "character": { "id": "c-hero", "name": "Hero", "league": "Standard", "inventory": [ item("inv1", "Bag", 0) ], "equipment": [] } }), 2).unwrap();
    assert_eq!(ing.removed, 1);
    let json: String = s
        .conn
        .query_row("SELECT json FROM characters WHERE id = 'c-hero'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert!(json.contains("\"_split\"") && !json.contains("\"inv1\""));
}

#[test]
fn leagues_profile_characters_list() {
    let mut s = FactsWriter::open_memory().unwrap();
    s.record(
        &Endpoint::Leagues,
        &json!({}),
        200,
        &json!({ "leagues": [ { "id": "Standard" }, { "id": "Hardcore" } ] }),
        1,
    )
    .unwrap();
    s.record(
        &Endpoint::Profile,
        &json!({}),
        200,
        &json!({ "uuid": "u-1", "name": "tom" }),
        1,
    )
    .unwrap();
    s.record(&Endpoint::Characters { realm: "pc".into() }, &json!({}), 200, &json!({ "characters": [ { "id": "c-a", "name": "A", "class": "Witch", "level": 3, "league": "Standard" } ] }), 1).unwrap();
    let st = s.status().unwrap();
    assert_eq!((st.leagues, st.characters, st.responses), (2, 1, 3));
    s.record(
        &Endpoint::Characters { realm: "pc".into() },
        &json!({}),
        200,
        &json!({ "characters": [] }),
        2,
    )
    .unwrap();
    assert_eq!(s.status().unwrap().characters, 0);
}

#[test]
fn characters_query_lists_live_rows_with_item_counts() {
    let mut s = FactsWriter::open_memory().unwrap();
    s.record(
        &Endpoint::Characters { realm: "pc".into() },
        &json!({}),
        200,
        &json!({ "characters": [
            { "id": "c-hero", "name": "Hero", "class": "Witch", "level": 90, "league": "Standard" },
            { "id": "c-mule", "name": "Mule", "class": "Scion", "level": 3, "league": "Hardcore" },
        ] }),
        1,
    )
    .unwrap();
    // Fetch fills fetched_at and lifts items into the character location.
    s.record(
            &Endpoint::Character { realm: "pc".into(),
                name: "Hero".into(),
            },
            &json!({"name":"Hero"}),
            200,
            &json!({ "character": { "id": "c-hero", "name": "Hero", "league": "Standard", "class": "Witch", "level": 90,
                "equipment": [ item("eq1", "Bow", 0) ], "inventory": [ item("inv1", "Bag", 1) ] } }),
            2,
        )
        .unwrap();
    let all = s.characters(None, None).unwrap();
    assert_eq!(
        all.iter()
            .map(|c| (c.name.as_str(), c.item_count, c.fetched_at.is_some()))
            .collect::<Vec<_>>(),
        vec![("Mule", 0, false), ("Hero", 2, true)]
    );
    let std_only = s.characters(None, Some("Standard")).unwrap();
    assert_eq!(std_only.len(), 1);
    assert_eq!(std_only[0].name, "Hero");
    // A character no longer listed disappears from the query.
    s.record(
        &Endpoint::Characters { realm: "pc".into() },
        &json!({}),
        200,
        &json!({ "characters": [
            { "id": "c-hero", "name": "Hero", "class": "Witch", "level": 90, "league": "Standard" },
        ] }),
        3,
    )
    .unwrap();
    assert_eq!(s.characters(None, None).unwrap().len(), 1);
}

#[test]
fn rebuild_reextracts_columns() {
    let mut s = FactsWriter::open_memory().unwrap();
    s.record(
        &stash_ep("a"),
        &json!({}),
        200,
        &stash("a", vec![item("i1", "Foo", 0)]),
        1,
    )
    .unwrap();
    s.conn
        .execute("UPDATE items SET name = 'wrong'", [])
        .unwrap();
    assert_eq!(s.rebuild().unwrap(), 1);
    assert_eq!(s.item("i1").unwrap().unwrap().name, "Foo");
}

/// C35 — no fact-side event ever deletes intent; an orphaned annotation is kept and surfaceable.
#[test]
fn intent_survives_fact_removal_and_surfaces_as_orphaned() {
    let mut s = FactsWriter::open_memory().unwrap();
    let mut a = Annotations::open_memory().unwrap();
    s.record(
        &stash_ep("a"),
        &json!({}),
        200,
        &stash("a", vec![item("i1", "Foo", 0)]),
        100,
    )
    .unwrap();
    let via = crate::annotations::test_kinds::via_test();
    a.put::<crate::annotations::test_kinds::Buyout>(
        "item",
        "i1",
        &json!({"version": 1, "price": "1 divine"}),
        None,
        &via,
    )
    .unwrap();
    assert!(s.orphaned_item_annotations(&a).unwrap().rows.is_empty());
    // The item disappears from its tab: the fact side records a removal
    // and touches no intent — the annotation stays, now orphaned.
    s.record(&stash_ep("a"), &json!({}), 200, &stash("a", vec![]), 200)
        .unwrap();
    let orphaned = s.orphaned_item_annotations(&a).unwrap().rows;
    assert_eq!(orphaned.len(), 1);
    assert_eq!(orphaned[0].key, "i1");
    assert_eq!(a.get("item", "i1", "buyout").unwrap().unwrap().revision, 1);
    // The item comes back: the same annotation is attached again.
    s.record(
        &stash_ep("a"),
        &json!({}),
        200,
        &stash("a", vec![item("i1", "Foo", 0)]),
        300,
    )
    .unwrap();
    assert!(s.orphaned_item_annotations(&a).unwrap().rows.is_empty());
    // An annotation on an item this store never saw is orphaned too.
    a.put::<crate::annotations::test_kinds::Note>(
        "item",
        "ghost",
        &json!({"version": 1, "text": "?"}),
        None,
        &via,
    )
    .unwrap();
    assert_eq!(s.orphaned_item_annotations(&a).unwrap().rows.len(), 1);
    // C151: an orphan this build cannot read is named beside the readable
    // ones, never dropped; one on a live item is attached and named nowhere
    // here.
    a.put::<crate::annotations::test_kinds::Note>(
        "item",
        "i1",
        &json!({"version": 1, "text": "kept"}),
        None,
        &via,
    )
    .unwrap();
    for key in ["ghost", "i1"] {
        a.conn
            .execute(
                "UPDATE annotations SET value = '{nope' WHERE key = ?1 AND kind = 'note'",
                [key],
            )
            .unwrap();
    }
    let orphaned = s.orphaned_item_annotations(&a).unwrap();
    assert!(orphaned.rows.is_empty(), "{:?}", orphaned.rows);
    let keys: Vec<&str> = orphaned.unreadable.iter().map(|r| r.key.as_str()).collect();
    assert_eq!(
        keys,
        ["ghost"],
        "the unreadable orphan, and not the attached one"
    );
    assert_eq!(orphaned.unreadable[0].kind, "note");
}

/// A current facts file taken back to what a v9 build left: no record of
/// what a change replaced, no digest triggers, no note columns, no
/// digests, stamped 9. The columns v10 and v11 added are each table's
/// last, so dropping them leaves v9's tables as they were.
pub(crate) const AS_V9: &str = "
    ALTER TABLE item_events DROP COLUMN replaced;
    DROP TRIGGER items_digest_on_insert; DROP TRIGGER items_digest_on_update;
    DROP TRIGGER items_digest_on_delete; DROP TRIGGER tabs_digest_on_place;
    DROP TRIGGER characters_digest_on_place; DROP TRIGGER items_digest_on_displace;
    DROP TRIGGER items_digest_on_displace_by_id; DROP TRIGGER items_note_on_body;
    DROP INDEX items_unmade;
    ALTER TABLE items DROP COLUMN note; ALTER TABLE items DROP COLUMN note_unread;
    ALTER TABLE items DROP COLUMN inventory_id; ALTER TABLE items DROP COLUMN inventory_id_unread;
    ALTER TABLE tabs DROP COLUMN items_digest; ALTER TABLE characters DROP COLUMN items_digest;
    PRAGMA user_version = 9;";

/// A current facts file taken back to what a v10 build left: no record
/// of what a change replaced, stamped 10.
const AS_V10: &str = "ALTER TABLE item_events DROP COLUMN replaced; PRAGMA user_version = 10;";

/// A v8 file: a v9 one without the live indexes, stamped 8.
const AS_V8: &str = "DROP INDEX items_live; DROP INDEX items_live_at; PRAGMA user_version = 8;";

/// Each event of `item`'s, oldest first: its kind and its `replaced`,
/// `None` for SQL null and the JSON it holds otherwise, so a stored
/// JSON `null` is never taken for an event that records nothing.
fn replaced_of(conn: &Connection, item: &str) -> Vec<(String, Option<Value>)> {
    let mut stmt = conn
        .prepare("SELECT kind, replaced FROM item_events WHERE item_id = ?1 ORDER BY id")
        .unwrap();
    stmt.query_map([item], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))
    })
    .unwrap()
    .map(|row| {
        let (kind, replaced) = row.unwrap();
        let replaced = replaced.map(|t| serde_json::from_str(&t).unwrap());
        (kind, replaced)
    })
    .collect()
}

/// A stack of `size` at `x` in tab `a`, its note `note` where given.
fn stack(size: i64, x: i64, note: Option<&str>) -> Value {
    let mut it = item("s1", "", x);
    it["stackSize"] = json!(size);
    if let Some(note) = note {
        it["note"] = json!(note);
    }
    it
}

/// C230 (a change records what it replaced): a `changed` event holds what
/// the change replaced of the stack size and the note, each at the old
/// body's value where the new body's differs, `null` where the old body
/// had none; a change that touched neither holds `{}`; an `added` and a
/// `removed` event hold SQL null. C201 (the facts' history is state the
/// tool keeps): the facts exported and restored, through the store's two
/// doors a backup and a restore take, hold the same record.
#[test]
fn c230_a_change_records_what_it_replaced_and_a_backup_keeps_it() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("facts.db");
    let mut s = FactsWriter::open(&path).unwrap();
    let p = json!({});
    for (body, at) in [
        (stack(20, 0, None), 100),
        (stack(15, 0, Some("~price 1 chaos")), 200),
        (stack(15, 3, Some("~price 1 chaos")), 300),
    ] {
        s.record(&stash_ep("a"), &p, 200, &stash("a", vec![body]), at)
            .unwrap();
    }
    s.record(&stash_ep("a"), &p, 200, &stash("a", vec![]), 400)
        .unwrap();
    let recorded = replaced_of(&s.conn, "s1");
    assert_eq!(
        recorded,
        [
            ("added".to_string(), None),
            (
                "changed".to_string(),
                Some(json!({ "stackSize": 20, "note": null }))
            ),
            ("changed".to_string(), Some(json!({}))),
            ("removed".to_string(), None),
        ]
    );
    let backup = temp.path().join("backup.db");
    let restored = temp.path().join("restored.db");
    Store::open_read_only(&path)
        .unwrap()
        .export(&backup)
        .unwrap();
    drop(s);
    backup::FactsCopy::open(&backup)
        .unwrap()
        .export(&restored)
        .unwrap();
    let back = Store::open_read_only(&restored).unwrap();
    assert_eq!(replaced_of(&back.conn, "s1"), recorded);
}

/// C230 from the released format (facts 8): a file with a change
/// recorded before the column existed migrates, that change holds SQL
/// null, and the first change after the migration records what it
/// replaced.
#[test]
fn c230_a_file_at_the_released_format_migrates_unrecorded_and_records_from_then_on() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("facts.db");
    let mut s = FactsWriter::open(&path).unwrap();
    let p = json!({});
    for (size, at) in [(20, 100), (15, 200)] {
        s.record(
            &stash_ep("a"),
            &p,
            200,
            &stash("a", vec![stack(size, 0, None)]),
            at,
        )
        .unwrap();
    }
    // the file as a v8 build left it
    s.conn.execute_batch(AS_V9).unwrap();
    s.conn.execute_batch(AS_V8).unwrap();
    drop(s);
    let mut s = FactsWriter::open(&path).unwrap();
    assert_eq!(s.revision().unwrap().facts_version, FACT_SCHEMA_VERSION);
    assert_eq!(
        replaced_of(&s.conn, "s1"),
        [("added".to_string(), None), ("changed".to_string(), None),]
    );
    s.record(
        &stash_ep("a"),
        &p,
        200,
        &stash("a", vec![stack(10, 0, None)]),
        300,
    )
    .unwrap();
    assert_eq!(
        replaced_of(&s.conn, "s1")[2],
        ("changed".to_string(), Some(json!({ "stackSize": 15 })))
    );
}

/// Every row of `table`, each column but those `without` names, in
/// rowid order.
fn table_rows(
    conn: &Connection,
    table: &str,
    without: &[&str],
) -> Vec<Vec<rusqlite::types::Value>> {
    let columns: Vec<String> = {
        let mut stmt = conn
            .prepare("SELECT name FROM pragma_table_info(?1)")
            .unwrap();
        stmt.query_map([table], |r| r.get::<_, String>(0))
            .unwrap()
            .filter_map(Result::ok)
            .filter(|c| !without.contains(&c.as_str()))
            .collect()
    };
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {} FROM {table} ORDER BY rowid",
            columns.join(", ")
        ))
        .unwrap();
    stmt.query_map([], |r| (0..columns.len()).map(|i| r.get(i)).collect())
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

/// Facts v10: a file a v9 build left opens at v10 with every item,
/// event, response and location it held as it held them, each item's
/// note columns as ingest makes them and each location's digest
/// settled, each the value an ingest at v10 had written; the migrated
/// `items` hashes the columns in the order a new file has them; a second
/// open changes nothing.
#[test]
fn v9_to_v10_fills_the_note_columns_and_settles_every_digest() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("facts.db");
    let mut s = FactsWriter::open(&path).unwrap();
    s.record(
        &Endpoint::Stashes {
            realm: "pc".into(),
            league: "Standard".into(),
        },
        &json!({}),
        200,
        &json!({ "stashes": [ { "id": "a", "name": "A", "type": "PremiumStash", "index": 0 },
                              { "id": "b", "name": "B", "type": "PremiumStash", "index": 1 } ] }),
        90,
    )
    .unwrap();
    let mut noted = item("i1", "Foo", 0);
    noted["note"] = json!("~price 5 chaos");
    let mut odd = item("i3", "Odd", 4);
    odd["note"] = json!({ "x": 1 });
    s.record(
        &stash_ep("a"),
        &json!({}),
        200,
        &stash("a", vec![noted.clone(), item("i2", "Bar", 2), odd]),
        100,
    )
    .unwrap();
    s.record(
        &stash_ep("a"),
        &json!({}),
        200,
        &stash("a", vec![noted]),
        110,
    )
    .unwrap();
    s.record(&stash_ep("b"), &json!({}), 200, &stash("b", vec![]), 120)
        .unwrap();
    s.record(
        &Endpoint::Characters { realm: "pc".into() },
        &json!({}),
        200,
        &json!({ "characters": [ { "id": "c1", "name": "Exile", "league": "Standard" } ] }),
        130,
    )
    .unwrap();
    let mut worn = item("i4", "Helm", 0);
    worn["inventoryId"] = json!("Helm");
    s.record(
        &Endpoint::Character {
            realm: "pc".into(),
            name: "Exile".into(),
        },
        &json!({}),
        200,
        &json!({ "character": { "id": "c1", "name": "Exile", "league": "Standard", "equipment": [ worn ] } }),
        140,
    )
    .unwrap();
    let added = [
        "note",
        "note_unread",
        "inventory_id",
        "inventory_id_unread",
        "items_digest",
        "replaced",
    ];
    let tables = [
        "responses",
        "items",
        "item_events",
        "tabs",
        "characters",
        "leagues",
        "account",
        "refused",
    ];
    let held = |c: &Connection| -> Vec<Vec<Vec<rusqlite::types::Value>>> {
        tables.iter().map(|t| table_rows(c, t, &added)).collect()
    };
    let made = |c: &Connection| -> Vec<Vec<Vec<rusqlite::types::Value>>> {
        [
            "SELECT id, note, note_unread, inventory_id, inventory_id_unread FROM items ORDER BY id",
            "SELECT id, items_digest FROM tabs ORDER BY id",
            "SELECT id, items_digest FROM characters ORDER BY id",
        ]
        .iter()
        .map(|sql| {
            let mut stmt = c.prepare(sql).unwrap();
            let n = stmt.column_count();
            stmt.query_map([], |r| (0..n).map(|i| r.get(i)).collect())
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap()
        })
        .collect()
    };
    let rows = held(&s.conn);
    let columns = made(&s.conn);
    assert_eq!(
        rows[2].len(),
        6,
        "added, added, added, removed, removed, added"
    );
    s.conn.execute_batch(AS_V9).unwrap();
    assert_eq!(held(&s.conn), rows, "the downgrade moved a row");
    drop(s);
    for _ in 0..2 {
        let s = FactsWriter::open(&path).unwrap();
        assert_eq!(s.revision().unwrap().facts_version, FACT_SCHEMA_VERSION);
        assert_eq!(held(&s.conn), rows);
        assert_eq!(made(&s.conn), columns);
        crate::digest::tests::assert_settled(&s.conn);
        let mut names: Vec<String> = s
            .conn
            .prepare("SELECT name FROM pragma_table_info('items')")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        names.retain(|n| n != "removed_at");
        assert_eq!(names, crate::digest::COLUMNS);
    }
}

/// The tables a backup's facts file is held to (`backup::FactsCopy`) are
/// the schema's own: the list read from `schema.sql`'s text names every
/// table a new store has, so none is passed over by how a line is
/// written.
#[test]
fn the_tables_a_backup_is_held_to_are_every_table_a_new_store_has() {
    let s = FactsWriter::open_memory().unwrap();
    let mut held: Vec<String> = s
        .conn
        .prepare("SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    held.sort();
    let mut named: Vec<&str> = backup::schema_tables().collect();
    named.sort();
    assert_eq!(named, held);
    assert!(named.contains(&"responses"));
}

/// Facts v9: a v8 file gains `items_live` and `items_live_at`,
/// the live items' partial indexes, and no row moves; a second open
/// changes nothing.
#[test]
fn v8_to_v9_adds_the_live_indexes_and_moves_no_row() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().to_path_buf();
    let path = dir.join("facts.db");
    let live_index = |s: &Store| -> Vec<String> {
        let mut stmt = s
                .conn
                .prepare("SELECT sql FROM sqlite_master WHERE type = 'index' AND name LIKE 'items_live%' ORDER BY name")
                .unwrap();
        stmt.query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let rows = |s: &Store| -> Vec<(String, Option<i64>)> {
        let mut stmt = s
            .conn
            .prepare("SELECT id, removed_at FROM items ORDER BY id")
            .unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let mut s = FactsWriter::open(&path).unwrap();
    let fresh = live_index(&s);
    assert_eq!(fresh.len(), 2, "{fresh:?}");
    assert!(
        fresh
            .iter()
            .all(|sql| sql.contains("WHERE removed_at IS NULL")),
        "{fresh:?}"
    );
    let both = stash("a", vec![item("i1", "Foo", 0), item("i2", "Bar", 2)]);
    s.record(&stash_ep("a"), &json!({}), 200, &both, 100)
        .unwrap();
    let one = stash("a", vec![item("i1", "Foo", 0)]);
    s.record(&stash_ep("a"), &json!({}), 200, &one, 200)
        .unwrap();
    let before = rows(&s);
    // the file as a v8 build left it
    s.conn.execute_batch(AS_V9).unwrap();
    s.conn.execute_batch(AS_V8).unwrap();
    drop(s);
    for _ in 0..2 {
        let s = FactsWriter::open(&path).unwrap();
        assert_eq!(live_index(&s), fresh);
        assert_eq!(rows(&s), before);
        assert_eq!(s.revision().unwrap().facts_version, FACT_SCHEMA_VERSION);
    }
}

/// A reader's open of a current file takes no write lock, so it opens
/// while another connection holds one — an ingest in progress — where
/// waiting out the busy timeout would fail it; a file that
/// must migrate still waits for the lock, and acts on the version it
/// reads under it, never the one it read before.
#[test]
fn a_current_file_opens_while_a_writer_holds_the_lock() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().to_path_buf();
    let path = dir.join("facts.db");
    drop(FactsWriter::open(&path).unwrap());
    let writer = Connection::open(&path).unwrap();
    writer.execute_batch("BEGIN IMMEDIATE;").unwrap();
    // No wait, observed rather than timed: a busy handler
    // that counts and refuses, so an open that wanted the lock fails
    // at once with the count above zero.
    static REFUSED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    fn refuse(_attempts: i32) -> bool {
        REFUSED.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        false
    }
    let mut conn = Connection::open(&path).unwrap();
    conn.busy_handler(Some(refuse)).unwrap();
    let s = FactsWriter::init(conn, path.clone());
    assert_eq!(
        REFUSED.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "the open waited on the writer: {:?}",
        s.as_ref().err()
    );
    let s = s.unwrap();
    assert_eq!(s.revision().unwrap().facts_version, FACT_SCHEMA_VERSION);
    drop(s);
    // A file to migrate waits for the writer, then sees its work: two
    // openers racing one v8 file, the writer standing in for the
    // first. The opener reads v8 before the lock; the writer stamps
    // the file newer than this build before it lets go, so an opener
    // that acted on its first read would migrate it, and one that
    // reads again under the lock refuses it.
    writer
        .execute_batch(
            "DROP INDEX items_live; DROP INDEX items_live_at; PRAGMA user_version = 8; COMMIT;",
        )
        .unwrap();
    writer
        .execute_batch("BEGIN IMMEDIATE; PRAGMA user_version = 99;")
        .unwrap();
    // The wait is forced, never timed: the opener's busy handler is
    // the signal that it stands behind the writer's lock, and the
    // writer commits only after that signal, as the write-lock pin
    // below does. An opener that took no lock finishes without the
    // signal, and the assertion after the join says so.
    static WAITS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    fn noticed(_attempts: i32) -> bool {
        WAITS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        std::thread::yield_now();
        true
    }
    let mut conn = Connection::open(&path).unwrap();
    conn.busy_handler(Some(noticed)).unwrap();
    let opened = std::thread::scope(|scope| {
        let opener = scope.spawn(|| FactsWriter::init(conn, path.clone()).map(drop));
        while WAITS.load(std::sync::atomic::Ordering::SeqCst) == 0 && !opener.is_finished() {
            std::thread::yield_now();
        }
        writer.execute_batch("COMMIT;").unwrap();
        opener.join().unwrap()
    });
    assert!(
        WAITS.load(std::sync::atomic::Ordering::SeqCst) > 0,
        "a migrating open took no lock"
    );
    assert_eq!(
        opened.unwrap_err().downcast_ref::<SchemaTooNew>(),
        Some(&SchemaTooNew {
            found: 99,
            supported: FACT_SCHEMA_VERSION
        })
    );
}

/// `record` and `rebuild` take the write lock before their first read (BEGIN
/// IMMEDIATE), so a second writer on the file — `acq store rebuild`
/// beside an ingesting daemon — makes the ingest
/// wait, never fail its upgrade from read to write. Both halves of
/// the SQLite behaviour are pinned. The fault: a deferred transaction
/// that has read, a write committed beside it, then its own write,
/// which SQLite refuses at once (`SQLITE_BUSY_SNAPSHOT`, which no busy
/// handler retries). The wait: a connection holding BEGIN IMMEDIATE
/// while `record` and then `rebuild` begin; each waits and lands once
/// the holder commits. The interleaving is forced, never timed: the
/// store connection's busy handler is the signal that the wait is
/// real, and the holder's commit follows that signal. No sleep. With
/// `record` flipped back to a deferred transaction the test fails at
/// "record began behind a held write lock": SQLite answers a reader
/// promoting itself to a writer beside a held write lock with busy at
/// once, never invoking the busy handler (its deadlock rule), so the
/// ingest failed where it now waits.
#[test]
fn a_writer_beside_the_ingest_makes_it_wait_never_fail_its_upgrade() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("facts.db");
    {
        let mut s = FactsWriter::open(&path).unwrap();
        s.record(
            &stash_ep("a"),
            &json!({}),
            200,
            &stash("a", vec![item("i1", "Foo", 0)]),
            100,
        )
        .unwrap();
    }

    // The fault SQLite has: a deferred writer behind a committed one.
    let deferred = Connection::open(&path).unwrap();
    deferred
        .busy_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    deferred.execute_batch("BEGIN").unwrap();
    let read: i64 = deferred
        .query_row("SELECT COUNT(*) FROM items", [], |r| r.get(0))
        .unwrap();
    assert_eq!(read, 1);
    let beside = Connection::open(&path).unwrap();
    beside
        .execute_batch("BEGIN IMMEDIATE; UPDATE items SET name = 'Bar'; COMMIT;")
        .unwrap();
    let refused = deferred
        .execute("UPDATE items SET name = 'Baz'", [])
        .unwrap_err();
    assert!(
        matches!(
            &refused,
            rusqlite::Error::SqliteFailure(f, _) if f.code == rusqlite::ErrorCode::DatabaseBusy
        ),
        "a deferred write behind a committed one is refused, not retried: {refused:?}"
    );
    deferred.execute_batch("ROLLBACK").unwrap();
    drop(deferred);

    // The wait BEGIN IMMEDIATE buys. The busy handler is a plain fn,
    // so its signal is a static count of its invocations.
    static WAITS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    fn noticed(_attempts: i32) -> bool {
        WAITS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        std::thread::yield_now();
        true
    }
    let mut s = FactsWriter::open(&path).unwrap();
    s.store.conn.busy_handler(Some(noticed)).unwrap();
    let holder = Connection::open(&path).unwrap();
    for round in ["record", "rebuild"] {
        holder
            .execute_batch("BEGIN IMMEDIATE; UPDATE items SET name = 'Held';")
            .unwrap();
        let before = WAITS.load(std::sync::atomic::Ordering::SeqCst);
        let landed = std::thread::scope(|scope| {
            let waiter = scope.spawn(|| match round {
                "record" => s
                    .record(
                        &stash_ep("a"),
                        &json!({}),
                        200,
                        &stash("a", vec![item("i1", "Foo", 0), item("i2", "Bar", 2)]),
                        200,
                    )
                    .map(|ingest| ingest.items),
                _ => s.rebuild(),
            });
            // The signal: the waiter's busy handler has run, so it is
            // behind the holder's lock. A waiter that finished without
            // it did not wait, and the assertion below says so.
            while WAITS.load(std::sync::atomic::Ordering::SeqCst) == before && !waiter.is_finished()
            {
                std::thread::yield_now();
            }
            holder.execute_batch("COMMIT").unwrap();
            waiter.join().unwrap()
        });
        assert!(
            WAITS.load(std::sync::atomic::Ordering::SeqCst) > before,
            "{round} began behind a held write lock"
        );
        assert_eq!(
            landed.unwrap(),
            2,
            "{round} landed after the holder released: an ingest of two, a rebuild of two"
        );
    }
    let names: Vec<String> = {
        let mut stmt = s
            .conn
            .prepare("SELECT name FROM items ORDER BY id")
            .unwrap();
        stmt.query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    assert_eq!(
        names,
        ["Foo", "Bar"],
        "the rebuild re-extracted what the ingest wrote"
    );
}

/// The gate's two facts, staged exactly between them, as the annotation
/// file's `c35_a_create_attempted_between_the_gates_two_reads_cannot_commit_or_cause_a_refusal`
/// stages its own: a connection to an empty facts file carries an
/// authorizer that fires when the table check is prepared, after the
/// stamp was read; there another connection creates the schema, stamps
/// it and tries to commit. `FactsFile::on`, the look both doors read,
/// holds one snapshot across the two reads, so that commit waits and
/// gives up and the reader sees an empty file (0, no tables). Read in two snapshots,
/// it would see stamp 0 beside the new tables, and both doors would tell
/// the owner to delete a store being created.
#[test]
fn the_gates_two_facts_are_one_snapshot_so_a_create_between_them_cannot_be_refused() {
    use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
    use std::sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering},
    };
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("race.db");
    let mut reader = Connection::open(&path).unwrap();
    let fired = Arc::new(AtomicBool::new(false));
    let committed = Arc::new(AtomicU32::new(0));
    let (other_path, fired_in, committed_in) = (path.clone(), fired.clone(), committed.clone());
    reader
        .authorizer(Some(move |ctx: AuthContext<'_>| {
            if let AuthAction::Read { table_name, .. } = ctx.action
                && table_name == "sqlite_master"
                && !fired_in.swap(true, Ordering::SeqCst)
            {
                let other = Connection::open(&other_path).unwrap();
                other
                    .busy_timeout(std::time::Duration::from_millis(200))
                    .unwrap();
                let create = (|| -> rusqlite::Result<()> {
                    other.execute_batch("BEGIN IMMEDIATE")?;
                    other.execute_batch(SCHEMA)?;
                    other.pragma_update(None, "user_version", FACT_SCHEMA_VERSION)?;
                    other.execute_batch("COMMIT")
                })();
                if create.is_ok() {
                    committed_in.fetch_add(1, Ordering::SeqCst);
                } else {
                    let _ = other.execute_batch("ROLLBACK");
                }
            }
            Authorization::Allow
        }))
        .unwrap();
    let read = FactsFile::on(&mut reader).unwrap();
    assert!(fired.load(Ordering::SeqCst), "the staging never fired");
    assert_eq!(
        committed.load(Ordering::SeqCst),
        0,
        "the create committed between the gate's two reads"
    );
    assert_eq!(
        read,
        FactsFile::Behind(Behind::Empty),
        "an empty file, read as one snapshot"
    );
}

/// C124: the version is read before anything is written. A facts file in
/// rollback-journal mode that this build refuses is refused exactly as
/// found — its bytes the same, its journal mode still `delete`, no `-wal`
/// beside it: one stamped newer, one older than the released format
/// (facts 8, below which only development builds wrote), and one stamped
/// 0 that holds tables (a file from before versioning, or a foreign one),
/// each in its words and with its remedy. The control: an empty file is
/// created at this build's version with every index.
#[test]
fn a_file_this_build_refuses_is_refused_before_its_journal_mode_is_touched() {
    let temp = tempfile::tempdir().unwrap();
    for (stamp, says) in [
        (99, "newer than this build's v11"),
        (7, "older than the released format v8"),
        (5, "older than the released format v8"),
        (1, "older than the released format v8"),
        (0, "has content but no schema version"),
    ] {
        let path = temp.path().join(format!("v{stamp}.db"));
        {
            let raw = Connection::open(&path).unwrap();
            raw.execute_batch(&format!(
                "CREATE TABLE tabs (id TEXT); PRAGMA user_version = {stamp};"
            ))
            .unwrap();
            let mode: String = raw
                .query_row("PRAGMA journal_mode", [], |r| r.get(0))
                .unwrap();
            assert_eq!(mode, "delete", "staged in rollback-journal mode");
        }
        let before = file_hash(&path);
        let refused = FactsWriter::open(&path).map(drop).unwrap_err();
        match stamp {
            99 => assert_eq!(
                refused.downcast_ref::<SchemaTooNew>(),
                Some(&SchemaTooNew {
                    found: 99,
                    supported: FACT_SCHEMA_VERSION
                })
            ),
            found => {
                assert_eq!(
                    refused.downcast_ref::<SchemaTooOld>(),
                    Some(&SchemaTooOld {
                        found,
                        path: path.clone()
                    })
                );
                // the file to delete, named, and the remedy
                assert!(
                    refused.to_string().contains(&path.display().to_string())
                        && refused.to_string().contains(FACTS_BELOW_FLOOR_REMEDY),
                    "{refused}"
                );
            }
        }
        assert!(refused.to_string().contains(says), "v{stamp}: {refused}");
        assert_eq!(
            file_hash(&path),
            before,
            "the refused v{stamp} file changed"
        );
        let raw = Connection::open(&path).unwrap();
        let mode: String = raw
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))
            .unwrap();
        assert_eq!(mode, "delete", "the refused file keeps its journal mode");
        assert!(
            !path.with_extension("db-wal").exists(),
            "no WAL side file was written beside a refused file"
        );
    }
    let empty = temp.path().join("empty.db");
    std::fs::write(&empty, b"").unwrap();
    let s = FactsWriter::open(&empty).unwrap();
    assert_eq!(s.revision().unwrap().facts_version, FACT_SCHEMA_VERSION);
    let mut stmt = s
        .conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'index' AND tbl_name = 'items' AND name NOT LIKE 'sqlite_%' ORDER BY name")
        .unwrap();
    let indexes: Vec<String> = stmt
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        indexes,
        [
            "items_live",
            "items_live_at",
            "items_location",
            "items_removed",
            "items_socketed_in",
            "items_unmade"
        ]
    );
}

/// A publish to a bare relative filename has a parent of `Some("")`,
/// and a directory sync that opened "" would fail after the file was
/// published. The helper takes an empty parent as the current
/// directory; `None` and a real directory stand as before. The
/// export's own call is one line on `dest.parent()`, so the helper
/// pin holds it; an end-to-end export to a bare filename would set
/// the process's working directory, process state that needs its own
/// test binary (C122) for a property this pin already holds.
#[test]
fn a_publish_to_a_bare_filename_syncs_the_current_directory() {
    let bare = Path::new("backup.db").parent();
    assert_eq!(
        bare,
        Some(Path::new("")),
        "a bare filename's parent is the empty path"
    );
    sync_dir(bare).unwrap();
    sync_dir(None).unwrap();
    let temp = tempfile::tempdir().unwrap();
    sync_dir(temp.path().join("accounts.json").parent()).unwrap();
}

#[test]
fn endpoint_from_job_kinds() {
    assert_eq!(
        Endpoint::from_job("stash", &json!({"league":"Standard","id":"a","sub":"b"})),
        Some(Endpoint::Stash {
            realm: "pc".into(),
            league: "Standard".into(),
            id: "a".into(),
            sub: Some("b".into())
        })
    );
    assert_eq!(Endpoint::from_job("stash", &json!({})), None);
    assert_eq!(Endpoint::from_job("no-such-kind", &json!({})), None);
    assert_eq!(
        Endpoint::from_job("stashes", &json!({})),
        Some(Endpoint::Stashes {
            realm: "pc".into(),
            league: "Standard".into()
        })
    );
}

/// Ten thousand items: the unchanged re-ingest reports no change. Both
/// ingests' times are printed, never asserted (C137: no test asserts a
/// wall-clock bound a slow machine can miss), and nothing here
/// observes how many transactions either took.
#[test]
fn a_large_tab_reingested_unchanged_reports_nothing() {
    let mut s = FactsWriter::open_memory().unwrap();
    let items: Vec<Value> = (0..10_000)
        .map(|i| item(&format!("i{i}"), "Chaos Orb", i % 24))
        .collect();
    let t = std::time::Instant::now();
    let ing = s
        .record(
            &stash_ep("quad"),
            &json!({}),
            200,
            &stash("quad", items.clone()),
            1,
        )
        .unwrap();
    let first = t.elapsed();
    assert_eq!(ing.added, 10_000);
    let t = std::time::Instant::now();
    let ing = s
        .record(&stash_ep("quad"), &json!({}), 200, &stash("quad", items), 2)
        .unwrap();
    let second = t.elapsed();
    assert_eq!((ing.added, ing.changed, ing.removed), (0, 0, 0));
    eprintln!("10k items: first ingest {first:?}, unchanged re-ingest {second:?}");
}

/// Realm is the coordinate above league (C58): the
/// same league and tab id under two realms are two rows, a listing
/// retires only its own realm's tabs, items carry the request's
/// realm, and a character listing never retires another realm's.
///
/// C60 (the store's realm is the request's; retired, its rule and reason
/// are this paragraph): the store's realm is the request's realm, stamped
/// from the params, never from the entry's `realm` field. The removal
/// rule is realm-scoped, so it may under-retire if lists span realms and
/// never over-retires. The character list is per realm (N42, per-realm
/// character lists), and a realm read per entry could retire another
/// realm's rows.
#[test]
fn realms_keep_the_same_league_and_id_apart() {
    let mut s = FactsWriter::open_memory().unwrap();
    let list = |realm: &str| Endpoint::Stashes {
        realm: realm.into(),
        league: "Standard".into(),
    };
    let body =
        json!({ "stashes": [ { "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 } ] });
    s.record(&list("pc"), &json!({}), 200, &body, 10).unwrap();
    s.record(
        &list("xbox"),
        &json!({ "realm": "xbox", "league": "Standard" }),
        200,
        &body,
        11,
    )
    .unwrap();
    assert_eq!(s.tabs("pc", "Standard").unwrap().len(), 1);
    assert_eq!(s.tabs("xbox", "Standard").unwrap()[0].realm, "xbox");
    // An empty xbox listing retires the xbox row only.
    s.record(
        &list("xbox"),
        &json!({ "realm": "xbox" }),
        200,
        &json!({ "stashes": [] }),
        12,
    )
    .unwrap();
    assert!(s.tabs("xbox", "Standard").unwrap().is_empty());
    assert_eq!(s.tabs("pc", "Standard").unwrap()[0].id, "t1");
    // Items are stamped with the request's realm; search filters on it.
    let ing = s
            .record(
                &Endpoint::Stash {
                    realm: "sony".into(),
                    league: "Standard".into(),
                    id: "s9".into(),
                    sub: None,
                },
                &json!({ "realm": "sony", "league": "Standard", "id": "s9" }),
                200,
                &json!({ "stash": { "id": "s9", "name": "Sony", "type": "PremiumStash", "items": [ item("i1", "Foo", 0) ] } }),
                13,
            )
            .unwrap();
    assert_eq!(ing.added, 1);
    assert_eq!(s.item("i1").unwrap().unwrap().realm, "sony");
    // A poe2 character listing leaves pc's characters alone, its entry
    // stamped with the request's realm though the entry's own `realm`
    // field names another (C60, the realm is the request's).
    s.record(
        &Endpoint::Characters { realm: "pc".into() },
        &json!({}),
        200,
        &json!({ "characters": [ { "id": "c-a", "name": "A", "league": "Standard" } ] }),
        20,
    )
    .unwrap();
    s.record(
        &Endpoint::Characters {
            realm: "poe2".into(),
        },
        &json!({ "realm": "poe2" }),
        200,
        &json!({ "characters": [ { "id": "c-b", "name": "B", "league": "Standard", "realm": "pc" } ] }),
        21,
    )
    .unwrap();
    let names: Vec<(String, String)> = s
        .characters(None, None)
        .unwrap()
        .into_iter()
        .map(|c| (c.realm, c.name))
        .collect();
    assert_eq!(
        names,
        vec![("pc".into(), "A".into()), ("poe2".into(), "B".into())]
    );
    assert_eq!(s.characters(Some("poe2"), None).unwrap().len(), 1);
}

/// Identity is the id; the name is the address (C55): a rename keeps
/// the row and its items (no false moves), a deleted-and-recreated
/// name is a new row that has never been fetched with the old one
/// retired, the listing owns `league`, and a fetched body without an
/// id has no row to land on.
#[test]
fn the_character_key_is_the_id_and_the_name_is_the_address() {
    let mut s = FactsWriter::open_memory().unwrap();
    let list = Endpoint::Characters { realm: "pc".into() };
    let fetch = |name: &str| Endpoint::Character {
        realm: "pc".into(),
        name: name.into(),
    };
    s.record(&list, &json!({}), 200, &json!({ "characters": [ { "id": "c1", "name": "Hero", "league": "Standard", "level": 90 } ] }), 10).unwrap();
    let ing = s
            .record(
                &fetch("Hero"),
                &json!({ "name": "Hero" }),
                200,
                &json!({ "character": { "id": "c1", "name": "Hero", "league": "Standard", "equipment": [ item("eq1", "Helm", 0) ] } }),
                11,
            )
            .unwrap();
    assert_eq!(ing.added, 1);
    // Renamed: the listing names the same id under a new name.
    s.record(&list, &json!({}), 200, &json!({ "characters": [ { "id": "c1", "name": "Champion", "league": "Standard", "level": 91 } ] }), 20).unwrap();
    let rows = s.characters(None, None).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (
            rows[0].id.as_str(),
            rows[0].name.as_str(),
            rows[0].item_count,
            rows[0].fetched_at
        ),
        ("c1", "Champion", 1, Some(11))
    );
    // Fetching by the new name lands on the same row; nothing moved.
    let ing = s
            .record(
                &fetch("Champion"),
                &json!({ "name": "Champion" }),
                200,
                &json!({ "character": { "id": "c1", "name": "Champion", "league": "Standard", "equipment": [ item("eq1", "Helm", 0) ] } }),
                21,
            )
            .unwrap();
    assert_eq!(
        (ing.added, ing.moved, ing.changed, ing.removed),
        (0, 0, 0, 0)
    );
    assert_eq!(s.item("eq1").unwrap().unwrap().location_id, "c1");
    // A fetch authorized under the old address that lands after the
    // rename (separate routes, concurrent sends) must not roll the
    // address back: the listing owns name/class/level once it has
    // named the row; the body's own say stays in json.
    s.record(
            &fetch("Hero"),
            &json!({ "name": "Hero" }),
            200,
            &json!({ "character": { "id": "c1", "name": "Hero", "league": "Standard", "level": 90, "equipment": [ item("eq1", "Helm", 0) ] } }),
            22,
        )
        .unwrap();
    let row = &s.characters(None, None).unwrap()[0];
    assert_eq!((row.name.as_str(), row.level), ("Champion", Some(91)));
    let json: String = s
        .conn
        .query_row("SELECT json FROM characters WHERE id = 'c1'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert!(json.contains("\"Hero\""));
    // The listing owns league: a later fetch saying otherwise does not
    // move the coverage coordinate (its body keeps its own say).
    s.record(
        &list,
        &json!({}),
        200,
        &json!({ "characters": [ { "id": "c1", "name": "Champion", "league": "Hardcore" } ] }),
        30,
    )
    .unwrap();
    s.record(
            &fetch("Champion"),
            &json!({ "name": "Champion" }),
            200,
            &json!({ "character": { "id": "c1", "name": "Champion", "league": "Standard", "equipment": [ item("eq1", "Helm", 0) ] } }),
            31,
        )
        .unwrap();
    assert_eq!(
        s.characters(None, None).unwrap()[0].league.as_deref(),
        Some("Hardcore")
    );
    // …and its items take the row's coordinate, not the body's.
    assert_eq!(
        s.item("eq1").unwrap().unwrap().league.as_deref(),
        Some("Hardcore")
    );
    // Deleted and recreated under the old name: a new id, never
    // fetched, and the old row retired — a name-keyed store would have
    // inherited c1's freshness and never fetched the new one.
    s.record(
            &fetch("Champion"),
            &json!({ "name": "Champion" }),
            200,
            &json!({ "character": { "id": "c1", "name": "Champion", "league": "Standard", "equipment": [ item("eq1", "Helm", 0) ] } }),
            35,
        )
        .unwrap();
    let ing = s
        .record(
            &list,
            &json!({}),
            200,
            &json!({ "characters": [ { "id": "c2", "name": "Hero", "league": "Standard" } ] }),
            40,
        )
        .unwrap();
    let rows = s.characters(None, None).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (rows[0].id.as_str(), rows[0].fetched_at, rows[0].item_count),
        ("c2", None, 0)
    );
    // The retired character's items went with it: retired, with a
    // removed event.
    assert_eq!(ing.removed, 1);
    assert!(s.item("eq1").unwrap().unwrap().removed_at.is_some());
    let removed_events: i64 = s
            .conn
            .query_row(
                "SELECT count(*) FROM item_events WHERE item_id = 'eq1' AND kind = 'removed' AND from_location = 'character/pc/c1' AND at = 40",
                [],
                |r| r.get(0),
            )
            .unwrap();
    assert_eq!(removed_events, 1);
    let err = s
        .record(
            &fetch("Hero"),
            &json!({ "name": "Hero" }),
            200,
            &json!({ "character": { "name": "Hero" } }),
            41,
        )
        .unwrap_err();
    assert!(err.downcast_ref::<MalformedBody>().is_some(), "{err:#}");
}

/// C56 (every item row records its array; retired, its rule and reason
/// are this comment): every item row records the array it came from
/// (`container`, an ingest fact), and `skills` (PoE2), `guardian` and
/// `wickerman` (PoE1) are lifted arrays. An item-shaped array a character
/// body carries under any other name is the drift tripwire: counted,
/// shown in `store status`, never lifted, never a failure. A guardian's
/// items carry the character's own slot names, so the item alone cannot
/// say which array it sits in. This test holds the containers and the
/// lifted arrays; `an_unknown_item_array_trips_the_drift_counter_without_failing`
/// the tripwire; `acquisition-cli/src/store_cmd.rs` its `store status`
/// line.
///
/// Every item row records the array it came from: a guardian's helm
/// and the character's own are distinguishable only by that, and a
/// move between arrays is a `changed` event even with identical json.
/// 3.30's `wickerman` (the Viscera attached to the league's Wickerman,
/// N53) is a lifted array like the rest: its items are rows and the
/// drift counter stays at nought.
#[test]
fn container_is_an_ingest_fact_and_moving_between_arrays_is_a_change() {
    let mut s = FactsWriter::open_memory().unwrap();
    let ep = Endpoint::Character {
        realm: "pc".into(),
        name: "Hero".into(),
    };
    let helm = |id: &str| json!({ "id": id, "name": "", "typeLine": "Iron Hat", "baseType": "Iron Hat", "inventoryId": "Helm", "x": 0, "y": 0 });
    s.record(
            &ep,
            &json!({ "name": "Hero" }),
            200,
            &json!({ "character": { "id": "c1", "name": "Hero",
                "equipment": [ helm("own") ], "guardian": [ helm("pet") ], "skills": [ item("sk", "Skill", 0) ] } }),
            1,
        )
        .unwrap();
    let own = s.item("own").unwrap().unwrap();
    let pet = s.item("pet").unwrap().unwrap();
    assert_eq!(own.container.as_deref(), Some("equipment"));
    assert_eq!(pet.container.as_deref(), Some("guardian"));
    assert_eq!(
        s.item("sk").unwrap().unwrap().container.as_deref(),
        Some("skills")
    );
    assert_eq!(own.location_id, pet.location_id);
    // Swap the helms between the arrays: json identical, containers
    // differ — changed, not moved (one location).
    let ing = s
            .record(
                &ep,
                &json!({ "name": "Hero" }),
                200,
                &json!({ "character": { "id": "c1", "name": "Hero",
                    "equipment": [ helm("pet") ], "guardian": [ helm("own") ], "skills": [ item("sk", "Skill", 0) ] } }),
                2,
            )
            .unwrap();
    assert_eq!((ing.moved, ing.changed, ing.removed), (0, 2, 0));
    assert_eq!(
        s.item("own").unwrap().unwrap().container.as_deref(),
        Some("guardian")
    );
    // A stash item's container is `items`.
    s.record(
        &stash_ep("t1"),
        &json!({}),
        200,
        &stash("t1", vec![item("i1", "Foo", 0)]),
        3,
    )
    .unwrap();
    assert_eq!(
        s.item("i1").unwrap().unwrap().container.as_deref(),
        Some("items")
    );
    // A Covens character's Wickerman, as the owner's FirstCharacterName
    // carried it (N53), trimmed to its slot and frame: lifted, its container
    // its array's name, nothing unlifted.
    let viscera = |id: &str, base: &str, slot: &str| {
        json!({ "id": id, "name": "", "typeLine": base, "baseType": base, "frameType": 15,
            "frameTypeId": "Viscera", "inventoryId": slot, "x": 0, "y": 0, "w": 2, "h": 2 })
    };
    let ing = s
        .record(
            &ep,
            &json!({ "name": "Hero" }),
            200,
            &json!({ "character": { "id": "c1", "name": "Hero", "metadata": { "version": "3.30.0b" },
                "equipment": [ helm("own") ],
                "wickerman": [ viscera("body", "Flaming Furnace", "VisceraBody"),
                               viscera("head", "Terrifying Maw", "VisceraHead") ] } }),
            4,
        )
        .unwrap();
    assert_eq!((ing.added, ing.unlifted), (2, 0));
    assert_eq!(
        s.item("head").unwrap().unwrap().container.as_deref(),
        Some("wickerman")
    );
    assert_eq!(s.status().unwrap().unlifted_items, 0);
}

/// The drift tripwire: an item-shaped array the store does not lift
/// is counted into the envelope and the status — never a failure, and
/// never an item row. Arrays of non-items are left alone.
/// C57 (a granted skill belongs to its host; retired, its rule and reason
/// are this comment): a PoE2 item-granted skill is a property of its
/// host, never an item fact. The id-less gem a weapon or shield carries
/// in `socketedItems`, repeated as `skills[0]`, with anything socketed
/// into it, stays in the host's JSON and the envelope, counted
/// (`_granted`), never a row and never a refusal; every other id-less
/// item is still refused. `Item.id` is documented optional and this is
/// the case that omits it, and a synthetic identity would double the
/// entry.
///
/// N44: a PoE2 weapon that grants a skill carries it as an id-less gem
/// in its `socketedItems`, GGG repeats the identical object as
/// `skills[0]`, and a support socketed into the granted skill is id-less
/// too. The subtree is a property of the host — left in place, counted,
/// never a row, never a refusal — and every other id-less shape is still
/// malformed.
#[test]
fn an_item_granted_skill_stays_in_place_and_is_not_an_item() {
    let mut s = FactsWriter::open_memory().unwrap();
    let ep = Endpoint::Character {
        realm: "poe2".into(),
        name: "Necro".into(),
    };
    let p = json!({ "realm": "poe2", "name": "Necro" });
    let granted = json!({ "typeLine": "Skeletal Warrior", "baseType": "Skeletal Warrior", "frameType": 4, "frameTypeId": "Gem",
            "support": false, "sockets": [ { "group": 0, "type": "gem" } ],
            "socketedItems": [ { "typeLine": "Meat Shield I", "frameType": 4, "frameTypeId": "Gem", "support": true } ] });
    let mut sceptre = item("sceptre", "Rattling Sceptre", 0);
    sceptre["sockets"] = json!([]);
    sceptre["socketedItems"] = json!([granted.clone()]);
    let mut focus = item("focus", "Woven Focus", 1);
    focus["socketedItems"] = json!([ { "id": "rune", "typeLine": "Desert Rune", "frameType": 5, "frameTypeId": "Currency" } ]);
    let mut spark = item("spark", "Spark", 0);
    spark["inventoryId"] = json!("SkillSlots");
    spark["socketedItems"] = json!([item("sup", "Pierce I", 0)]);
    let body = json!({ "character": { "id": "n1", "name": "Necro", "league": "Standard", "realm": "poe2",
            "equipment": [ sceptre, focus ],
            "skills": [ granted.clone(), spark ] } });
    let ing = s.record(&ep, &p, 200, &body, 10).unwrap();
    // Rows: the sceptre, the focus and its rune, the real skill gem
    // and its support. Nothing for the granted skill or its support.
    assert_eq!((ing.items, ing.added, ing.granted), (5, 5, 2));
    assert_eq!(
        s.item("rune").unwrap().unwrap().socketed_in.as_deref(),
        Some("focus")
    );
    assert_eq!(
        s.item("sup").unwrap().unwrap().socketed_in.as_deref(),
        Some("spark")
    );
    let granted_rows: i64 = s
            .conn
            .query_row(
                "SELECT count(*) FROM items WHERE type_line LIKE '%Skeletal%' OR type_line LIKE '%Meat Shield%'",
                [],
                |r| r.get(0),
            )
            .unwrap();
    assert_eq!(granted_rows, 0);
    // The host's json keeps the granted subtree; the rune was lifted
    // out of the focus as usual.
    let sceptre_row = s.item("sceptre").unwrap().unwrap();
    assert_eq!(sceptre_row.json["socketedItems"], json!([granted]));
    assert!(
        s.item("focus")
            .unwrap()
            .unwrap()
            .json
            .get("socketedItems")
            .is_none()
    );
    // The envelope keeps the granted copy under `skills`, splits the
    // lifted one, and counts both positions; the drift tripwire does
    // not mistake the kept array for an unknown one.
    let stored: String = s
        .conn
        .query_row("SELECT json FROM characters WHERE id = 'n1'", [], |r| {
            r.get(0)
        })
        .unwrap();
    let c: Value = serde_json::from_str(&stored).unwrap();
    assert_eq!(c["skills"], json!([granted]));
    assert_eq!(c["_split"], json!({ "equipment": 2, "skills": 1 }));
    assert_eq!(c["_granted"], json!({ "equipment": 1, "skills": 1 }));
    assert!(c.get("_unlifted").is_none());
    let st = s.status().unwrap();
    // One skill shown in two places is two entries: the count is of
    // entries, and every surface says so (C146).
    assert_eq!((st.items, st.granted_skills, st.refused_bodies), (5, 2, 0));
    // A support swapped inside the granted skill is a change on the
    // host — the only row that records it.
    let mut body2 = body.clone();
    body2["character"]["equipment"][0]["socketedItems"][0]["socketedItems"][0]["typeLine"] =
        json!("Feeding Frenzy I");
    let ing = s.record(&ep, &p, 200, &body2, 20).unwrap();
    assert_eq!((ing.items, ing.changed, ing.granted), (5, 1, 2));
    // Strictness elsewhere is untouched: an id-less gem at the top of
    // `equipment` (not a socketed position, not `skills`) and an
    // id-less non-gem socketed anywhere are still refused.
    let mut loose = body.clone();
    loose["character"]["equipment"]
        .as_array_mut()
        .unwrap()
        .push(granted.clone());
    let err = s.record(&ep, &p, 200, &loose, 30).unwrap_err();
    let m = err
        .downcast_ref::<MalformedBody>()
        .unwrap_or_else(|| panic!("{err:#}"));
    assert_eq!(
        m.at.map(|a| (a.array, a.index, a.socketed)),
        Some(("equipment", 2, None))
    );
    let mut junk = body.clone();
    junk["character"]["equipment"][1]["socketedItems"][0] =
        json!({ "typeLine": "No Id Rune", "frameTypeId": "Currency" });
    let err = s.record(&ep, &p, 200, &junk, 31).unwrap_err();
    let m = err
        .downcast_ref::<MalformedBody>()
        .unwrap_or_else(|| panic!("{err:#}"));
    assert_eq!(
        m.at.map(|a| (a.array, a.index, a.socketed)),
        Some(("equipment", 1, Some(0)))
    );
    assert_eq!(s.status().unwrap().refused_bodies, 2);
    // A withheld body counts item facts the same way: the granted
    // subtree is not one.
    assert_eq!(count_item_facts(body["character"].get("equipment")), 3);
    assert_eq!(count_item_facts(body["character"].get("skills")), 2);
}

#[test]
fn an_unknown_item_array_trips_the_drift_counter_without_failing() {
    let mut s = FactsWriter::open_memory().unwrap();
    let ep = Endpoint::Character {
        realm: "pc".into(),
        name: "Hero".into(),
    };
    let ing = s
        .record(
            &ep,
            &json!({ "name": "Hero" }),
            200,
            &json!({ "character": { "id": "c1", "name": "Hero",
                    "equipment": [ item("eq1", "Helm", 0) ],
                    "pets": [ item("p1", "Cat", 0), item("p2", "Dog", 0) ],
                    "passives": [1, 2, 3], "notes": [] } }),
            1,
        )
        .unwrap();
    assert_eq!((ing.items, ing.unlifted), (1, 2));
    assert!(s.item("p1").unwrap().is_none());
    assert_eq!(s.status().unwrap().unlifted_items, 2);
    let json: String = s
        .conn
        .query_row("SELECT json FROM characters WHERE id = 'c1'", [], |r| {
            r.get(0)
        })
        .unwrap();
    let v: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(v["_unlifted"], json!({ "pets": 2 }));
    assert_eq!(v["_split"], json!({ "equipment": 1 }));
    assert_eq!(v["passives"], json!([1, 2, 3]));
    // The count is the latest fetch's, per live character — a repeat
    // does not double it, and a fetch without the array clears it.
    s.record(
            &ep,
            &json!({ "name": "Hero" }),
            200,
            &json!({ "character": { "id": "c1", "name": "Hero",
                "equipment": [ item("eq1", "Helm", 0) ], "pets": [ item("p1", "Cat", 0), item("p2", "Dog", 0) ] } }),
            2,
        )
        .unwrap();
    assert_eq!(s.status().unwrap().unlifted_items, 2);
    s.record(
            &ep,
            &json!({ "name": "Hero" }),
            200,
            &json!({ "character": { "id": "c1", "name": "Hero", "equipment": [ item("eq1", "Helm", 0) ] } }),
            3,
        )
        .unwrap();
    assert_eq!(s.status().unwrap().unlifted_items, 0);
    // A count an earlier build stored under a key this build lifts is
    // not drift: it is read at the character's next fetch. A
    // stored body counting under both kinds of key splits.
    s.conn
        .execute(
            "UPDATE characters SET json = json_set(json, '$._unlifted', json('{\"wickerman\": 3, \"pets\": 2}')) WHERE id = 'c1'",
            [],
        )
        .unwrap();
    let st = s.status().unwrap();
    assert_eq!((st.unlifted_items, st.next_fetch_items), (2, 3));
    s.conn
        .execute(
            "UPDATE characters SET json = json_set(json, '$._unlifted', json('{\"wickerman\": 3}')) WHERE id = 'c1'",
            [],
        )
        .unwrap();
    let st = s.status().unwrap();
    assert_eq!((st.unlifted_items, st.next_fetch_items), (0, 3));
    // The next fetch reads them as items and the count clears.
    s.record(
        &ep,
        &json!({ "name": "Hero" }),
        200,
        &json!({ "character": { "id": "c1", "name": "Hero", "equipment": [ item("eq1", "Helm", 0) ],
                "wickerman": [ item("w1", "Viscera", 0) ] } }),
        4,
    )
    .unwrap();
    let st = s.status().unwrap();
    assert_eq!((st.unlifted_items, st.next_fetch_items), (0, 0));
    assert!(s.item("w1").unwrap().is_some());
}

/// C54 (authority is the coarser observation's; retired, its rule and
/// reason are this comment): a listing owns membership, address, league
/// and liveness; a fetch owns contents and nothing more, and never
/// revives what a listing retired. A location is its full coordinate; a
/// parent tab's fetch is its substashes' listing; a listing that revives
/// a retired row clears its `fetched_at`; membership is per response,
/// never a timestamp match. A fetch that takes a listing's authority is
/// one fault with a place to arise wherever the two meet, so one rule
/// names it. This file holds the address and league
/// (`the_character_key_is_the_id_and_the_name_is_the_address`), the revival (this
/// test), the coordinate's realm and league
/// (`the_same_tab_id_under_two_realms_is_two_locations`), the substashes
/// (`substash_membership_follows_the_parents_fetch_and_the_parents_fate`)
/// and membership per response
/// (`removal_events_come_from_the_update_not_the_clock`); `corpus.rs` the
/// coordinate's realm and league as the search read sees them.
///
/// Membership belongs to the listing: a fetch that lands after a newer
/// listing retired its location records the body but revives nothing
/// — the row stays retired and its item facts are withheld — until a
/// listing names it again; then the next fetch lands them.
#[test]
fn a_late_fetch_never_revives_a_location_a_listing_retired() {
    let mut s = FactsWriter::open_memory().unwrap();
    let list = Endpoint::Characters { realm: "pc".into() };
    let fetch = Endpoint::Character {
        realm: "pc".into(),
        name: "Hero".into(),
    };
    let body = json!({ "character": { "id": "c1", "name": "Hero", "league": "Standard", "equipment": [ item("eq1", "Helm", 0) ] } });
    let named = json!({ "characters": [ { "id": "c1", "name": "Hero", "league": "Standard" } ] });
    s.record(&list, &json!({}), 200, &named, 10).unwrap();
    s.record(&fetch, &json!({ "name": "Hero" }), 200, &body, 11)
        .unwrap();
    s.record(&list, &json!({}), 200, &json!({ "characters": [] }), 20)
        .unwrap();
    let ing = s
        .record(&fetch, &json!({ "name": "Hero" }), 200, &body, 21)
        .unwrap();
    assert_eq!(
        (ing.items, ing.added, ing.moved, ing.withheld),
        (0, 0, 0, Some(1))
    );
    assert!(s.characters(None, None).unwrap().is_empty());
    assert!(s.item("eq1").unwrap().unwrap().removed_at.is_some());
    // The row was not touched (its fetched_at is still the live
    // fetch's), and the whole body — arrays included — sits verbatim
    // on the response row, marked withheld.
    let fetched_at: i64 = s
        .conn
        .query_row(
            "SELECT fetched_at FROM characters WHERE id = 'c1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(fetched_at, 11);
    let (held, envelope): (i64, String) = s
            .conn
            .query_row(
                "SELECT withheld, envelope FROM responses WHERE endpoint = 'character' AND fetched_at = 21",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
    assert_eq!(held, 1);
    let envelope: Value = serde_json::from_str(&envelope).unwrap();
    assert_eq!(envelope["character"]["equipment"][0]["id"], "eq1");
    assert!(envelope["character"].get("_split").is_none());
    let st = s.status().unwrap();
    assert_eq!((st.withheld_responses, st.withheld_items), (1, 1));
    // A listing naming it again revives the row — with no fetch on
    // record, since its facts were retired with it — and the next
    // fetch lands the items (a reappearance is a move).
    s.record(&list, &json!({}), 200, &named, 30).unwrap();
    let revived = &s.characters(None, None).unwrap()[0];
    assert_eq!((revived.fetched_at, revived.item_count), (None, 0));
    let ing = s
        .record(&fetch, &json!({ "name": "Hero" }), 200, &body, 31)
        .unwrap();
    assert_eq!((ing.items, ing.moved, ing.withheld), (1, 1, None));
    let row = &s.characters(None, None).unwrap()[0];
    assert_eq!((row.fetched_at, row.item_count), (Some(31), 1));
    // The same rule for a tab.
    let listing = Endpoint::Stashes {
        realm: "pc".into(),
        league: "Standard".into(),
    };
    let one =
        json!({ "stashes": [ { "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 } ] });
    s.record(&listing, &json!({}), 200, &one, 40).unwrap();
    s.record(
        &stash_ep("t1"),
        &json!({}),
        200,
        &stash("t1", vec![item("i1", "Foo", 0)]),
        41,
    )
    .unwrap();
    s.record(&listing, &json!({}), 200, &json!({ "stashes": [] }), 50)
        .unwrap();
    let ing = s
        .record(
            &stash_ep("t1"),
            &json!({}),
            200,
            &stash("t1", vec![item("i1", "Foo", 0)]),
            51,
        )
        .unwrap();
    assert_eq!((ing.items, ing.withheld), (0, Some(1)));
    assert!(s.tabs("pc", "Standard").unwrap().is_empty());
    assert!(s.item("i1").unwrap().unwrap().removed_at.is_some());
    // Revived by a listing: no fetch on record, so the next plan
    // fetches it.
    s.record(&listing, &json!({}), 200, &one, 60).unwrap();
    let revived = &s.tabs("pc", "Standard").unwrap()[0];
    assert_eq!((revived.fetched_at, revived.item_count), (None, 0));
}

/// A location is its full coordinate: the same tab id under two realms,
/// or under two leagues of one realm, is two locations, so a fetch of one
/// never retires the other's items and counts stay apart; an item that
/// turns up under the other realm's tab has moved.
#[test]
fn the_same_tab_id_under_two_realms_is_two_locations() {
    let mut s = FactsWriter::open_memory().unwrap();
    let ep = |realm: &str| Endpoint::Stash {
        realm: realm.into(),
        league: "Standard".into(),
        id: "t1".into(),
        sub: None,
    };
    s.record(
        &ep("pc"),
        &json!({}),
        200,
        &stash("t1", vec![item("i1", "Foo", 0)]),
        1,
    )
    .unwrap();
    let ing = s
        .record(
            &ep("xbox"),
            &json!({}),
            200,
            &stash("t1", vec![item("x1", "Bar", 0)]),
            2,
        )
        .unwrap();
    assert_eq!((ing.added, ing.removed), (1, 0));
    assert!(s.item("i1").unwrap().unwrap().removed_at.is_none());
    assert_eq!(s.tabs("pc", "Standard").unwrap()[0].item_count, 1);
    assert_eq!(s.tabs("xbox", "Standard").unwrap()[0].item_count, 1);
    let ing = s
        .record(
            &ep("xbox"),
            &json!({}),
            200,
            &stash("t1", vec![item("x1", "Bar", 0), item("i1", "Foo", 0)]),
            3,
        )
        .unwrap();
    assert_eq!(ing.moved, 1);
    assert_eq!(s.tabs("pc", "Standard").unwrap()[0].item_count, 0);
    assert_eq!(s.tabs("xbox", "Standard").unwrap()[0].item_count, 2);
    // The event names both coordinates in full.
    let (from, to): (String, String) = s
            .conn
            .query_row(
                "SELECT from_location, to_location FROM item_events WHERE item_id = 'i1' AND kind = 'moved'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
    assert_eq!(
        (from.as_str(), to.as_str()),
        ("stash/pc/Standard/t1", "stash/xbox/Standard/t1")
    );
    // The same tab id under two leagues of one realm is two locations
    // too: Hardcore's fetches neither move nor retire Standard's item.
    let hardcore = Endpoint::Stash {
        realm: "pc".into(),
        league: "Hardcore".into(),
        id: "t1".into(),
        sub: None,
    };
    s.record(
        &ep("pc"),
        &json!({}),
        200,
        &stash("t1", vec![item("s1", "Qux", 0)]),
        4,
    )
    .unwrap();
    for (items, at) in [(vec![item("h1", "Baz", 0)], 5), (vec![], 6)] {
        let ing = s
            .record(&hardcore, &json!({}), 200, &stash("t1", items), at)
            .unwrap();
        assert_eq!((ing.moved, ing.removed), (0, if at == 6 { 1 } else { 0 }));
    }
    let s1 = s.item("s1").unwrap().unwrap();
    assert_eq!(
        (s1.league.as_deref(), s1.removed_at),
        (Some("Standard"), None)
    );
    assert_eq!(s.tabs("pc", "Standard").unwrap()[0].item_count, 1);
    assert_eq!(s.tabs("pc", "Hardcore").unwrap()[0].item_count, 0);
    assert!(s.item("h1").unwrap().unwrap().removed_at.is_some());
}

/// A parent tab's fetch is the listing of its substashes: a stub it no
/// longer carries is retired with its items; and when a listing
/// retires the parent itself, the substash rows stay (orphaned, for
/// the planner's report) but their items are not live inventory.
#[test]
fn substash_membership_follows_the_parents_fetch_and_the_parents_fate() {
    let mut s = FactsWriter::open_memory().unwrap();
    let parent = |children: &[&str]| {
        json!({ "stash": { "id": "m1", "name": "Maps", "type": "MapStash", "items": [],
                "children": children.iter().map(|c| json!({ "id": c, "name": "", "type": "MapStash", "parent": "m1", "metadata": { "items": 1 } })).collect::<Vec<_>>() } })
    };
    let sub = |id: &str| Endpoint::Stash {
        realm: "pc".into(),
        league: "Standard".into(),
        id: "m1".into(),
        sub: Some(id.into()),
    };
    let sub_body = |id: &str, item_id: &str| json!({ "stash": { "id": id, "name": "", "type": "MapStash", "parent": "m1", "items": [ item(item_id, "Map", 0) ] } });
    let listing = Endpoint::Stashes {
        realm: "pc".into(),
        league: "Standard".into(),
    };
    s.record(
        &listing,
        &json!({}),
        200,
        &json!({ "stashes": [ { "id": "m1", "name": "Maps", "type": "MapStash", "index": 0 } ] }),
        1,
    )
    .unwrap();
    s.record(&stash_ep("m1"), &json!({}), 200, &parent(&["s1", "s2"]), 2)
        .unwrap();
    s.record(&sub("s1"), &json!({}), 200, &sub_body("s1", "map1"), 3)
        .unwrap();
    // The parent no longer lists s1: retired, with its item.
    let ing = s
        .record(&stash_ep("m1"), &json!({}), 200, &parent(&["s2"]), 4)
        .unwrap();
    assert_eq!(ing.removed, 1);
    let ids: Vec<String> = s
        .tabs("pc", "Standard")
        .unwrap()
        .into_iter()
        .map(|t| t.id)
        .collect();
    assert_eq!(ids, vec!["m1", "s2"]);
    assert!(s.item("map1").unwrap().unwrap().removed_at.is_some());
    // s2 gets an item; then the listing drops the parent: s2's row
    // stays (orphaned) and its item is no longer live.
    s.record(&sub("s2"), &json!({}), 200, &sub_body("s2", "map2"), 5)
        .unwrap();
    let ing = s
        .record(&listing, &json!({}), 200, &json!({ "stashes": [] }), 6)
        .unwrap();
    assert_eq!(ing.removed, 1);
    // the orphan's stored row, read by raw SQL on its own `removed_at`,
    // where `tabs` reads live locations alone, a retired parent's
    // substash among the gone; the planner's snapshot keeping it is the
    // planner's own test
    // (`an_orphaned_substash_is_skipped_never_rendered_by_the_wrong_path`)
    let orphans = |s: &Store| -> Vec<(String, Option<i64>)> {
        let mut stmt = s
            .conn
            .prepare("SELECT id, fetched_at FROM tabs WHERE removed_at IS NULL ORDER BY id")
            .unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    assert!(s.tabs("pc", "Standard").unwrap().is_empty());
    assert!(s.item("map2").unwrap().unwrap().removed_at.is_some());
    // …and its freshness went with its facts: no fetch on record.
    assert_eq!(orphans(&s), [("s2".to_string(), None)]);
    // With the parent retired, a late fetch of the substash is
    // withheld (its parent is not live), and a late fetch of the
    // parent neither revives it nor rewrites its children: the orphan
    // report stays exactly as the listing left it.
    let ing = s
        .record(&sub("s2"), &json!({}), 200, &sub_body("s2", "map2"), 7)
        .unwrap();
    assert_eq!((ing.items, ing.withheld), (0, Some(1)));
    assert!(s.item("map2").unwrap().unwrap().removed_at.is_some());
    let ing = s
        .record(&stash_ep("m1"), &json!({}), 200, &parent(&["s9"]), 8)
        .unwrap();
    assert_eq!((ing.items, ing.withheld), (0, Some(0)));
    assert_eq!(orphans(&s), [("s2".to_string(), None)]);
}

/// Removal events name exactly the items this response retired: two
/// responses in one second retiring different items at one location
/// each get their own event, never a duplicate attributed to the
/// later one.
#[test]
fn removal_events_come_from_the_update_not_the_clock() {
    let mut s = FactsWriter::open_memory().unwrap();
    let at = 10;
    for items in [
        vec![item("i1", "A", 0), item("i2", "B", 1), item("i3", "C", 2)],
        vec![item("i1", "A", 0), item("i2", "B", 1)],
        vec![item("i1", "A", 0)],
    ] {
        s.record(&stash_ep("t1"), &json!({}), 200, &stash("t1", items), at)
            .unwrap();
    }
    let removed: Vec<(String, i64)> = {
        let mut stmt = s
            .conn
            .prepare(
                "SELECT item_id, response_id FROM item_events WHERE kind = 'removed' ORDER BY id",
            )
            .unwrap();
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        rows.collect::<Result<_, _>>().unwrap()
    };
    assert_eq!(removed, vec![("i3".to_string(), 2), ("i2".to_string(), 3)]);
}

/// `withheld` is a marker as well as a count: a withheld fetch of an
/// empty location is still marked (`Some(0)`), the count is every item
/// fact the body carried (socketed gems included), and the
/// malformed-body contract holds for a withheld body too — an id-less
/// item is refused and nothing is written, not even the response row.
#[test]
fn a_withheld_fetch_is_marked_counted_exactly_and_still_validated() {
    let mut s = FactsWriter::open_memory().unwrap();
    let listing = Endpoint::Stashes {
        realm: "pc".into(),
        league: "Standard".into(),
    };
    s.record(
            &listing,
            &json!({}),
            200,
            &json!({ "stashes": [ { "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 } ] }),
            1,
        )
        .unwrap();
    s.record(&listing, &json!({}), 200, &json!({ "stashes": [] }), 2)
        .unwrap();
    // Empty, withheld: marked, count 0.
    let ing = s
        .record(&stash_ep("t1"), &json!({}), 200, &stash("t1", vec![]), 3)
        .unwrap();
    assert_eq!(ing.withheld, Some(0));
    // A bow with a socketed gem: two item facts withheld.
    let mut bow = item("bow", "Bow", 0);
    bow["socketedItems"] = json!([ { "id": "gem", "typeLine": "Gem", "baseType": "Gem" } ]);
    let ing = s
        .record(&stash_ep("t1"), &json!({}), 200, &stash("t1", vec![bow]), 4)
        .unwrap();
    assert_eq!(ing.withheld, Some(2));
    let st = s.status().unwrap();
    assert_eq!((st.withheld_responses, st.withheld_items), (2, 2));
    // An ordinary response is not marked.
    let ing = s
        .record(&listing, &json!({}), 200, &json!({ "stashes": [] }), 5)
        .unwrap();
    assert_eq!(ing.withheld, None);
    // Malformed stays malformed at a retired location.
    let responses_before = s.status().unwrap().responses;
    let err = s
        .record(
            &stash_ep("t1"),
            &json!({}),
            200,
            &json!({ "stash": { "id": "t1", "items": [ { "typeLine": "NoId" } ] } }),
            6,
        )
        .unwrap_err();
    assert!(err.downcast_ref::<MalformedBody>().is_some(), "{err:#}");
    let err = s
        .record(
            &stash_ep("t1"),
            &json!({}),
            200,
            &json!({ "stash": { "id": "t1", "items": [], "children": [ { "name": "NoId" } ] } }),
            7,
        )
        .unwrap_err();
    assert!(err.downcast_ref::<MalformedBody>().is_some(), "{err:#}");
    assert_eq!(s.status().unwrap().responses, responses_before);
}

/// The bytes of a file, hashed: what "left as it was found" is judged by.
fn file_hash(path: &Path) -> Vec<u8> {
    use sha2::Digest;
    sha2::Sha256::digest(std::fs::read(path).unwrap()).to_vec()
}

/// C124 (a read never migrates): a file one version behind (a v10
/// file, without v11's record of what a change replaced), one below the released format
/// (v7) and one a version ahead are each refused by the read-only door
/// with `SchemaNotCurrent`, in words that name both versions and the
/// remedy — to migrate from the floor, to move the file aside below it —
/// and the file's bytes are the same after the attempt. The control:
/// `FactsWriter::open` on the v9 file migrates it and its hash moves, so an
/// unchanged hash is the door's doing and not a hash blind to a
/// migration. An unstamped file with content is refused as the writing
/// door refuses it, naming the file; a missing file is refused and not
/// created.
#[test]
fn c124_a_read_only_open_refuses_another_version_and_leaves_the_file_unchanged() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let missing = dir.join("missing.db");
    assert!(Store::open_read_only(&missing).is_err());
    assert!(!missing.exists(), "a read-only open created the file");
    for (stamp, ddl, remedy) in [
        (FACT_SCHEMA_VERSION - 1, AS_V10, MIGRATE_REMEDY),
        (7, "", FACTS_BELOW_FLOOR_REMEDY),
        (FACT_SCHEMA_VERSION + 1, "", MIGRATE_REMEDY),
    ] {
        let path = dir.join(format!("v{stamp}.db"));
        drop(FactsWriter::open(&path).unwrap());
        {
            let c = Connection::open(&path).unwrap();
            c.execute_batch(ddl).unwrap();
            c.pragma_update(None, "user_version", stamp).unwrap();
        }
        let before = file_hash(&path);
        let err = Store::open_read_only(&path).err().unwrap();
        assert_eq!(
            err.downcast_ref::<SchemaNotCurrent>(),
            Some(&SchemaNotCurrent {
                file: "the facts file",
                found: stamp,
                supported: FACT_SCHEMA_VERSION,
                remedy,
            })
        );
        let text = format!("{err:#}");
        assert!(
            text.contains(&format!("schema version {stamp}"))
                && text.contains(&format!("this build's version {FACT_SCHEMA_VERSION}")),
            "{text}"
        );
        let says = match stamp {
            7 => FACTS_BELOW_FLOOR_REMEDY,
            s if s == FACT_SCHEMA_VERSION - 1 => {
                "open it with `acq` once to migrate, or use the build that wrote it"
            }
            _ => "use the build that wrote it",
        };
        assert!(text.contains(says), "{text}");
        assert_eq!(
            file_hash(&path),
            before,
            "the refused v{stamp} file changed"
        );
        if stamp == FACT_SCHEMA_VERSION - 1 {
            drop(FactsWriter::open(&path).unwrap());
            assert_ne!(
                file_hash(&path),
                before,
                "the control migration left no mark"
            );
        }
    }
    // An unstamped file with content (a file from before versioning) is
    // the writing door's refusal, naming it and the same remedy, and is
    // left as found.
    let populated = dir.join("populated.db");
    {
        let c = Connection::open(&populated).unwrap();
        c.execute_batch("CREATE TABLE tabs (id TEXT);").unwrap();
    }
    let before = file_hash(&populated);
    let err = Store::open_read_only(&populated).err().unwrap();
    assert_eq!(
        err.downcast_ref::<SchemaTooOld>(),
        Some(&SchemaTooOld {
            found: 0,
            path: populated.clone()
        })
    );
    let text = format!("{err:#}");
    assert!(
        text.contains(&populated.display().to_string()) && text.contains(FACTS_BELOW_FLOOR_REMEDY),
        "{text}"
    );
    assert_eq!(file_hash(&populated), before, "the populated file changed");
    // An unstamped file (empty: no Acquisition store is here) is
    // refused with the next step, and stays empty.
    let empty = dir.join("empty.db");
    std::fs::write(&empty, b"").unwrap();
    let err = Store::open_read_only(&empty).err().unwrap();
    assert_eq!(
        err.downcast_ref::<SchemaNotCurrent>().map(|e| e.found),
        Some(0)
    );
    let text = format!("{err:#}");
    assert!(
        text.contains("carries no schema version")
            && text.contains(
                "check that the store's directory and its `account` name an existing \
                 Acquisition store"
            ),
        "{text}"
    );
    assert!(
        std::fs::read(&empty).unwrap().is_empty(),
        "the empty file was written"
    );
}

/// C124: a file at this build's version opens through the read-only
/// door and reads, and the file's bytes are the same after. That no fact
/// is written through the handle is the reader's type (C193): `Store`
/// has no method that alters the file.
#[test]
fn c124_a_read_only_open_reads_a_current_file_and_writes_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let path = dir.join("current.db");
    {
        let mut s = FactsWriter::open(&path).unwrap();
        s.record(
            &stash_ep("a"),
            &json!({"league":"Standard","id":"a"}),
            200,
            &stash("a", vec![item("i1", "Foo", 0)]),
            100,
        )
        .unwrap();
    }
    let before = file_hash(&path);
    let ro = Store::open_read_only(&path).unwrap();
    assert_eq!(ro.item("i1").unwrap().unwrap().name, "Foo");
    drop(ro);
    assert_eq!(file_hash(&path), before, "the current file changed");
}

/// C193 (a frontend reads the facts through a type that cannot write
/// them), the store's one reading of a facts file: the look names each
/// state a file can be in and leaves the file as found, an absent one
/// absent, and both openers do as it says. A current file opens by
/// either; one behind is refused by the read-only door, as found, and
/// made current by the writer; one the writer refuses it refuses in the
/// look's own refusal's words, as found, and the read-only door refuses
/// it too. Only a name with nothing at it is an absent file: what stands
/// there and is no file (a directory, a link whose target is missing),
/// and a path that could not be looked at, is refused by the look and by
/// both openers in the look's words, which say what was found, and
/// nothing is made there.
#[test]
fn c193_the_look_says_what_a_file_is_and_both_openers_do_as_it_says() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let stamped = |name: &str, stamp: i64| {
        let path = dir.join(name);
        drop(FactsWriter::open(&path).unwrap());
        Connection::open(&path)
            .unwrap()
            .pragma_update(None, "user_version", stamp)
            .unwrap();
        path
    };
    let empty = dir.join("empty.db");
    std::fs::write(&empty, b"").unwrap();
    let unstamped = dir.join("unstamped.db");
    Connection::open(&unstamped)
        .unwrap()
        .execute_batch("CREATE TABLE tabs (id TEXT);")
        .unwrap();
    let below = FACT_SCHEMA_FLOOR - 1;
    let behind = FACT_SCHEMA_VERSION - 1;
    let newer = FACT_SCHEMA_VERSION + 1;
    let rows = [
        (dir.join("absent.db"), FactsFile::Behind(Behind::Absent)),
        (empty, FactsFile::Behind(Behind::Empty)),
        (unstamped, FactsFile::Refused(Unwritable::Unstamped)),
        (
            stamped("below.db", below),
            FactsFile::Refused(Unwritable::BelowFloor { found: below }),
        ),
        (
            stamped("floor.db", FACT_SCHEMA_FLOOR),
            FactsFile::Behind(Behind::Older {
                found: FACT_SCHEMA_FLOOR,
            }),
        ),
        (
            stamped("behind.db", behind),
            FactsFile::Behind(Behind::Older { found: behind }),
        ),
        (
            stamped("current.db", FACT_SCHEMA_VERSION),
            FactsFile::Current,
        ),
        (
            stamped("newer.db", newer),
            FactsFile::Refused(Unwritable::Newer { found: newer }),
        ),
    ];
    for (path, is) in rows {
        let name = path.display();
        let found = std::fs::read(&path).ok();
        assert_eq!(FactsFile::at(&path).unwrap(), is, "{name}");
        assert_eq!(std::fs::read(&path).ok(), found, "the look changed {name}");
        let read = Store::open_read_only(&path).map(drop);
        assert_eq!(read.is_ok(), is == FactsFile::Current, "{name}: {read:?}");
        assert_eq!(
            std::fs::read(&path).ok(),
            found,
            "the read-only door changed {name}"
        );
        let written = FactsWriter::open(&path).map(drop);
        match is {
            FactsFile::Refused(why) => {
                let refused = written.expect_err("a file the writer refuses");
                assert_eq!(
                    format!("{refused:#}"),
                    format!("{:#}", why.refusal(&path)),
                    "{name}"
                );
                assert_eq!(
                    std::fs::read(&path).ok(),
                    found,
                    "the writer changed {name}, which it refused"
                );
            }
            FactsFile::Current | FactsFile::Behind(_) => {
                written.unwrap_or_else(|e| panic!("{name}: {e:#}"));
                assert_eq!(FactsFile::at(&path).unwrap(), FactsFile::Current, "{name}");
            }
        }
    }

    let folder = dir.join("folder.db");
    std::fs::create_dir(&folder).unwrap();
    let mut no_files = vec![(folder.clone(), "is a directory")];
    // a path below a file, which Unix answers as no directory to look in;
    // Windows answers it as not found, and there it is an absent file
    if cfg!(unix) {
        let below_a_file = dir.join("current.db").join("below.db");
        no_files.push((below_a_file, "could not be looked at"));
    }
    // a link whose target is not there: something stands at the name,
    // and a door that took it for an absent file would make the target
    #[cfg(unix)]
    let link = {
        let link = dir.join("link.db");
        std::os::unix::fs::symlink(dir.join("nowhere.db"), &link).unwrap();
        no_files.push((link.clone(), "is a link to nothing"));
        link
    };
    // a path under a directory this user cannot search; a superuser can
    // search any, and has no such path
    #[cfg(unix)]
    let closed = {
        use std::os::unix::fs::PermissionsExt;
        let closed = dir.join("closed");
        std::fs::create_dir(&closed).unwrap();
        std::fs::write(closed.join("within.db"), b"").unwrap();
        std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o000)).unwrap();
        if std::fs::metadata(closed.join("within.db")).is_err() {
            no_files.push((closed.join("within.db"), "could not be looked at"));
        }
        closed
    };
    // each door's answer first, and the folder opened again before any
    // is judged, so a failure leaves nothing this test cannot remove
    let answers: Vec<_> = no_files
        .into_iter()
        .map(|(path, says)| {
            let said = |e: anyhow::Error| format!("{e:#}");
            let look = FactsFile::at(&path).map_err(said);
            let read = Store::open_read_only(&path).map(drop).map_err(said);
            let written = FactsWriter::open(&path).map(drop).map_err(said);
            (path.display().to_string(), says, look, read, written)
        })
        .collect();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(std::fs::read_dir(&closed).unwrap().count(), 1);
    }
    for (name, says, look, read, written) in answers {
        let look = look.expect_err(&name);
        assert!(look.contains(says) && look.contains(&name), "{look}");
        assert_eq!(read.expect_err(&name), look, "the read-only door at {name}");
        assert_eq!(written.expect_err(&name), look, "the writer at {name}");
    }
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
    #[cfg(unix)]
    {
        let found = link.symlink_metadata().expect("the link");
        assert!(found.file_type().is_symlink(), "the link was replaced");
        assert!(!dir.join("nowhere.db").exists(), "a door made its target");
    }
}

/// C137's shape for a knob the process owns: unless this process has
/// `ACQ_STORE_WAIT=0`, run `test` (in `module`, `module_path!()` at the
/// call) again as a child with it set, assert the child passed, and
/// answer true so the caller returns; with it set, answer false so the
/// caller runs its body. No other test of this binary reads the knob
/// changed.
pub(crate) fn ran_as_a_child_with_the_store_wait_at_zero(module: &str, test: &str) -> bool {
    if std::env::var("ACQ_STORE_WAIT").as_deref() == Ok("0") {
        return false;
    }
    let module = module.split_once("::").map_or(module, |(_, rest)| rest);
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            format!("{module}::{test}"),
            "--exact".into(),
            "--nocapture".into(),
            "--test-threads=1".into(),
        ])
        .env("ACQ_STORE_WAIT", "0")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && said.contains("1 passed"),
        "the child with the store wait at zero: {}\n{said}\n{}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    true
}

/// Whether `err`, anywhere in its chain, is SQLite's busy refusal.
pub(crate) fn refused_as_busy(err: &anyhow::Error) -> bool {
    err.chain().any(|e| {
        matches!(
            e.downcast_ref::<rusqlite::Error>(),
            Some(rusqlite::Error::SqliteFailure(f, _)) if f.code == rusqlite::ErrorCode::DatabaseBusy
        )
    })
}

/// Take the file at `path` out of WAL mode, so a writer's exclusive
/// lock blocks a reader: how a held writer reaches a read-only door.
pub(crate) fn rollback_mode(path: &Path) {
    let conn = Connection::open(path).unwrap();
    let mode: String = conn
        .query_row("PRAGMA journal_mode = DELETE", [], |r| r.get(0))
        .unwrap();
    assert_eq!(mode, "delete");
}

/// C137: the store wait at zero (`ACQ_STORE_WAIT=0`) refuses a writer
/// the fact file's lock is held from at once, as busy: the expiry
/// forced, no real waiting, and no wall-clock bound asserted. The wait
/// SQLite enforces is read back from the connection, so a knob unwired
/// from [`FactsWriter::open`]'s busy timeout leaves the default's five and
/// fails here. The knob is the process's, so the test runs itself again
/// as a child with it set.
#[test]
fn c137_the_store_wait_at_zero_refuses_a_held_writer_at_once() {
    if ran_as_a_child_with_the_store_wait_at_zero(
        module_path!(),
        "c137_the_store_wait_at_zero_refuses_a_held_writer_at_once",
    ) {
        return;
    }
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("facts.db");
    let mut s = FactsWriter::open(&path).unwrap();
    assert_eq!(
        annotations::enforced_wait(&s.conn),
        Some(std::time::Duration::ZERO),
        "the wait the connection enforced, not the default"
    );
    // `b` holds the write lock in an open transaction the whole time.
    let b = Connection::open(&path).unwrap();
    b.execute_batch("BEGIN IMMEDIATE").unwrap();
    let leagues = json!({ "leagues": [] });
    let err = s
        .record(&Endpoint::Leagues, &json!({}), 200, &leagues, 50)
        .unwrap_err();
    assert!(refused_as_busy(&err), "{err:?}");
    b.execute_batch("ROLLBACK").unwrap();
    // Nothing landed: the same record succeeds once the lock is free.
    s.record(&Endpoint::Leagues, &json!({}), 200, &leagues, 50)
        .unwrap();
    assert_eq!(s.status().unwrap().league_list, "fetched");
}

/// C137: the store wait at zero refuses a read-only door's read at once
/// when a writer holds the file exclusively (a rollback-journal file,
/// where an exclusive lock blocks readers; a WAL file's never does).
/// The wait is read back from [`Store::open_read_only`]'s connection,
/// as above, so a knob unwired from that open fails here.
#[test]
fn c137_the_store_wait_at_zero_refuses_a_blocked_read_only_reader_at_once() {
    if ran_as_a_child_with_the_store_wait_at_zero(
        module_path!(),
        "c137_the_store_wait_at_zero_refuses_a_blocked_read_only_reader_at_once",
    ) {
        return;
    }
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("facts.db");
    drop(FactsWriter::open(&path).unwrap());
    rollback_mode(&path);
    let s = Store::open_read_only(&path).unwrap();
    assert_eq!(
        annotations::enforced_wait(&s.conn),
        Some(std::time::Duration::ZERO),
        "the wait the connection enforced, not the default"
    );
    let b = Connection::open(&path).unwrap();
    b.execute_batch("BEGIN EXCLUSIVE").unwrap();
    let err = s.status().unwrap_err();
    assert!(refused_as_busy(&err), "{err:?}");
    b.execute_batch("ROLLBACK").unwrap();
    assert_eq!(s.status().unwrap().league_list, "never fetched");
}

/// C137: `ensure_wal`'s retry takes its wait as a parameter, so its
/// expiry is forced with no clock: at zero, the switch to WAL on a
/// rollback-journal file whose write lock another connection holds is
/// attempted exactly once and given up as SQLite's busy refusal, the
/// file left in rollback mode; once the lock is free the same call
/// switches it. The attempts are counted by SQLite's authorizer, which
/// sees each `PRAGMA journal_mode = WAL` as it is prepared, so a retry
/// that ignored its wait (a deadline of its own) fails here on the
/// count and never on a duration.
#[test]
fn c137_ensure_wal_at_zero_gives_up_on_a_held_writer_at_once() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("plain.db");
    let mut a = Connection::open(&path).unwrap();
    a.busy_timeout(std::time::Duration::ZERO).unwrap();
    a.execute_batch("CREATE TABLE t (x)").unwrap();
    let switches = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let seen = std::sync::Arc::clone(&switches);
    a.authorizer(Some(move |ctx: rusqlite::hooks::AuthContext<'_>| {
        if let rusqlite::hooks::AuthAction::Pragma {
            pragma_name,
            pragma_value: Some(_),
        } = ctx.action
            && pragma_name.eq_ignore_ascii_case("journal_mode")
        {
            seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
        rusqlite::hooks::Authorization::Allow
    }))
    .unwrap();
    let b = Connection::open(&path).unwrap();
    b.execute_batch("BEGIN IMMEDIATE").unwrap();
    let err = ensure_wal(&a, std::time::Duration::ZERO).unwrap_err();
    assert!(
        matches!(
            &err,
            rusqlite::Error::SqliteFailure(f, _) if f.code == rusqlite::ErrorCode::DatabaseBusy
        ),
        "{err:?}"
    );
    assert_eq!(
        switches.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "the switch is attempted once at a wait of zero, never retried"
    );
    let mode: String = a
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .unwrap();
    assert_eq!(mode, "delete", "the file is as it was");
    b.execute_batch("ROLLBACK").unwrap();
    ensure_wal(&a, std::time::Duration::ZERO).unwrap();
    let mode: String = a
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .unwrap();
    assert_eq!(mode, "wal");
}

/// What the store holds of each league of a realm: live tabs and live
/// characters counted per league, the realm's league-less characters
/// last under no league, another realm's rows and a retired tab in none.
#[test]
fn leagues_held_counts_each_leagues_tabs_and_characters_in_one_realm() {
    let mut s = FactsWriter::open_memory().unwrap();
    let listing = |realm: &str, league: &str| Endpoint::Stashes {
        realm: realm.into(),
        league: league.into(),
    };
    let tabs = |ids: &[&str]| json!({ "stashes": ids.iter().enumerate().map(|(i, id)| json!({ "id": id, "name": id, "type": "PremiumStash", "index": i })).collect::<Vec<_>>() });
    s.record(
        &listing("pc", "Standard"),
        &json!({}),
        200,
        &tabs(&["s1", "s2", "gone"]),
        10,
    )
    .unwrap();
    s.record(
        &listing("pc", "Standard"),
        &json!({}),
        200,
        &tabs(&["s1", "s2"]),
        11,
    )
    .unwrap();
    s.record(
        &listing("pc", "Allflame"),
        &json!({}),
        200,
        &tabs(&["a1"]),
        12,
    )
    .unwrap();
    s.record(
        &listing("xbox", "Standard"),
        &json!({}),
        200,
        &tabs(&["x1"]),
        13,
    )
    .unwrap();
    s.record(
        &Endpoint::Characters { realm: "pc".into() },
        &json!({}),
        200,
        &json!({ "characters": [
            { "id": "c-a", "name": "A", "class": "Witch", "level": 3, "league": "Rehearsal" },
            { "id": "c-b", "name": "B", "class": "Witch", "level": 3, "league": "Standard" },
            { "id": "c-c", "name": "C", "class": "Witch", "level": 3 },
        ] }),
        14,
    )
    .unwrap();
    let held = |league: Option<&str>, tabs: i64, characters: i64| LeagueHeld {
        league: league.map(str::to_string),
        tabs,
        characters,
    };
    assert_eq!(
        s.leagues_held("pc").unwrap(),
        vec![
            held(Some("Allflame"), 1, 0),
            held(Some("Rehearsal"), 0, 1),
            held(Some("Standard"), 2, 1),
            held(None, 0, 1),
        ]
    );
    assert_eq!(
        s.leagues_held("xbox").unwrap(),
        vec![held(Some("Standard"), 1, 0)]
    );
    assert_eq!(s.leagues_held("sony").unwrap(), vec![]);
}

/// A document's reads are one read snapshot. A write a second connection
/// commits between what were its component reads — injected from
/// SQLite's authorizer on the reader, as `c137_ensure_wal_…` counts its
/// pragmas, the first time a component read prepares a statement on its
/// table — never makes the document disagree with itself: `tabs`' rows
/// beside its coverage, and `store status`'s item count beside its
/// facts'.
#[test]
fn a_documents_reads_are_one_snapshot_whatever_commits_between_them() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("facts.db");
    let mut a = FactsWriter::open(&path).unwrap();
    a.record(
        &Endpoint::Stashes {
            realm: "pc".into(),
            league: "Standard".into(),
        },
        &json!({}),
        200,
        &json!({ "stashes": [ { "id": "a1", "name": "One", "type": "PremiumStash", "index": 0 } ] }),
        10,
    )
    .unwrap();
    // `b` fetches a1 the first time `a` prepares a read of `on`
    let inject = |a: &mut FactsWriter, on: &'static str| {
        let mut b = Some(FactsWriter::open(&path).unwrap());
        a.store
            .conn
            .authorizer(Some(move |ctx: rusqlite::hooks::AuthContext<'_>| {
                if let rusqlite::hooks::AuthAction::Read { table_name, .. } = ctx.action
                    && table_name == on
                    && let Some(mut b) = b.take()
                {
                    b.record(
                        &stash_ep("a1"),
                        &json!({}),
                        200,
                        &stash("a1", vec![item("x1", "Bow", 0)]),
                        20,
                    )
                    .unwrap();
                }
                rusqlite::hooks::Authorization::Allow
            }))
            .unwrap();
    };
    // `tabs`: its rows read first, then the coverage, whose locations
    // read `characters` (which the rows do not)
    inject(&mut a, "characters");
    let (rows, coverage, _) = a.tabs_document("pc", "Standard", 100).unwrap();
    let fetched = rows.iter().filter(|t| t.fetched_at.is_some()).count();
    assert_eq!(fetched, coverage.fetched, "{rows:?}\n{coverage:?}");
    a.store
        .conn
        .authorizer(None::<fn(rusqlite::hooks::AuthContext<'_>) -> rusqlite::hooks::Authorization>)
        .unwrap();

    // `tabs`' holdings (`leagues_held`) are the document's too: a listing
    // that adds a tab, committed once the rows are read, is in neither the
    // rows nor the league's count beside them
    let mut b = Some(FactsWriter::open(&path).unwrap());
    a.store
        .conn
        .authorizer(Some(move |ctx: rusqlite::hooks::AuthContext<'_>| {
            if let rusqlite::hooks::AuthAction::Read { table_name, .. } = ctx.action
                && table_name == "characters"
                && let Some(mut b) = b.take()
            {
                b.record(
                    &Endpoint::Stashes {
                        realm: "pc".into(),
                        league: "Standard".into(),
                    },
                    &json!({}),
                    200,
                    &json!({ "stashes": [
                        { "id": "a1", "name": "One", "type": "PremiumStash", "index": 0 },
                        { "id": "a2", "name": "Two", "type": "PremiumStash", "index": 1 } ] }),
                    30,
                )
                .unwrap();
            }
            rusqlite::hooks::Authorization::Allow
        }))
        .unwrap();
    let (rows, _, held) = a.tabs_document("pc", "Standard", 100).unwrap();
    let standard = held
        .iter()
        .find(|h| h.league.as_deref() == Some("Standard"))
        .map(|h| h.tabs);
    assert_eq!(standard, Some(rows.len() as i64), "{rows:?}\n{held:?}");
    a.store
        .conn
        .authorizer(None::<fn(rusqlite::hooks::AuthContext<'_>) -> rusqlite::hooks::Authorization>)
        .unwrap();

    // `store status`: its counts read first, the refused count after the
    // items count, then the facts
    let mut c = FactsWriter::open(&temp.path().join("other.db")).unwrap();
    c.record(
        &Endpoint::Stashes {
            realm: "pc".into(),
            league: "Standard".into(),
        },
        &json!({}),
        200,
        &json!({ "stashes": [ { "id": "a1", "name": "One", "type": "PremiumStash", "index": 0 } ] }),
        10,
    )
    .unwrap();
    drop(c);
    let path = temp.path().join("other.db");
    let mut a = FactsWriter::open(&path).unwrap();
    let mut b = Some(FactsWriter::open(&path).unwrap());
    a.store
        .conn
        .authorizer(Some(move |ctx: rusqlite::hooks::AuthContext<'_>| {
            if let rusqlite::hooks::AuthAction::Read { table_name, .. } = ctx.action
                && table_name == "refused"
                && let Some(mut b) = b.take()
            {
                b.record(
                    &stash_ep("a1"),
                    &json!({}),
                    200,
                    &stash("a1", vec![item("x2", "Bow", 0)]),
                    20,
                )
                .unwrap();
            }
            rusqlite::hooks::Authorization::Allow
        }))
        .unwrap();
    let st = a.status().unwrap();
    assert_eq!(st.items as usize, st.facts.items, "{st:?}");
    assert_eq!(st.facts.fetched, 0, "{st:?}");
}

/// A substash whose map tab a listing retired keeps its row (the planner
/// reports it as orphaned, C54) and is no live location, in `tabs` as in
/// the facts, which leave it out through its parent. One reading of a
/// live tab, the parent's fate included: gone in `tabs`' rows, in every
/// coverage and in the leagues' holdings alike.
#[test]
fn a_substash_whose_parent_was_retired_is_gone_alike_in_tabs_and_the_facts() {
    let mut s = FactsWriter::open_memory().unwrap();
    let listing = Endpoint::Stashes {
        realm: "pc".into(),
        league: "Standard".into(),
    };
    s.record(
        &listing,
        &json!({}),
        200,
        &json!({ "stashes": [ { "id": "m1", "name": "Maps", "type": "MapStash", "index": 0 },
                              { "id": "k1", "name": "Keep", "type": "PremiumStash", "index": 1 } ] }),
        1,
    )
    .unwrap();
    s.record(
        &stash_ep("m1"),
        &json!({}),
        200,
        &json!({ "stash": { "id": "m1", "name": "Maps", "type": "MapStash", "items": [],
                 "children": [ { "id": "s1", "name": "", "type": "MapStash", "parent": "m1", "metadata": { "items": 1 } } ] } }),
        2,
    )
    .unwrap();
    // the listing drops the map tab: s1's row stays, orphaned
    s.record(
        &listing,
        &json!({}),
        200,
        &json!({ "stashes": [ { "id": "k1", "name": "Keep", "type": "PremiumStash", "index": 0 } ] }),
        3,
    )
    .unwrap();
    let orphan: Option<i64> = s
        .conn
        .query_row("SELECT removed_at FROM tabs WHERE id = 's1'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(
        orphan, None,
        "the orphan's row stays, its own removed_at unset"
    );
    let (rows, coverage, held) = s.tabs_document("pc", "Standard", 10).unwrap();
    let ids: Vec<&str> = rows.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, ["k1"], "{rows:?}");
    // the league's holdings count it out too, the document's and the
    // store's
    let one = vec![LeagueHeld {
        league: Some("Standard".into()),
        tabs: 1,
        characters: 0,
    }];
    assert_eq!(held, one, "the tabs document's holdings");
    assert_eq!(s.leagues_held("pc").unwrap(), one, "the store's holdings");
    assert_eq!(
        rows.len(),
        coverage.fetched + coverage.never_fetched + coverage.folders,
        "{coverage:?}"
    );
    let st = s.status().unwrap();
    assert_eq!(st.tabs, 1, "{st:?}");
    assert_eq!(st.facts.fetched + st.facts.never_fetched, 1, "{st:?}");
}

/// `ACQ_NOW` unset is the system clock; whole seconds since 1970
/// are the instant every process of a test reads; anything else is
/// refused in words that say the form, the refusal each binary makes at
/// start.
#[test]
fn the_now_knob_fixes_whole_seconds_and_refuses_anything_else() {
    use std::ffi::OsStr;
    assert_eq!(parse_now(None), Ok(None));
    assert_eq!(parse_now(Some(OsStr::new("0"))), Ok(Some(0)));
    assert_eq!(
        parse_now(Some(OsStr::new("1762300000"))),
        Ok(Some(1_762_300_000))
    );
    for bad in ["-1", "now", "1.5", "", " 1762300000"] {
        assert_eq!(
            parse_now(Some(OsStr::new(bad))),
            Err(format!(
                "ACQ_NOW={bad} is refused: it takes whole seconds since 1970, the one instant \
                 every process of a test reads as now (unset, the system clock)"
            )),
        );
    }
}

/// The clock's pins each run in a fresh process: this process's now is one
/// global cell, and `cargo test` runs a binary's tests side by side in
/// one process. Unless this process is the child for `test` (in
/// `module`, `module_path!()` at the call), run it again as a child,
/// assert the child passed, and answer true so the caller returns; in
/// the child, answer false so the caller runs its body.
fn ran_as_a_fresh_process(module: &str, test: &str) -> bool {
    const CHILD: &str = "ACQ_STORE_PIN_CHILD";
    if std::env::var(CHILD).as_deref() == Ok(test) {
        return false;
    }
    let module = module.split_once("::").map_or(module, |(_, rest)| rest);
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            format!("{module}::{test}"),
            "--exact".into(),
            "--nocapture".into(),
            "--test-threads=1".into(),
        ])
        .env(CHILD, test)
        .env_remove(crate::NOW_KNOB)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && said.contains("1 passed"),
        "the fresh process for {test}: {}\n{said}\n{}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    true
}

/// A process that pins its now reads that instant from then on,
/// and a second pin answers the first.
#[test]
fn a_pinned_now_is_the_processes_now_and_a_second_pin_answers_the_first() {
    if ran_as_a_fresh_process(
        module_path!(),
        "a_pinned_now_is_the_processes_now_and_a_second_pin_answers_the_first",
    ) {
        return;
    }
    assert_eq!(crate::pin_now(1_762_300_000), Ok(1_762_300_000));
    assert_eq!(crate::now(), 1_762_300_000);
    assert_eq!(crate::pin_now(1_762_300_009), Ok(1_762_300_000));
    assert_eq!(crate::now(), 1_762_300_000);
}

/// A pin after the process read its clock unpinned is refused in
/// words, never half applied.
#[test]
fn a_pin_after_an_unpinned_read_is_refused() {
    if ran_as_a_fresh_process(module_path!(), "a_pin_after_an_unpinned_read_is_refused") {
        return;
    }
    let read = crate::now();
    assert!(read > 0);
    let at = 1_762_300_000;
    assert_eq!(
        crate::pin_now(at),
        Err(format!(
            "this process read the system clock before its now was pinned at {at}"
        ))
    );
}
