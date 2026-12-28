//! What a window keeps between asks (C206), seen from outside: the same
//! ask is the same document, and a store that moved is never answered
//! from what was kept.

use acquisition_store::{Endpoint, FactsWriter};
use acquisition_window::document::Body;
use serde_json::json;

use crate::world::{drawn, list, seeded, standard, world};

#[test]
fn c206_an_ask_made_again_is_answered_the_same_document() {
    let mut world = world();
    for acts in [
        "[]",
        r#"[{"edit":{"input":"query","text":"rarity=rare"}}]"#,
        r#"[{"by":"item"},{"order":{"column":"ilvl"}}]"#,
    ] {
        let first = world.after(&standard(), acts);
        // another search between the two, so the second is not the slot's
        world.after(&standard(), r#"[{"edit":{"input":"name","text":"orb"}}]"#);
        let again = world.after(&standard(), acts);
        assert_eq!(
            serde_json::to_value(&first).unwrap(),
            serde_json::to_value(&again).unwrap(),
            "{acts}"
        );
    }
}

#[test]
fn c206_a_store_that_moved_is_answered_at_its_new_basis_with_nothing_kept_from_the_old() {
    let mut world = world();
    let open = r#"[{"toggle":{"place":"t3"}}]"#;
    let before = world.after(&standard(), open);
    assert!(list(&before).contains("- t3 [0]"), "{}", list(&before));

    // the tab never fetched is fetched, by another handle
    let endpoint = Endpoint::Stash {
        realm: seeded::PC.into(),
        league: seeded::STANDARD.into(),
        id: seeded::NEVER_FETCHED_TAB.into(),
        sub: None,
    };
    FactsWriter::open(&world.facts)
        .unwrap()
        .record(
            &endpoint,
            &json!({ "realm": seeded::PC, "league": seeded::STANDARD }),
            200,
            &json!({ "stash": { "id": seeded::NEVER_FETCHED_TAB, "name": seeded::NEVER_FETCHED_NAME,
                "type": "PremiumStash", "items": [seeded::orb("i-new", None)] } }),
            crate::world::NOW - 60,
        )
        .unwrap();

    let after = world.after(&standard(), open);
    assert!(
        list(&after).contains("- t3 [1]\n  i-new"),
        "{}",
        list(&after)
    );
    assert_ne!(after.basis, before.basis);
    assert_ne!(drawn(&after).list.key, drawn(&before).list.key);
    assert_eq!(drawn(&after).items, drawn(&before).items + 1);
}

/// The leagues a window offers are read once a state of the store
/// (#567), whatever is asked between: a row changed behind the store's
/// back, which no recorded response moves the store for, is read by no
/// later ask, in another league, back in the first, or under a form that
/// makes no query; and a league that lands is read by the ask after it,
/// whichever body it draws.
#[test]
fn c206_the_leagues_offered_are_read_once_a_state_of_the_store_and_again_when_it_moves() {
    let mut world = world();
    let names = |document: &acquisition_window::Document| -> Vec<String> {
        document
            .leagues
            .iter()
            .map(|l| format!("{} {}", l.realm, l.name))
            .collect()
    };
    let before = names(&world.after(&standard(), "[]"));
    assert_eq!(
        before,
        ["pc Hardcore", "pc Standard", "poe2 Standard", "pc Settlers"]
    );

    // a character's league changed with no response recorded: the
    // store's revision stands, so the corpus does, and so do the leagues
    rusqlite::Connection::open(&world.facts)
        .unwrap()
        .execute(
            "UPDATE characters SET league = 'Unrecorded' WHERE realm = 'pc'",
            [],
        )
        .unwrap();
    let unmoved = world.after(&standard(), "[]");
    assert_eq!(
        names(&unmoved),
        before,
        "an unmoved store is not read again"
    );
    let hardcore = r#"[{"league":{"realm":"pc","name":"Hardcore"}}]"#;
    let unfinished = r#"[{"edit":{"input":"query","text":"ilvl>="}}]"#;
    for (asked, acts) in [
        ("another league", hardcore),
        ("the first again", "[]"),
        ("another league again", hardcore),
        ("a form that makes no query", unfinished),
        ("that form again", unfinished),
    ] {
        let document = world.after(&standard(), acts);
        assert_eq!(names(&document), before, "{asked}: not read again");
    }
    assert!(matches!(
        world.after(&standard(), unfinished).body,
        Body::Refused(_)
    ));

    // a stash listing of a league the store did not hold lands
    FactsWriter::open(&world.facts)
        .unwrap()
        .record(
            &Endpoint::Stashes {
                realm: seeded::PC.into(),
                league: "Landed".into(),
            },
            &json!({ "realm": seeded::PC, "league": "Landed" }),
            200,
            &json!({ "stashes": [{ "id": "l1", "name": "New", "type": "PremiumStash", "index": 0 }] }),
            crate::world::NOW - 60,
        )
        .unwrap();
    let after = world.after(&standard(), unfinished);
    let refused = names(&after);
    assert!(refused.contains(&"pc Landed".to_string()), "{refused:?}");
    let landed = world.after(&standard(), "[]");
    // every body says the basis it was made at (C98), a list's its
    // corpus's and any other's the store's as it stands: one for all
    // three at one state of the store, and another once it moved
    assert_ne!(landed.basis, unmoved.basis);
    let chosen = world.ask("{}");
    assert!(matches!(chosen.body, Body::Choose), "{:?}", chosen.body);
    drawn(&landed);
    assert_eq!(
        (&chosen.basis, &after.basis),
        (&landed.basis, &landed.basis)
    );
    let landed = names(&landed);
    assert_eq!(landed, refused, "one state of the store, one list");
    assert!(landed.contains(&"pc Landed".to_string()), "{landed:?}");
    assert!(landed.contains(&"pc Unrecorded".to_string()), "{landed:?}");
}

#[test]
fn the_lists_key_is_equal_exactly_where_a_row_means_the_same_row() {
    let mut world = world();
    let key = |world: &mut crate::world::World, acts: &str| {
        drawn(&world.after(&standard(), acts)).list.key.clone()
    };
    let plain = key(&mut world, "[]");
    assert_eq!(key(&mut world, "[]"), plain);
    assert_eq!(
        key(&mut world, r#"[{"pick":{"item":"r1"}}]"#),
        plain,
        "a pick moves no row"
    );
    // a line that is read and not run filters nothing, so it is the
    // same list (a weighted sum over two totals, one weighted 0); so does
    // a group of the form opened
    for acts in [
        r#"[{"group":{"kind":"weight"}},
            {"stat":{"id":"pseudo.pseudo_total_fire_resistance","group":"1"}},
            {"stat":{"id":"pseudo.pseudo_total_cold_resistance","group":"1"}},
            {"edit":{"input":"1.min","text":"60"}},
            {"edit":{"input":"2.weight","text":"0"}}]"#,
        r#"[{"heading":{"group":"misc_filters"}}]"#,
    ] {
        assert_eq!(key(&mut world, acts), plain, "{acts}");
    }
    for acts in [
        r#"[{"toggle":{"place":"t1"}}]"#,
        r#"[{"order":{"column":"ilvl"}}]"#,
        r#"[{"by":"item"}]"#,
        r#"[{"edit":{"input":"query","text":"rarity=rare"}}]"#,
        r#"[{"league":{"realm":"pc","name":"Hardcore"}}]"#,
        // a column added: a row's cells are drawn with other values
        r#"[{"add_column":{"id":"explicit.stat_3299347043"}}]"#,
    ] {
        assert_ne!(key(&mut world, acts), plain, "{acts}");
    }
}
