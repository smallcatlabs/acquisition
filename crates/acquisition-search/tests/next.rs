//! Continuing and exchanging (`answer.rs`; C98, C100): an answer cut at
//! its limit says how to go on, a continuation names its basis and is
//! refused across a change, and a route resubmitted on a later basis
//! reports both counts — through the crate's boundary, a request in, an
//! answer out, as JSON.

use crate::common;

use acquisition_search::Corpus;
use acquisition_search::answer::{Asked, ORDER_WORDS, Request};
use common::generated::*;
use common::*;
use proptest::prelude::*;
use serde_json::{Value, json};

fn rows_of(answer: &Value) -> Vec<Value> {
    answer["rows"].as_array().unwrap().clone()
}

fn asked(corpus: &Corpus, asked: &Value) -> Result<Value, Value> {
    let asked: Request = serde_json::from_value(asked.clone()).unwrap();
    answered(corpus, &asked)
        .map(|a| as_json(&a))
        .map_err(|e| e.to_json())
}

/// Every page of a request, each the continuation the one before named,
/// and the rows of all of them in order.
fn pages(corpus: &Corpus, first: &Value) -> (Vec<Value>, usize) {
    let mut rows = Vec::new();
    let mut request = first.clone();
    let mut asks = 0;
    loop {
        let a = asked(corpus, &request).unwrap_or_else(|e| panic!("{request}: {e}"));
        asks += 1;
        rows.extend(rows_of(&a));
        let view = &a["view"]["rows"];
        match view.get("next") {
            Some(next) => {
                assert!(view["left_out"].as_u64().unwrap() > 0, "{view}");
                // the token a terminal carries is the request, encoded
                let held: Request = serde_json::from_value(next["request"].clone()).unwrap();
                assert_eq!(
                    serde_json::to_value(Request::from_token(&held.token()).unwrap()).unwrap(),
                    next["request"]
                );
                assert!(next.get("token").is_none(), "{next}");
                request = next["request"].clone();
            }
            None => {
                assert_eq!(view["left_out"], 0, "{view}");
                return (rows, asks);
            }
        }
        assert!(asks < 1000, "a continuation that never ends");
    }
}

/// The seven of the worked example three at a time: three asks, and the
/// rows of the three in order are the rows of one ask at a limit past the
/// total — unsorted, as the items lie, and sorted either way.
#[test]
fn the_pages_of_an_answer_are_the_answer_at_a_limit_past_the_total() {
    let s = worked();
    let corpus = load(&s, Some("pc"));
    for sort in [
        json!({}),
        json!({ "sort": "pseudo.total_res" }),
        json!({ "sort": "pseudo.total_res", "desc": true }),
    ] {
        let view = |limit: u64| {
            let mut rows = sort.clone();
            rows["limit"] = json!(limit);
            json!({ "query": { "text": "" }, "view": { "rows": rows } })
        };
        let whole = asked(&corpus, &view(100)).unwrap();
        assert_eq!(whole["total"]["matched"], 7);
        assert!(whole["view"]["rows"].get("next").is_none());
        let (rows, asks) = pages(&corpus, &view(3));
        assert_eq!(asks, 3, "{sort}");
        assert_eq!(rows, rows_of(&whole), "{sort}");
    }
    // every order word either way, over the order words' world: the pages
    // joined are the whole, the set of rows the unordered answer's
    let s = orders();
    let every = all_of(&s);
    let unordered = {
        let mut ids = in_order(&asked(&every, &all_view(json!({ "limit": 100 }))).unwrap());
        ids.sort();
        ids
    };
    for word in &ORDER_WORDS {
        for desc in [false, true] {
            let view =
                |limit: u64| all_view(json!({ "limit": limit, "sort": word.word, "desc": desc }));
            let whole = asked(&every, &view(100)).unwrap();
            let (rows, asks) = pages(&every, &view(5));
            assert_eq!(asks, 3, "{} {desc}", word.word);
            assert_eq!(rows, rows_of(&whole), "{} {desc}", word.word);
            let mut ids = in_order(&whole);
            ids.sort();
            assert_eq!(ids, unordered, "{} {desc}", word.word);
        }
    }
    // the first page, as it says how to go on
    let first = asked(
        &corpus,
        &json!({ "query": { "text": "rarity=rare" }, "view": { "rows": { "limit": 2 } } }),
    )
    .unwrap();
    assert_eq!(in_order(&first), ["r1", "r2"]);
    let view = &first["view"]["rows"];
    assert_eq!(
        (&view["returned"], &view["left_out"]),
        (&json!(2), &json!(4))
    );
    let next = &view["next"]["request"];
    // a continuation names its basis, and the query, view and order it
    // continues (C100), its scope resolved
    assert_eq!(next["basis"], first["basis"]);
    assert_eq!(next["query"]["text"], "rarity=rare");
    assert_eq!(next["view"], json!({ "rows": { "limit": 2, "after": 2 } }));
    assert_eq!(next["scope"]["realm"], "pc");
    assert_eq!(next["scope"]["account"], "u-1");
    let second = asked(&corpus, next).unwrap();
    assert_eq!(in_order(&second), ["r3", "r5"]);
    assert_eq!(second["view"]["rows"]["after"], 2);
    // the counts are the answer's, on every page
    assert_eq!(second["total"], first["total"]);
    assert_eq!(second["terms"], first["terms"]);
}

/// Each id's index in a rows request's whole order: asked of `answer`
/// with `after` that index and `limit` one, it is that row, as the
/// items lie, under a sort either way, by each order word either way
/// (over the order words' world), and with the query's values as
/// columns, as they lie still; an id outside the order has
/// none, whatever the request's own `after` and `limit`.
#[test]
fn an_ids_index_is_the_place_answer_lists_its_row_at() {
    let s = worked();
    let worked = load(&s, Some("pc"));
    let o = orders();
    let every = all_of(&o);
    let words = ORDER_WORDS.iter().flat_map(|word| {
        [false, true].map(|desc| {
            (
                &every,
                "all",
                "",
                json!({ "sort": word.word, "desc": desc }),
            )
        })
    });
    for (corpus, membership, text, rows) in [
        (&worked, "live", "", json!({})),
        (&worked, "live", "", json!({ "sort": "none" })),
        (&worked, "live", "", json!({ "sort": "pseudo.total_res" })),
        (
            &worked,
            "live",
            "",
            json!({ "sort": "pseudo.total_res", "desc": true }),
        ),
        (&worked, "live", "pseudo.total_res>=0", json!({})),
    ]
    .into_iter()
    .chain(words)
    {
        let view = |after: Option<u64>, limit: u64| {
            let mut rows = rows.clone();
            rows["limit"] = json!(limit);
            if let Some(after) = after {
                rows["after"] = json!(after);
            }
            json!({
                "scope": { "membership": membership },
                "query": { "text": text },
                "view": { "rows": rows },
            })
        };
        let whole = asked(corpus, &view(None, 100)).unwrap();
        let order = in_order(&whole);
        assert!(order.len() > 3, "{whole}");
        let mut ids: Vec<&str> = order.iter().map(String::as_str).collect();
        ids.reverse();
        ids.push("not-an-item");
        // the request's own place and limit aside: a window of it
        let mut window = view(Some(2), 1);
        window["basis"] = whole["basis"].clone();
        let window: Request = serde_json::from_value(window).unwrap();
        let at: Vec<Option<usize>> = ids
            .iter()
            .map(|id| acquisition_search::index_of(corpus, &window, id).unwrap())
            .collect();
        assert_eq!(at.last(), Some(&None), "{rows}");
        for (id, at) in ids.iter().zip(&at).filter(|(id, _)| **id != "not-an-item") {
            let n = at.unwrap_or_else(|| panic!("{id} has no index under {rows}"));
            let mut one = view(Some(n as u64), 1);
            one["basis"] = whole["basis"].clone();
            let one = asked(corpus, &one).unwrap();
            assert_eq!(in_order(&one), [id.to_string()], "{text} {rows}");
            // and the index is the row's place in the whole order
            assert_eq!(order[n], *id, "{text} {rows}");
        }
    }
    // a view that lists no rows holds no order
    let counts: Request = serde_json::from_value(json!({
        "query": { "text": "" }, "view": { "counts": { "keys": ["rarity"] } },
    }))
    .unwrap();
    assert_eq!(
        acquisition_search::index_of(&worked, &counts, "r1").unwrap(),
        None
    );
}

/// A price not read is said on its own row, on the page that holds it,
/// as a sort by a value says a number not read: by price, two at a time,
/// the first page, which holds no such row, says nothing of it, and over
/// every page each row whose price was not read is marked and no other
/// row is, an unpriced one among them.
#[test]
fn a_price_not_read_is_said_with_its_row_on_the_page_that_holds_it() {
    let s = orders();
    let every = all_of(&s);
    let mut request = all_view(json!({ "limit": 2, "sort": "price" }));
    let mut said = Vec::new();
    loop {
        let a = asked(&every, &request).unwrap();
        let page: Vec<(String, Option<Value>)> = rows_of(&a)
            .iter()
            .map(|r| {
                (
                    r["id"].as_str().unwrap().to_string(),
                    r.get("order_status").cloned(),
                )
            })
            .collect();
        said.push(page);
        match a["view"]["rows"].get("next") {
            Some(next) => request = next["request"].clone(),
            None => break,
        }
    }
    // the first page says nothing of rows it does not hold; the pages
    // that hold the two unread prices say it on those rows alone
    let first = &said[0];
    assert_eq!(*first, [("p2".to_string(), None), ("p3".to_string(), None)]);
    let marked: Vec<(&str, &Value)> = said
        .iter()
        .flatten()
        .filter_map(|(id, status)| status.as_ref().map(|s| (id.as_str(), s)))
        .collect();
    let unread = json!("incomplete");
    assert_eq!(marked, [("p6", &unread), ("p7", &unread)], "{said:?}");
    assert_eq!(said.len(), 7, "{said:?}");
}

/// A request over the order words' world, under membership `all`, with
/// `rows` its rows view.
fn all_view(rows: Value) -> Value {
    json!({ "scope": { "membership": "all" }, "query": { "text": "" }, "view": { "rows": rows } })
}

/// A continuation of rows whose values the query gave unasked goes on
/// with them: it names what its request named and the query fills the
/// rest again, the same at the basis it names, so every page says the
/// values came from the query; values named are carried, and `none` is.
#[test]
fn a_continuation_goes_on_with_the_values_the_query_gave() {
    let s = worked();
    let corpus = load(&s, Some("pc"));
    for rows in [
        json!({}),
        json!({ "values": ["ilvl"] }),
        json!({ "sort": "none" }),
    ] {
        let view = |limit: u64| {
            let mut rows = rows.clone();
            rows["limit"] = json!(limit);
            json!({ "query": { "text": "pseudo.total_res>=0" }, "view": { "rows": rows } })
        };
        let whole = asked(&corpus, &view(100)).unwrap();
        assert!(whole["total"]["matched"].as_u64().unwrap() > 3, "{whole}");
        let first = asked(&corpus, &view(3)).unwrap();
        let next = &first["view"]["rows"]["next"]["request"]["view"]["rows"];
        assert_eq!(next.get("values"), rows.get("values"), "{rows}: {next}");
        assert_eq!(next.get("sort"), rows.get("sort"), "{rows}: {next}");
        let second = asked(&corpus, &first["view"]["rows"]["next"]["request"]).unwrap();
        for page in [&whole, &first, &second] {
            let said = &page["view"]["rows"];
            assert_eq!(
                said["sort"], whole["view"]["rows"]["sort"],
                "{rows}: {said}"
            );
            assert_eq!(
                said["values"], whole["view"]["rows"]["values"],
                "{rows}: {said}"
            );
        }
        let (paged, _) = pages(&corpus, &view(3));
        assert_eq!(paged, rows_of(&whole), "{rows}");
        // left to the query, every page says the list is the query's;
        // named, none does
        let said = &second["view"]["rows"];
        assert_eq!(
            said.get("values_from_query").is_some(),
            rows.get("values").is_none(),
            "{said}"
        );
    }
}

/// A continuation is refused across a changed basis, and the refusal
/// names both (C98, C100): a fetch between two pages.
#[test]
fn a_continuation_is_refused_across_a_changed_basis_and_names_both() {
    let mut s = worked();
    let corpus = load(&s, Some("pc"));
    let first = asked(
        &corpus,
        &json!({ "query": { "text": "" }, "view": { "rows": { "limit": 3 } } }),
    )
    .unwrap();
    let next = first["view"]["rows"]["next"]["request"].clone();
    let before = first["basis"]["snapshot"]["response"].as_i64().unwrap();
    // held, the corpus still answers at its basis
    assert!(asked(&corpus, &next).is_ok());

    fetch_tab(&mut s, "pc", "Standard", "t3", "Never", vec![], 40);
    let later = load(&s, Some("pc"));
    let now = later.basis.snapshot.response;
    assert!(now > before);
    let e = asked(&later, &next).unwrap_err();
    assert_eq!(e["kind"], "basis_changed", "{e}");
    let message = e["error"].as_str().unwrap();
    assert!(
        message.contains(&before.to_string()) && message.contains(&now.to_string()),
        "{e}"
    );
    // the way on is the request from its start, said in the request's
    // words: the same scope and limit, no place (a terminal's spelling
    // is the CLI's, `printed.rs`)
    assert_eq!(e["offers"][0]["says"], "the same request from its start");
    let start: Request = serde_json::from_value(e["offers"][0]["request"].clone()).unwrap();
    assert_eq!(
        serde_json::to_value(&start).unwrap(),
        json!({ "query": { "text": "" },
                "scope": { "account": "u-1", "membership": "live", "realm": "pc" },
                "view": { "rows": { "limit": 3 } } }),
    );
    // the same request without its place is no continuation: it answers
    let mut again = next.clone();
    again["view"]["rows"]
        .as_object_mut()
        .unwrap()
        .shift_remove("after");
    assert_eq!(asked(&later, &again).unwrap()["total"]["matched"], 7);
}

/// What makes a request a continuation is its place, and a place needs
/// the basis it was counted at.
#[test]
fn a_place_without_a_basis_is_an_authoring_error() {
    let s = worked();
    let corpus = load(&s, Some("pc"));
    let e = asked(
        &corpus,
        &json!({ "query": { "text": "" }, "view": { "rows": { "after": 3 } } }),
    )
    .unwrap_err();
    assert_eq!(e["kind"], "view", "{e}");
    let placed: Request =
        serde_json::from_value(json!({ "view": { "rows": { "after": 3 } } })).unwrap();
    assert!(placed.check().is_err());
    // a place past the total is an empty page, never an error
    let first = asked(
        &corpus,
        &json!({ "query": { "text": "" }, "view": { "rows": { "limit": 3 } } }),
    )
    .unwrap();
    let mut far = first["view"]["rows"]["next"]["request"].clone();
    far["view"]["rows"]["after"] = json!(70);
    let a = asked(&corpus, &far).unwrap();
    assert_eq!(rows_of(&a), Vec::<Value>::new());
    assert_eq!(a["view"]["rows"]["left_out"], 0);
    assert!(a["view"]["rows"].get("next").is_none());
}

/// A limit of nothing returns no row, and a continuation from it would
/// return none again for ever: it says what it left out and names no way
/// on but a larger limit.
#[test]
fn a_limit_of_nothing_has_no_continuation() {
    let s = worked();
    let corpus = load(&s, Some("pc"));
    let a = asked(
        &corpus,
        &json!({ "query": { "text": "" }, "view": { "rows": { "limit": 0 } } }),
    )
    .unwrap();
    let view = &a["view"]["rows"];
    assert_eq!(
        (&view["returned"], &view["left_out"]),
        (&json!(0), &json!(7))
    );
    assert!(view.get("next").is_none(), "{view}");
    // and from a place: a token's limit set to nothing
    let first = asked(
        &corpus,
        &json!({ "query": { "text": "" }, "view": { "rows": { "limit": 3 } } }),
    )
    .unwrap();
    let mut none = first["view"]["rows"]["next"]["request"].clone();
    none["view"]["rows"]["limit"] = json!(0);
    let a = asked(&corpus, &none).unwrap();
    assert_eq!(a["view"]["rows"]["left_out"], 4);
    assert!(a["view"]["rows"].get("next").is_none());
}

/// What an answer holds beside a request is read as the answer holds it:
/// a `next` with its token, an offer with its path, a route to the rest
/// with no count — each is the request inside, and none says what a
/// count said before.
#[test]
fn a_next_and_an_offer_are_read_whole_as_an_answer_holds_them() {
    let s = worked();
    let corpus = load(&s, Some("pc"));
    let first = asked(
        &corpus,
        &json!({ "query": { "text": "" }, "view": { "rows": { "limit": 3 } } }),
    )
    .unwrap();
    let next = &first["view"]["rows"]["next"];
    let read = Asked::read(next).unwrap();
    assert!(read.before.is_none());
    assert_eq!(
        in_order(&as_json(&read_back(&corpus, &read).unwrap())),
        ["r4", "r5", "r6"]
    );
    let zero = as_json(&ask(&corpus, "rarity=magic pseudo.total_res<60").unwrap());
    let offers = &zero["zero"]["offers"];
    for offer in [&offers["explain"][0], &offers["context"]] {
        let read = Asked::read(offer).unwrap_or_else(|e| panic!("{offer}: {e}"));
        assert!(read.before.is_none());
        read_back(&corpus, &read).unwrap();
    }
    // a route with a basis and no count: the request, nothing before
    let mut rest = zero["terms"][0]["matched"].clone();
    rest.as_object_mut().unwrap().shift_remove("count");
    assert!(Asked::read(&rest).unwrap().before.is_none());
}

/// A token is the continuation's request and nothing else; what is no
/// token is an error of its own kind.
#[test]
fn a_token_that_is_none_is_refused() {
    for token in ["", "abc", "acq1.", "acq1.!!!", "acq1.e30", "acq2.e30"] {
        let e = Request::from_token(token).unwrap_err();
        assert_eq!(
            serde_json::to_value(e.kind).unwrap(),
            "token",
            "`{token}`: {e}"
        );
    }
}

/// The basis is stated once in an answer (C98; B3, `search/LEDGER.md`): a
/// route carries its count and its request and no basis. Read back, it
/// says what it said when it was printed only where the count has moved
/// since; a caller who sends the answer's basis beside it is told
/// whenever the basis has moved, each part named, the count the same or
/// not (`answer.rs`).
#[test]
fn a_route_read_back_reports_both_counts_with_its_basis_or_without() {
    let mut s = worked();
    let corpus = load(&s, Some("pc"));
    let a = as_json(&ask(&corpus, "rarity=rare").unwrap());
    let route = a["terms"][0]["matched"].clone();
    assert_eq!(route["count"], 6);
    assert!(route.get("counted_at").is_none(), "{route}");
    let mut labelled = route.clone();
    labelled["counted_at"] = a["basis"].clone();

    let read = |corpus: &Corpus, value: &Value| -> Value {
        let asked = Asked::read(value).unwrap();
        as_json(&read_back(corpus, &asked).unwrap())
    };
    for sent in [&route, &labelled] {
        let same = read(&corpus, sent);
        assert_eq!(same["total"]["matched"], 6);
        assert!(same.get("before").is_none(), "{}", same["before"]);
    }

    // a magic ring more, in the tab never fetched: the basis moves and
    // the count of rares does not
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t3",
        "Never",
        vec![item("m8", "", "Two-Stone Ring", "Magic", json!({}))],
        40,
    );
    let later = load(&s, Some("pc"));
    assert!(read(&later, &route).get("before").is_none());
    let told = read(&later, &labelled);
    assert_eq!(told["total"]["matched"], 6);
    assert_eq!(
        told["before"],
        json!({ "count": 6, "counted_at": a["basis"] })
    );
    assert_ne!(told["basis"], a["basis"]);

    // a rare ring more: the count moves
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t3",
        "Never",
        vec![
            item("m8", "", "Two-Stone Ring", "Magic", json!({})),
            item("r8", "Ring r8", "Two-Stone Ring", "Rare", json!({})),
        ],
        50,
    );
    let last = load(&s, Some("pc"));
    let moved = read(&last, &route);
    assert_eq!(moved["total"]["matched"], 7);
    assert_eq!(moved["before"], json!({ "count": 6 }));
    assert_eq!(
        read(&last, &labelled)["before"],
        json!({ "count": 6, "counted_at": a["basis"] })
    );

    // a bare request is read as one, and what is neither is refused: a
    // basis beside no count is a label on nothing
    let bare = read(&last, &route["request"]);
    assert_eq!(bare["total"]["matched"], 7);
    assert!(bare.get("before").is_none());
    for bad in [
        json!([]),
        json!({ "count": 6 }),
        json!({ "query": 3 }),
        json!({ "counted_at": a["basis"], "request": route["request"] }),
        json!({ "count": 6, "counted_at": 3, "request": route["request"] }),
    ] {
        assert!(Asked::read(&bad).is_err(), "{bad}");
    }
}

proptest! {
    #![proptest_config(config(48, 48))]
    /// For any query, any sort and any limit, the pages in order are the
    /// answer at a limit past the total.
    #[test]
    fn the_pages_are_the_whole_for_any_query_sort_and_limit(
        q in query(true), sort in proptest::option::of(sort()), desc in any::<bool>(),
        limit in 1usize..4,
        bodies in proptest::collection::vec(body(true), 0..7),
    ) {
        let mut all = anchors();
        all.extend(bodies.iter().map(Body::json));
        let (corpus, _) = fixture(all);
        let text = q_text(&q, Spelling::Authored);
        let sort = sort.and_then(|s| sort_text(&s, Spelling::Authored));
        let view = |limit: usize| {
            let mut rows = json!({ "limit": limit });
            if let Some(sort) = &sort {
                rows["sort"] = json!(sort);
                rows["desc"] = json!(desc);
            }
            json!({ "query": { "text": text }, "view": { "rows": rows } })
        };
        let whole = match asked(&corpus, &view(10_000)) {
            Ok(whole) => whole,
            // a query or a sort the binder refuses pages nowhere
            Err(_) => return Ok(()),
        };
        let (rows, asks) = pages(&corpus, &view(limit));
        prop_assert_eq!(&rows, &rows_of(&whole), "`{}` sorted by {:?}", text, sort);
        let total = whole["total"]["matched"].as_u64().unwrap() as usize;
        prop_assert_eq!(asks, total.div_ceil(limit).max(1));
    }
}

/// A facts file deleted and refetched to the id a token already names is
/// another basis (C98; B2, `search/LEDGER.md`): the same three responses
/// land again an hour later, another item second, and the token is
/// refused where it would have continued into that file's rows. The same
/// responses at the same times are the same state, and it continues.
#[test]
fn a_file_deleted_and_refetched_to_the_same_revision_is_another_basis() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("facts.db");
    let build = |shift: i64, second: &str| {
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
        }
        let mut s = acquisition_store::FactsWriter::open(&path).unwrap();
        s.record(
            &acquisition_store::Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": "u-1", "name": "A" }),
            1 + shift,
        )
        .unwrap();
        list_tabs(
            &mut s,
            "pc",
            "Standard",
            json!([tab("t1", "Rings")]),
            10 + shift,
        );
        let ring = |id: &str| ring(id, "Rare", json!({ "explicitMods": lines(&[95], 65) }));
        fetch_tab(
            &mut s,
            "pc",
            "Standard",
            "t1",
            "Rings",
            vec![ring("r1"), ring(second), ring("r3")],
            20 + shift,
        );
        s
    };
    let page = json!({ "query": { "text": "" }, "view": { "rows": { "limit": 1 } } });

    let s = build(0, "r2");
    let first = asked(&load(&s, Some("pc")), &page).unwrap();
    assert_eq!(
        first["basis"]["snapshot"],
        json!({ "response": 3, "at": 20, "facts_version": 11 })
    );
    let next = first["view"]["rows"]["next"]["request"].clone();
    drop(s);

    let s = build(0, "r2");
    assert_eq!(
        in_order(&asked(&load(&s, Some("pc")), &next).unwrap()),
        ["r2"]
    );
    drop(s);

    let s = build(3600, "zz");
    let later = load(&s, Some("pc"));
    assert_eq!(later.basis.snapshot.response, 3);
    let e = asked(&later, &next).unwrap_err();
    assert_eq!(e["kind"], "basis_changed", "{e}");
    assert!(
        e["error"]
            .as_str()
            .unwrap()
            // a time is said as a time, never as an epoch (C53)
            .contains(
                "recorded 1970-01-01 00:00:20 UTC then, recorded 1970-01-01 01:00:20 UTC now"
            ),
        "{e}"
    );
}

/// The basis names the build (C98; B1, `search/LEDGER.md`): twelve hex
/// digits, the same in every answer of one build, and a continuation an
/// answer of another build printed is refused, both builds named — two
/// builds may order or count one request differently.
#[test]
fn a_continuation_of_another_build_is_refused_and_names_both() {
    let s = worked();
    let corpus = load(&s, Some("pc"));
    let first = asked(
        &corpus,
        &json!({ "query": { "text": "" }, "view": { "rows": { "limit": 3 } } }),
    )
    .unwrap();
    let build = first["basis"]["build"].as_str().unwrap().to_string();
    assert!(
        build.len() == 12 && build.chars().all(|c| c.is_ascii_hexdigit()),
        "{build}"
    );
    let mut next = first["view"]["rows"]["next"]["request"].clone();
    assert_eq!(next["basis"]["build"], build);
    assert!(asked(&corpus, &next).is_ok());

    next["basis"]["build"] = json!("0123456789ab");
    let e = asked(&corpus, &next).unwrap_err();
    assert_eq!(e["kind"], "basis_changed", "{e}");
    assert!(
        e["error"]
            .as_str()
            .unwrap()
            .contains(&format!("build 0123456789ab then, build {build} now")),
        "{e}"
    );
}

/// A request read from inside what an answer held it in is whole (K7):
/// a scope, a query, a view, a context or a basis written beside it has
/// nowhere to stand, and is refused where it would be dropped unread.
#[test]
fn nothing_of_a_request_stands_beside_a_request() {
    let inner = json!({ "query": { "text": "rarity=rare" } });
    for (key, value) in [
        ("scope", json!({ "realm": "pc" })),
        ("query", json!({ "text": "rarity=magic" })),
        ("view", json!({ "counts": { "keys": ["tab"] } })),
        ("context", json!("corpus")),
        ("basis", json!({})),
    ] {
        let mut sent = json!({ "request": inner, "count": 6 });
        sent[key] = value;
        let e = Asked::read(&sent).unwrap_err();
        assert_eq!(e.kind, acquisition_search::ErrorKind::Tree, "{key}");
        assert!(
            e.message.contains(&format!("`{key}`")),
            "{key}: {}",
            e.message
        );
    }
    // what an answer prints beside one is read past: a route's
    // denominator, a next's token, an offer's path and node
    let held = json!({ "request": inner, "count": 6, "denominator": "scope",
                       "token": "acq1.x", "path": "1", "node": "rarity=rare" });
    assert!(Asked::read(&held).is_ok());
}

/// TRADE_ID of the frontends' tests: a site search of the explicit life
/// lines' sum at 70 or more, with a crucible tree path in the remainder.
const TRADE_ID: &str = "H4sIAAAAAAAA_5XM0QrCMAyF4XfJdZFhB2N7FRlSuwiB2JYtFUfJu5speO9t_pyvwSZB6gZTg1yEcoIJcmJKCOo-0dqlgewFLYW0gIM7seD6DbTYGV-FKZKcjsHVn8fR90PXe_t9Bq548A8ye-hUZ3U_L6410o3xL9SEWd8TZHM0ugAAAA";

/// C113, the request-level rules of a site search: a continuation keeps
/// the site search and its report; a text beside it that is not its
/// translation is refused; a scope realm beside a URL is the URL's or a
/// refusal; a trade that is neither text nor an object is refused — each
/// a `trade` refusal, before anything is counted.
#[test]
fn a_site_search_is_kept_by_its_continuation_and_its_request_is_whole() {
    let s = worked();
    let corpus = load(&s, Some("pc"));
    let url = format!("https://www.pathofexile.com/trade/search/Standard/{TRADE_ID}");
    let first = asked(
        &corpus,
        &json!({ "query": { "trade": url }, "view": { "rows": { "limit": 2 } } }),
    )
    .unwrap();
    assert_eq!(first["query"]["trade"]["source"], "url", "{first}");
    let next = &first["view"]["rows"]["next"];
    assert_eq!(next["request"]["query"]["trade"], json!(url), "{next}");
    let second = as_json(&read_back(&corpus, &Asked::read(next).unwrap()).unwrap());
    assert_eq!(second["query"]["trade"], first["query"]["trade"]);
    assert!(!in_order(&second).is_empty(), "{second}");

    for refused in [
        json!({ "query": { "trade": url, "text": "league=Standard" } }),
        json!({ "scope": { "realm": "sony" }, "query": { "trade": url } }),
        json!({ "query": { "trade": 7 } }),
    ] {
        let e = asked(&corpus, &refused).unwrap_err();
        assert_eq!(e["kind"], "trade", "{refused}: {e}");
    }
    let resolved = asked(
        &corpus,
        &json!({ "scope": { "realm": "pc" }, "query": { "trade": url } }),
    )
    .unwrap();
    assert_eq!(resolved["query"], first["query"]);
}

/// C53, the read economy: a request that names no limit returns the
/// store's one bound of rows, never a number of the search's own, counts
/// the rest and continues — over more matching items than the bound, so
/// the default is seen to cut. Followed, the continuation keeps the
/// bound and reaches every match once.
#[test]
fn an_unlimited_request_over_more_than_ten_matching_items_returns_ten_counts_the_rest_and_continues()
 {
    use acquisition_store::bound::LISTED;
    let mut s = store();
    list_tabs(&mut s, "pc", "Standard", json!([tab("d1", "Dump")]), 10);
    let n = LISTED + 7;
    let rings = (0..n)
        .map(|i| {
            item(
                &format!("r{i:02}"),
                &format!("Ring {i}"),
                "Iron Ring",
                "Rare",
                json!({}),
            )
        })
        .collect();
    fetch_tab(&mut s, "pc", "Standard", "d1", "Dump", rings, 20);
    let corpus = load(&s, Some("pc"));

    let first = asked(&corpus, &json!({ "query": { "text": "rarity=rare" } })).unwrap();
    assert_eq!(first["total"]["matched"], n, "{first}");
    let view = &first["view"]["rows"];
    assert_eq!(
        (&view["limit"], &view["returned"], &view["left_out"]),
        (&json!(LISTED), &json!(LISTED), &json!(n - LISTED)),
        "{view}"
    );
    assert_eq!(rows_of(&first).len(), LISTED);
    let next = &view["next"]["request"];
    assert_eq!(next["view"]["rows"]["limit"], LISTED, "{next}");
    assert_eq!(next["view"]["rows"]["after"], LISTED, "{next}");

    let (all, asks) = pages(&corpus, &json!({ "query": { "text": "rarity=rare" } }));
    assert_eq!(asks, 2);
    let ids: std::collections::BTreeSet<&str> =
        all.iter().map(|r| r["id"].as_str().unwrap()).collect();
    assert_eq!(ids.len(), n, "every match once");
}
