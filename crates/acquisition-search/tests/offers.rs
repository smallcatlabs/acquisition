//! What a refusal offers (`search/LEDGER.md`, H5): a way on that is a
//! command at a terminal is a request too, beside the reading, for a
//! caller that sends requests and types nothing — and each one runs.

use crate::common;

use acquisition_search::answer::{Asked, Request};
use acquisition_search::{Corpus, SearchError};
use common::*;
use serde_json::{Value, json};

/// Every request a refusal offers, each read as `--request` reads one.
fn offered(e: &Value) -> Vec<Request> {
    e["offers"]
        .as_array()
        .unwrap_or_else(|| panic!("no offers: {e}"))
        .iter()
        .map(|offer| Asked::read(offer).unwrap().request)
        .collect()
}

/// A continuation refused across a changed basis offers the request from
/// its start: the command the reading is, and a request that answers.
#[test]
fn a_changed_basis_offers_the_request_from_its_start() {
    let mut s = worked();
    let corpus = load(&s, Some("pc"));
    let first = as_json(
        &read_back(
            &corpus,
            &Asked::read(&json!({ "query": { "text": "" }, "view": { "rows": { "limit": 3 } } }))
                .unwrap(),
        )
        .unwrap(),
    );
    let next = Asked::read(&first["view"]["rows"]["next"]).unwrap();
    fetch_tab(&mut s, "pc", "Standard", "t3", "Never", vec![], 40);
    let later = load(&s, Some("pc"));
    let e = read_back(&later, &next).unwrap_err().to_json();
    assert_eq!(e["kind"], "basis_changed", "{e}");
    let offers = offered(&e);
    assert_eq!(offers.len(), 1, "{e}");
    // said in the request's words, never a terminal's command
    assert_eq!(e["offers"][0]["says"], "the same request from its start");
    assert_eq!(
        e["offers"][0]["request"],
        json!({
            "scope": { "account": "u-1", "realm": "pc", "membership": "live" },
            "query": { "text": "" },
            "view": { "rows": { "limit": 3 } },
        })
    );
    let again = as_json(&answered(&later, &offers[0]).unwrap());
    assert_eq!(again["rows"], first["rows"]);
}

/// `show` of a tab's id offers the search that lists what is in it.
#[test]
fn an_id_that_is_a_tab_offers_the_search_of_it() {
    let s = worked();
    let e = show(&s, "t1", false).unwrap_err().to_json();
    assert_eq!(e["kind"], "not_an_item", "{e}");
    let offers = offered(&e);
    assert_eq!(
        e["offers"][0]["says"],
        "the search of what is in the tab `Rings`"
    );
    assert_eq!(offers[0].query.text.as_deref(), Some("id:t1"));
    let intent = intent(&s);
    let corpus = held_to_fresh(offers[0].corpus(&s, &intent).unwrap(), &s, &intent);
    let listed = as_json(&answered(&corpus, &offers[0]).unwrap());
    assert!(listed["total"]["matched"].as_u64().unwrap() > 0, "{listed}");
    assert!(
        listed["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["place"]["id"] == "t1"),
        "{listed}"
    );
}

/// Over a store of several realms a request naming none is refused, and
/// offered again once for each realm held: read in the request's words
/// (C143, never a terminal's flag), and the request itself with that
/// realm in its scope, saying its reading. Under a scope of places only
/// the realms its places allow are offered, each passing the request's
/// own check, and the words name those alone.
#[test]
fn a_realm_needed_offers_the_request_in_each_realm() {
    let mut s = worked();
    list_tabs(&mut s, "xbox", "Standard", json!([tab("x1", "Box")]), 40);
    fetch_tab(
        &mut s,
        "xbox",
        "Standard",
        "x1",
        "Box",
        vec![ring("rx", "Rare", json!({}))],
        41,
    );
    let request: Request = serde_json::from_value(json!({
        "query": { "text": "rarity=rare" },
        "view": { "counts": { "keys": ["tab"] } },
    }))
    .unwrap();
    let e = refused_as_fresh(
        request.corpus(&s, &intent(&s)).err().unwrap(),
        &s,
        &intent(&s),
        None,
        acquisition_search::answer::Membership::Live,
    )
    .to_json();
    assert_eq!(e["kind"], "realm_needed", "{e}");
    // `all` beside each realm, as the words name it ("pc | poe2, or all"
    // offered pc and poe2 alone)
    // its ways on are its offers alone: no readings, which are how what
    // was typed could be read
    assert!(e.get("readings").is_none(), "{e}");
    let says: Vec<&Value> = e["offers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| &o["says"])
        .collect();
    assert_eq!(says, ["realm pc", "realm xbox", "realm all"], "{e}");
    let offers = offered(&e);
    assert_eq!(offers.len(), 3, "{e}");
    for (offer, realm) in offers.iter().zip(["pc", "xbox", "all"]) {
        // the request sent, in that realm, and named for the account it
        // was asked of as every request an answer holds is: with a second
        // account known, one that names none is refused
        let mut sent = serde_json::to_value(&request).unwrap();
        sent["scope"]["realm"] = json!(realm);
        sent["scope"]["account"] = json!("u-1");
        assert_eq!(serde_json::to_value(offer).unwrap(), sent);
        let intent = intent(&s);
        let corpus = held_to_fresh(offer.corpus(&s, &intent).unwrap(), &s, &intent);
        let a = as_json(&answered(&corpus, offer).unwrap());
        assert_eq!(a["scope"]["realm"], realm);
    }
    // an account the request named is kept as it was written
    let mut named = request.clone();
    named.scope.account = Some("u-1".to_string());
    let e = refused_as_fresh(
        named.corpus(&s, &intent(&s)).err().unwrap(),
        &s,
        &intent(&s),
        None,
        acquisition_search::answer::Membership::Live,
    )
    .to_json();
    assert_eq!(e["offers"][0]["request"]["scope"]["account"], "u-1");
    // the store's own read, asked with no request, has none to offer
    let bare: SearchError = refused_as_fresh(
        Corpus::load(&s, &intent(&s), None).err().unwrap(),
        &s,
        &intent(&s),
        None,
        acquisition_search::answer::Membership::Live,
    );
    assert!(bare.to_json().get("offers").is_none());

    // a scope of places (C204): every offer is a request the build
    // accepts, so no realm a place contradicts is offered, and the words
    // name the realms offered
    for (place, realms) in [
        (
            json!({ "realm": "pc", "kind": "stash", "id": "t1", "league": "Standard" }),
            &["pc", "all"][..],
        ),
        (
            json!({ "kind": "stash", "id": "t1", "league": "Standard" }),
            &["pc", "xbox"][..],
        ),
    ] {
        let mut placed = request.clone();
        placed.scope.places = vec![serde_json::from_value(place.clone()).unwrap()];
        // the refusal is in the places' words, which no read of the
        // store makes: no reference to hold it to
        let e = placed.corpus(&s, &intent(&s)).err().unwrap().to_json();
        assert_eq!(e["kind"], "realm_needed", "{e}");
        let offers = offered(&e);
        let named: Vec<String> = offers
            .iter()
            .map(|o| o.scope.realm.as_ref().unwrap().as_str().to_string())
            .collect();
        assert_eq!(named, realms, "{place}: {e}");
        for offer in &offers {
            offer.check().unwrap();
            let intent = intent(&s);
            let corpus = held_to_fresh(offer.corpus(&s, &intent).unwrap(), &s, &intent);
            answered(&corpus, offer).unwrap();
        }
        let words = e["error"].as_str().unwrap();
        assert!(words.contains("which its places allow"), "{words}");
        assert_eq!(words.contains("or all"), realms.contains(&"all"), "{words}");
    }

    // places of two realms beside one that names none: no realm takes all
    // three, so none is offered, and the words say why
    let mut placed = request.clone();
    placed.scope.places = [
        json!({ "realm": "pc", "kind": "stash", "id": "t1", "league": "Standard" }),
        json!({ "realm": "xbox", "kind": "stash", "id": "x1", "league": "Standard" }),
        json!({ "kind": "stash", "id": "t1", "league": "Standard" }),
    ]
    .map(|place| serde_json::from_value(place).unwrap())
    .to_vec();
    let e = placed.corpus(&s, &intent(&s)).err().unwrap().to_json();
    assert_eq!(e["kind"], "realm_needed", "{e}");
    assert!(e.get("offers").is_none(), "{e}");
    assert_eq!(
        e["error"],
        "this store holds 2 realms and a search names one in its scope, and no realm takes every place this one names: under all realms each place names its own realm, and under one realm every place is of it"
    );
}

/// A refusal with no way on that is a request offers none: the key is
/// absent, never an empty list.
#[test]
fn a_refusal_with_no_request_to_offer_has_no_offers() {
    let s = worked();
    let e = show(&s, "nope", false).unwrap_err().to_json();
    assert_eq!(e["kind"], "item_not_found");
    assert!(e.get("offers").is_none(), "{e}");
    let corpus = load(&s, Some("pc"));
    let e = ask(&corpus, "ring").unwrap_err().to_json();
    assert_eq!(e["kind"], "bare_word");
    assert!(e.get("offers").is_none(), "{e}");
}
