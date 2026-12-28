//! The seeded world on disk, opened as the desktop program opens an
//! account: both files through the store's read-only doors.

use acquisition_store::index::account_path;
use acquisition_store::{Annotations, Endpoint, Store};
use acquisition_window::document::{Body, Drawn, Row};
use acquisition_window::{Ask, Document, State, Window};

#[path = "../../acquisition-client/tests/harness/seeded.rs"]
pub mod seeded;

/// The time every ask of a test is made at.
pub const NOW: i64 = 1_800_000_000;

/// The sentence every ask of a test is given for a store that lists no
/// league of the account's items: the program's words, which the window
/// says as given.
pub const NO_LEAGUE_HELD: &str = "No league <b>held</b> for this account: fill it first.";

pub struct World {
    _dir: tempfile::TempDir,
    /// The account's facts file, for a test that moves the store.
    pub facts: std::path::PathBuf,
    pub store: Store,
    pub intent: Annotations,
    pub window: Window,
}

/// The item lying in the map tab `m1` itself, beside its page's.
pub const OWN_ITEM: &str = "i-own";

/// Alice's account of the owner's world, written an hour before
/// [`NOW`], with one item more: [`OWN_ITEM`], so that a tab's own rows
/// stand beside its pages' in every list.
pub fn world() -> World {
    world_with(Vec::new())
}

/// [`world`], with `more` written after its own responses: a stash's
/// later response is the one it holds.
pub fn world_with(more: Vec<seeded::Response>) -> World {
    let dir = tempfile::tempdir().unwrap();
    let mut owner = seeded::Seeded::owner();
    owner.accounts[0].responses.push(seeded::Response {
        endpoint: Endpoint::Stash {
            realm: seeded::PC.into(),
            league: seeded::STANDARD.into(),
            id: "m1".into(),
            sub: None,
        },
        body: serde_json::json!({ "stash": { "id": "m1", "name": "Maps", "type": "MapStash",
            "items": [seeded::orb(OWN_ITEM, None)],
            "children": [{ "id": "s1", "name": "1", "type": "MapStash", "metadata": { "items": 1 } }] } }),
        age: 0,
    });
    owner.accounts[0].responses.extend(more);
    let mock = owner.write(dir.path(), NOW - 3600);
    let facts = account_path(&mock, seeded::ALICE);
    World {
        store: Store::open_read_only(&facts).unwrap(),
        facts,
        intent: Annotations::open_read_only_for(&mock, seeded::ALICE_UUID).unwrap(),
        window: Window::new(),
        _dir: dir,
    }
}

/// An account that has logged in and done nothing else, as a login
/// leaves it: its facts holding its profile alone, and its intent file
/// made and holding nothing; opened as [`world`]'s are.
pub fn logged_in_alone() -> World {
    alone_with(Vec::new())
}

/// An account whose one fetch after its login was a character listing
/// that found none: the store holds a fetch and no league of its items.
pub fn no_character_found() -> World {
    alone_with(vec![seeded::Response {
        endpoint: Endpoint::Characters {
            realm: seeded::PC.into(),
        },
        body: serde_json::json!({ "characters": [] }),
        age: 0,
    }])
}

/// Alice's PoE2 character and what it wears: the world `poe2.world` says,
/// her intent file made and holding nothing.
pub fn poe2() -> World {
    alone_with(seeded::Seeded::read("poe2").accounts.remove(0).responses)
}

/// Alice alone, her facts her profile and `responses`, her intent file
/// made and holding nothing.
pub fn alone_with(responses: Vec<seeded::Response>) -> World {
    let dir = tempfile::tempdir().unwrap();
    let mut alone = seeded::Seeded::owner()
        .alone(seeded::ALICE)
        .without_intent()
        .without_saved();
    alone.accounts[0].responses = responses;
    let mock = alone.write(dir.path(), NOW - 3600);
    drop(Annotations::open_for(&mock, seeded::ALICE_UUID).unwrap());
    let facts = account_path(&mock, seeded::ALICE);
    World {
        store: Store::open_read_only(&facts).unwrap(),
        facts,
        intent: Annotations::open_read_only_for(&mock, seeded::ALICE_UUID).unwrap(),
        window: Window::new(),
        _dir: dir,
    }
}

impl World {
    /// The document that answers `ask`, a page's JSON.
    pub fn ask(&mut self, ask: &str) -> Document {
        let ask: Ask = serde_json::from_str(ask).unwrap_or_else(|e| panic!("{ask}: {e}"));
        self.window
            .ask(&self.store, &self.intent, &ask, NOW, NO_LEAGUE_HELD)
            .unwrap()
    }

    /// The document after `acts`, a JSON list, on `address`, with every
    /// row of the list wanted. Each act on a search is made on the search
    /// `address` shows, as a page that drew it makes it ([`on_shown`]),
    /// and is written here bare.
    pub fn after(&mut self, address: &str, acts: &str) -> Document {
        let acts = serde_json::from_str::<serde_json::Value>(acts).unwrap();
        let ask = serde_json::json!({
            "address": address,
            "acts": on_shown(address, &acts),
            "rows": { "at": { "row": 0 }, "count": 500 },
        });
        self.ask(&ask.to_string())
    }
}

/// The acts of the window's own, which name no search they are made on.
const OWN: [&str; 6] = [
    "league",
    "add_search",
    "more_like",
    "show_search",
    "name_search",
    "close_search",
];

/// `acts`, a JSON list, as a page that drew the document at `address`
/// sends them: each act on a search made on the search the address
/// shows (`Act::On`), each of the window's own as it is.
pub fn on_shown(address: &str, acts: &serde_json::Value) -> serde_json::Value {
    let shown = State::read(address).shown().to_string();
    let acts = acts.as_array().expect("a list of acts");
    acts.iter()
        .map(|act| {
            let own = match act {
                serde_json::Value::String(name) => OWN.contains(&name.as_str()),
                serde_json::Value::Object(one) => {
                    one.keys().all(|name| OWN.contains(&name.as_str()))
                }
                _ => false,
            };
            match own {
                true => act.clone(),
                false => serde_json::json!({ "on": { "search": shown, "act": act } }),
            }
        })
        .collect()
}

/// The address of a window standing in Alice's pc Standard, as the
/// window writes it: one search, as the window opens.
pub fn standard() -> String {
    r#"{"league":{"realm":"pc","name":"Standard"},"shown":1,"made":1,"searches":[{"key":1,"name":"Search 1"}]}"#
        .to_string()
}

pub fn state(document: &Document) -> State {
    State::read(&document.address)
}

pub fn drawn(document: &Document) -> &Drawn {
    match &document.body {
        Body::Drawn(drawn) => drawn,
        other => panic!("no list is drawn: {other:?}"),
    }
}

/// The list as text, a row a line: a head `+` or `-` (open or closed)
/// with its place and count, an item its id, each indented by its depth.
pub fn list(document: &Document) -> String {
    drawn(document)
        .list
        .drawn
        .iter()
        .map(|row| match row {
            Row::Head {
                depth,
                place,
                count,
                open,
                ..
            } => format!(
                "{}{} {place} [{count}]\n",
                "  ".repeat(*depth),
                match open {
                    Some(true) => "-",
                    Some(false) => "+",
                    None => "=",
                }
            ),
            Row::Item { depth, id, .. } => format!("{}{id}\n", "  ".repeat(*depth)),
        })
        .collect()
}

#[test]
fn the_world_holds_an_item_in_a_tab_itself_beside_its_pages() {
    use acquisition_search::answer::{QueryInput, Request, Scope};
    use acquisition_search::corpus::{Holder, Realm};
    let world = world();
    let lying = |id: &str| {
        let request = Request {
            scope: Scope {
                realm: Some(Realm::One(seeded::PC.to_string())),
                ..Scope::default()
            },
            query: QueryInput {
                text: Some(format!("id:\"{id}\"")),
                ..QueryInput::default()
            },
            ..Request::default()
        };
        let corpus = Holder::new()
            .corpus(&request, &world.store, &world.intent)
            .unwrap();
        let answer = acquisition_search::answer(&corpus, &request).unwrap();
        let place = &answer.rows[0].place;
        (
            place.id.clone(),
            place.parent.as_ref().map(|p| p.id.clone()),
        )
    };
    assert_eq!(lying(OWN_ITEM), ("m1".to_string(), None));
    assert_eq!(lying("i-map"), ("s1".to_string(), Some("m1".to_string())));
}
