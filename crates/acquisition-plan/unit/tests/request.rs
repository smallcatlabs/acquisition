use super::*;
use serde_json::{Value, json};

fn read(words: Value) -> Result<RefreshRequest, String> {
    let words: RequestWords = serde_json::from_value(words).map_err(|e| e.to_string())?;
    RefreshRequest::read(words).map_err(|e| e.to_string())
}

/// C240 (a refresh fetches what its request selects): a request is two
/// facets, each absent, ids or a filter, with pages and one age or none,
/// and its own reading refuses what no request means, in words that name
/// the field at fault and say what to change: ids beside filter words,
/// both ages, a word of the other kind, a word of an empty value, a list of
/// no id, pages with no tabs, neither facet, and what is no object or no
/// value where one stands. A document of one is read by the same reading,
/// so a plan file is refused as a command is.
#[test]
fn c240_a_request_is_read_from_its_words_or_refused_in_its_own() {
    // (the words, the refusal; none where they are a request)
    for (words, refusal) in [
        (json!({ "tabs": {} }), None),
        (json!({ "characters": {} }), None),
        (json!({ "tabs": {}, "characters": {}, "pages": true }), None),
        (
            json!({ "tabs": { "ids": ["t1", "t2"] }, "older_than": 3600 }),
            None,
        ),
        (
            json!({ "tabs": { "type": ["MapStash", "UniqueStash"], "not_name": "old" },
                    "never_fetched": true }),
            None,
        ),
        (
            json!({ "characters": { "class": "Witch", "name": "bank", "not_class": "Scion",
                                    "not_name": "mule" } }),
            None,
        ),
        (
            json!({}),
            Some(
                "a refresh request selects tabs, characters or both, and this one names \
                 neither: give `tabs` or `characters`",
            ),
        ),
        (
            json!({ "tabs": { "ids": ["t1"], "type": "MapStash", "not_folder": "old" } }),
            Some(
                "the request names its tabs by id and chooses tabs by `type`, `not_folder`: a \
                 request does one or the other, so leave out the ids or the filter words",
            ),
        ),
        (
            json!({ "characters": { "ids": ["c1"], "name": "bank" } }),
            Some(
                "the request names its characters by id and chooses characters by `name`: a \
                 request does one or the other, so leave out the ids or the filter words",
            ),
        ),
        (
            json!({ "tabs": {}, "older_than": 60, "never_fetched": true }),
            Some(
                "`older_than` and `never_fetched` are both given: an age is one of the two, so \
                 leave one out",
            ),
        ),
        (
            json!({ "tabs": { "class": "Witch" } }),
            Some(
                "`class` chooses characters, and it is given for the request's tabs, which are \
                 chosen by `type`, `name` and `folder`: give it for the characters, or leave it \
                 out",
            ),
        ),
        (
            json!({ "characters": { "not_folder": "old" } }),
            Some(
                "`not_folder` chooses tabs, and it is given for the request's characters, which \
                 are chosen by `class` and `name`: give it for the tabs, or leave it out",
            ),
        ),
        // the other kind's word is refused before the ids beside it
        (
            json!({ "characters": { "ids": ["c1"], "type": "MapStash" } }),
            Some(
                "`type` chooses tabs, and it is given for the request's characters, which are \
                 chosen by `class` and `name`: give it for the tabs, or leave it out",
            ),
        ),
        // text every name contains chooses nothing in particular, alone or
        // among others, and a `not_` of it would exclude every one
        (
            json!({ "tabs": { "name": "" } }),
            Some(
                "`name` is given an empty value for the request's tabs: give it text to choose \
                 the tabs by, or leave it out",
            ),
        ),
        (
            json!({ "characters": { "class": "Witch", "not_name": ["mule", ""] } }),
            Some(
                "`not_name` is given an empty value for the request's characters: give it text \
                 to choose the characters by, or leave it out",
            ),
        ),
        (
            json!({ "tabs": { "ids": [] } }),
            Some(
                "the request's `ids` of tabs is a list of none: name at least one, or leave \
                 `ids` out and a filter chooses them, every one where it has no word",
            ),
        ),
        (
            json!({ "characters": {}, "pages": true }),
            Some(
                "`pages` asks for the pages of the map and unique tabs a request selects, and \
                 this one selects no tabs: select tabs, or leave `pages` out",
            ),
        ),
    ] {
        let read_as = read(words.clone());
        assert_eq!(
            read_as.as_ref().err().map(String::as_str),
            refusal,
            "{words}"
        );
        // a document is read by the same reading, and says the same
        let document = serde_json::from_value::<RefreshRequest>(words.clone());
        assert_eq!(
            document.as_ref().err().map(|e| e.to_string()).as_deref(),
            refusal,
            "{words}"
        );
        let Ok(request) = read_as else {
            continue;
        };
        // and is written as the words that read back to it
        assert_eq!(serde_json::to_value(&request).unwrap(), words);
        assert_eq!(document.unwrap(), request);
        assert_eq!(RefreshRequest::read(request.words()).unwrap(), request);
    }
    // a request and its facets are objects, a member given holds a value,
    // and a word's list one at least: a list where an object stands, a
    // null, or a list of none would say no word, which chooses every one,
    // or no age, which fetches however fresh
    let request = "an object naming `tabs`, `characters` or both";
    let facet = "an object holding `ids` or filter words, {} for every one";
    let null = "null is no value: write one, or leave the word out";
    for (words, says) in [
        (json!([{}]), request),
        (json!([]), request),
        (json!("tabs"), request),
        (json!(null), request),
        (json!({ "tabs": [] }), facet),
        (json!({ "tabs": [["t1"]] }), facet),
        (json!({ "characters": "all" }), facet),
        (json!({ "tabs": null, "characters": {} }), null),
        (json!({ "characters": null, "tabs": {} }), null),
        (json!({ "tabs": { "ids": null } }), null),
        (json!({ "tabs": {}, "older_than": null }), null),
        (json!({ "tabs": {}, "pages": null }), "a boolean"),
        (json!({ "tabs": {}, "never_fetched": null }), "a boolean"),
        (
            json!({ "tabs": { "type": null } }),
            "a string, or a list of strings",
        ),
        (json!({ "tabs": { "type": [] } }), "a list of none"),
    ] {
        let refused = read(words.clone()).expect_err(&words.to_string());
        assert!(refused.contains(says), "{words}: {refused}");
        let document = serde_json::from_value::<RefreshRequest>(words.clone());
        assert_eq!(document.unwrap_err().to_string(), refused, "{words}");
    }
    // a word no request has is the document's own refusal
    assert!(read(json!({ "tabs": { "level": 90 } })).is_err());
    assert!(read(json!({ "stashes": {} })).is_err());
}

/// What a request's accessors say of it: a facet's ids or its filter, an
/// empty filter where no word was given; the age; and the endpoints that
/// take it, the stash's wherever it asks for a tab.
#[test]
fn a_request_says_its_facets_its_age_and_the_endpoints_that_take_it() {
    let request = read(json!({ "tabs": { "ids": ["t1"] }, "characters": {} })).unwrap();
    assert_eq!(
        request.tabs().map(Chosen::ids),
        Some(&["t1".to_string()][..])
    );
    let Some(Chosen::Filter(filter)) = request.characters() else {
        panic!("{request:?}");
    };
    assert!(filter.is_empty());
    assert_eq!((request.pages(), request.age()), (false, None));
    assert_eq!(request.family(), Family::Stashes);

    let request = read(json!({ "characters": { "class": "Witch" }, "older_than": 90 })).unwrap();
    assert!(request.tabs().is_none());
    assert_eq!(request.age(), Some(Age::OlderThan(90)));
    assert_eq!(request.family(), Family::Characters);
    let never = read(json!({ "tabs": {}, "pages": true, "never_fetched": true })).unwrap();
    assert_eq!(
        (never.pages(), never.age()),
        (true, Some(Age::NeverFetched))
    );
}
