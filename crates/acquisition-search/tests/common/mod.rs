//! Fixture stores for the search's boundary tests, built through the
//! store's own ingest (`FactsWriter::record`), never by writing rows.
#![allow(dead_code)]

pub mod generated;

use std::collections::BTreeMap;

use acquisition_search::kept::{self, Kept};
use acquisition_search::places::Asking;
use acquisition_search::show::Shown;
use acquisition_search::{Answer, Corpus, Realm, Request, SearchError};
use acquisition_store::corpus::RealmScope;
use acquisition_store::{Annotations, Endpoint, FactsWriter, Store};
use serde_json::{Value, json};

/// A store that knows its account and nothing else, in memory: the search
/// reads the store and never its file, so a test leaves nothing on disk
/// and opens nothing an earlier run left.
pub fn store() -> FactsWriter {
    knows_its_account(FactsWriter::open_memory().unwrap())
}

/// [`store`] in a facts file under `dir`, for a test whose subject is the
/// file: a second handle, its tables, the store it names. The test holds
/// `dir`, a `tempfile::TempDir`, for its whole body, and the file goes
/// with it.
pub fn store_in(dir: &tempfile::TempDir) -> FactsWriter {
    knows_its_account(FactsWriter::open(&dir.path().join("facts.db")).unwrap())
}

fn knows_its_account(mut s: FactsWriter) -> FactsWriter {
    s.record(
        &Endpoint::Profile,
        &json!({}),
        200,
        &json!({ "uuid": "u-1", "name": "A" }),
        1,
    )
    .unwrap();
    s
}

pub fn tab(id: &str, name: &str) -> Value {
    json!({ "id": id, "name": name, "type": "PremiumStash" })
}

pub fn list_tabs(s: &mut FactsWriter, realm: &str, league: &str, tabs: Value, at: i64) {
    s.record(
        &Endpoint::Stashes {
            realm: realm.into(),
            league: league.into(),
        },
        &json!({ "realm": realm, "league": league }),
        200,
        &json!({ "stashes": tabs }),
        at,
    )
    .unwrap();
}

pub fn fetch_tab(
    s: &mut FactsWriter,
    realm: &str,
    league: &str,
    id: &str,
    name: &str,
    items: Vec<Value>,
    at: i64,
) {
    s.record(
        &Endpoint::Stash {
            realm: realm.into(),
            league: league.into(),
            id: id.into(),
            sub: None,
        },
        &json!({ "realm": realm, "league": league, "id": id }),
        200,
        &json!({ "stash": { "id": id, "name": name, "type": "PremiumStash", "items": items } }),
        at,
    )
    .unwrap();
}

pub fn list_characters(s: &mut FactsWriter, realm: &str, entries: Value, at: i64) {
    s.record(
        &Endpoint::Characters {
            realm: realm.into(),
        },
        &json!({ "realm": realm }),
        200,
        &json!({ "characters": entries }),
        at,
    )
    .unwrap();
}

pub fn fetch_character(s: &mut FactsWriter, realm: &str, character: Value, at: i64) {
    let name = character["name"].as_str().unwrap().to_string();
    s.record(
        &Endpoint::Character {
            realm: realm.into(),
            name: name.clone(),
        },
        &json!({ "realm": realm, "name": name }),
        200,
        &json!({ "character": character }),
        at,
    )
    .unwrap();
}

/// An item body: a header, and whatever else the test adds.
pub fn item(id: &str, name: &str, base: &str, rarity: &str, more: Value) -> Value {
    let mut body = json!({
        "id": id, "name": name, "typeLine": base, "baseType": base,
        "rarity": rarity, "frameTypeId": rarity, "identified": true, "ilvl": 84, "x": 0, "y": 0,
    });
    for (key, value) in more.as_object().unwrap() {
        body[key] = value.clone();
    }
    body
}

/// A track's committed table, read where it lies: a CSV text as rows of
/// fields, a comment line dropped, a quoted field kept whole with its
/// commas, a doubled quote one quote.
pub fn csv(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let mut fields = vec![String::new()];
        let mut quoted = false;
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            match (c, quoted) {
                ('"', true) if chars.peek() == Some(&'"') => {
                    chars.next();
                    fields.last_mut().unwrap().push('"');
                }
                ('"', _) => quoted = !quoted,
                (',', false) => fields.push(String::new()),
                (c, _) => fields.last_mut().unwrap().push(c),
            }
        }
        assert!(!quoted, "a quoted field runs past its line: {line}");
        rows.push(fields);
    }
    rows
}

/// The rows as maps by the header's names.
pub fn table(text: &str) -> Vec<BTreeMap<String, String>> {
    let rows = csv(text);
    let header = &rows[0];
    rows[1..]
        .iter()
        .map(|row| {
            assert_eq!(row.len(), header.len(), "{row:?}");
            header.iter().cloned().zip(row.iter().cloned()).collect()
        })
        .collect()
}

pub fn ask(corpus: &Corpus, text: &str) -> Result<Answer, SearchError> {
    answer(corpus, &request(text))
}

pub fn request(text: &str) -> Request {
    serde_json::from_value(json!({ "query": { "text": text } })).unwrap()
}

/// The crate's answer with every route asked (C115). These tests pin what
/// a count's route returns, and an answer carried every route before it
/// carried only those a next step hangs on: asked so, each assertion
/// means what it meant. The unasked answer is pinned where it is said
/// (`tests/answer.rs`, `c115_…`). Held to the same request read afresh
/// ([`answered`]).
pub fn answer(corpus: &Corpus, request: &Request) -> Result<Answer, SearchError> {
    let mut request = request.clone();
    request.view.routes = true;
    answered(corpus, &request)
}

/// The crate's answer to `request` as it is asked, said at its own time.
/// The one door a test asks the crate's `answer` through: the crate's
/// `clippy.toml` refuses it anywhere else, as it refuses `answer_on`
/// ([`on_workers`]) and `Asked::answer` ([`read_back`]). In a test that
/// holds its asks ([`held_afresh`]) the answer is held whole as JSON to
/// the answer with every value read afresh wherever an item has it
/// (`answer::answer_afresh`), both said at [`WORKERS_NOW`], a refusal
/// held as its JSON; in any other test it is handed back as it came.
#[allow(clippy::disallowed_methods)]
pub fn answered(corpus: &Corpus, request: &Request) -> Result<Answer, SearchError> {
    let once = acquisition_search::answer(corpus, request);
    held_afresh(corpus, request, || {
        said(once.as_ref().map(|a| a.clone().aged(WORKERS_NOW)))
    });
    once
}

/// A route or a continuation read back ([`acquisition_search::answer::Asked`])
/// and answered as the crate answers it, what it said before beside the
/// answer, held where the test holds its asks as [`answered`] holds one,
/// whole as JSON to the answer to its request read afresh: what was
/// before stands outside what is read, so the answer is held with it
/// left out.
#[allow(clippy::disallowed_methods)]
pub fn read_back(
    corpus: &Corpus,
    asked: &acquisition_search::answer::Asked,
) -> Result<Answer, SearchError> {
    let once = asked.answer(corpus);
    held_afresh(corpus, &asked.request, || {
        said(once.as_ref().map(|answer| {
            let mut answer = answer.clone();
            answer.before = None;
            answer.aged(WORKERS_NOW)
        }))
    });
    once
}

/// An answer said as JSON, a refusal as its JSON.
fn said(answered: Result<Answer, &SearchError>) -> Value {
    match answered {
        Ok(answer) => as_json(&answer),
        Err(e) => json!({ "refused": e.to_json() }),
    }
}

/// `found`, an answer to `request` said at [`WORKERS_NOW`] ([`said`]),
/// held equal to the answer read afresh, in a test that holds its asks
/// (`generated::hold_asks`): one over a generated world, which holds them
/// from its fixture on, and the one that holds each world the tests share
/// (`tests/kept.rs`, `each_world_the_tests_share_is_held_whole_once`). A
/// hand-written test's asks over a world of its own are not held, and
/// `found` is not asked for: of the faults planted to measure the check,
/// none was caught by a hand-written test's ask alone
/// (`audits/test-cost-2026-12/reports/search-reference-check.md`).
fn held_afresh(corpus: &Corpus, request: &Request, found: impl FnOnce() -> Value) {
    if !generated::asks_held() {
        return;
    }
    let found = found();
    let fresh = said(
        acquisition_search::answer::answer_afresh(corpus, request, WORKERS_NOW)
            .as_ref()
            .cloned(),
    );
    assert!(
        found == fresh,
        "the answer read once differs from the answer read afresh:\n{found}\n  against\n{fresh}"
    );
}

/// The time an answer compared across counts of workers is aged at.
pub const WORKERS_NOW: i64 = 1_800_000_000;

/// The answer to `request` evaluated on each count of `workers`, every
/// route asked, held whole as JSON to the answer on one worker, the one
/// pass, all aged at [`WORKERS_NOW`]; a refusal is held as its JSON. The
/// one pass's is returned, or what differs and at which count. The one
/// pass is held to the answer read afresh where [`answered`] holds one.
#[allow(clippy::disallowed_methods)]
pub fn on_workers(corpus: &Corpus, request: &Request, workers: &[usize]) -> Result<Value, String> {
    let mut request = request.clone();
    request.view.routes = true;
    let at = |n: usize| -> Value {
        said(
            acquisition_search::answer::answer_on(corpus, &request, n, WORKERS_NOW)
                .as_ref()
                .cloned(),
        )
    };
    let one = at(1);
    held_afresh(corpus, &request, || one.clone());
    for &n in workers {
        let many = at(n);
        if many != one {
            return Err(format!(
                "{n} workers answer otherwise than one:\n{many}\n  against\n{one}"
            ));
        }
    }
    Ok(one)
}

/// An intent file of this test's own, in memory, bound to the store's
/// account: what a corpus is loaded beside where no price is written.
pub fn intent(s: &Store) -> Annotations {
    let uuid = s
        .read_corpus(RealmScope::All, |header, _| Ok(header.account_uuid.clone()))
        .unwrap();
    Annotations::open_memory_for(&uuid).unwrap()
}

/// [`load_with`] beside an empty intent file.
pub fn load(s: &Store, realm: Option<&str>) -> Corpus {
    load_with(s, &intent(s), realm)
}

/// The live corpus of `s` beside `intent`, as `Corpus::load` gives it. It
/// is not held to the reference here: a test whose subject is the load
/// holds what it loads by name ([`held_to_fresh`]).
pub fn load_with(s: &Store, intent: &Annotations, realm: Option<&str>) -> Corpus {
    let realm = realm.map(|r| Realm::parse(r).unwrap());
    Corpus::load(s, intent, realm.as_ref()).unwrap()
}

/// A read an entry point refused — `Corpus::load`, a request's, a
/// holder's — held to the reference's refusal over the same store,
/// intent and scope (`Corpus::derived_fresh`): it refuses too, of the
/// same kind and in the same words, the ways on a request adds aside.
/// Handed back as it came.
pub fn refused_as_fresh(
    e: SearchError,
    s: &Store,
    intent: &Annotations,
    realm: Option<&str>,
    membership: acquisition_search::answer::Membership,
) -> SearchError {
    let realm = realm.map(|r| Realm::parse(r).unwrap());
    let Err(fresh) = Corpus::derived_fresh(s, intent, realm.as_ref(), membership) else {
        panic!("the read refused ({e}) where the reference reads: {e:?}");
    };
    let said = |e: &SearchError| (e.kind(), e.to_json()["error"].clone());
    assert_eq!(
        said(&e),
        said(&fresh),
        "refused otherwise than the reference"
    );
    e
}

/// The last live corpus [`held_to_fresh`] was given for a store's name
/// and a realm, or the one it advanced from it: what the next it is
/// given for them is also made from (`Corpus::advance`). A test's
/// in-memory stores share one name, so one is advanced from another's
/// corpus, which the key each location is carried by must tell apart.
static LAST_LIVE: std::sync::Mutex<BTreeMap<(String, String), Corpus>> =
    std::sync::Mutex::new(BTreeMap::new());

/// The corpus an entry point returned — `Corpus::load`, `load_of`, a
/// request's, an offer's, a holder's — held equal to the reference read
/// fresh over the same store, intent and scope (`Corpus::derived_fresh`,
/// its prices joined from whole pricing snapshots), and handed back as
/// it came, an `Arc` the same `Arc`. An item priced otherwise than the
/// reference prices it fails the test that holds it, naming the first
/// item that differs. Called by name, and by no load of its own accord:
/// by every generated world (`generated::fixture_with_store`, and the
/// generated sequences of `tests/kept.rs`), by the tests whose subject is
/// a load, an advance, a holder or an offer, and once for each world the
/// tests share (`tests/kept.rs`,
/// `each_world_the_tests_share_is_held_whole_once`). Of the faults
/// planted to measure it, each one it alone caught was caught there
/// (`audits/test-cost-2026-12/reports/search-reference-check.md`).
pub fn held_to_fresh<C: std::borrow::Borrow<Corpus>>(
    corpus: C,
    s: &Store,
    intent: &Annotations,
) -> C {
    let held: &Corpus = corpus.borrow();
    let reference = Corpus::derived_fresh(s, intent, Some(&held.realm), held.membership).unwrap();
    // the reference keeps each item as deriving gave it, and the corpus
    // is held to it through what it reads back (the corpus layout's
    // decision 1)
    if let Some(unlike) = reference.unlike(held) {
        panic!("the corpus is not the reference's: {unlike}");
    }
    // and what a phrase is tested against is one reading whether it is
    // read through the handles or off the document a row prints
    for item in held.items() {
        let document = item.document();
        let rows =
            |shown: &mut dyn Iterator<Item = &str>| shown.map(str::to_string).collect::<Vec<_>>();
        assert_eq!(
            rows(&mut item.body().displayed().map(|(_, row)| row)),
            rows(&mut document.displayed().map(|(_, row)| row)),
            "{} is displayed otherwise through its handle than as its document",
            item.id()
        );
    }
    // and a total's row left out of a line before it is asked anything
    // reads nothing of the line asked as if it were not: the answer read
    // afresh is read past the same cut, so this alone holds it
    // (`totals::cut_reads_nothing`), over every line of a corpus held here
    acquisition_search::totals::cut_reads_nothing(held).unwrap_or_else(|e| panic!("{e}"));
    // and the kept form holds every item of it: what is kept of each
    // location's comes back from its block as it was (`kept.rs`)
    let items: Vec<_> = held.items().collect();
    fn location<'a>(item: &acquisition_search::corpus::ItemRef<'a>) -> (&'a str, &'a str, &'a str) {
        let place = item.place();
        (place.realm(), place.kind(), place.id())
    }
    for items in items.chunk_by(|a, b| location(a) == location(b)) {
        let kept: Vec<Kept> = items.iter().map(|held| Kept::of(*held)).collect();
        assert!(
            kept::decode(&kept::encode(&kept)).as_ref() == Some(&kept),
            "the corpus's items do not come back from the bytes kept of them"
        );
    }
    // and its index of ids hands over the reference's own item for every
    // id the reference holds, and none for an id nobody holds: the index
    // is no part of a corpus's equality, being made at its first use
    let by_id = |corpus: &Corpus, which: &str| {
        for (at, id) in reference.ids().enumerate() {
            assert!(
                corpus
                    .held(id)
                    .is_some_and(|item| reference.holds(at, item)),
                "the {which} load does not hand over {id} by its id as the reference holds it"
            );
        }
        assert!(
            corpus.held("no item holds this id").is_none(),
            "the {which} load hands over an item for an id nobody holds"
        );
    };
    by_id(held, "first");
    // and a load after it, which finds what an earlier one kept, is the
    // reference's too; so is one through another handle on the file,
    // where the store is a file. A live second load decodes what it
    // asked of the kept file on three workers, and says it used more
    // than one wherever it asked more than one location; the reopened
    // load is given what every load is
    let live = held.membership == acquisition_search::answer::Membership::Live;
    let again = |s: &Store, which: &str, workers: Option<usize>| {
        let mut split = acquisition_search::corpus::Split::default();
        let realm = Some(&held.realm);
        let again = match workers {
            Some(workers) => {
                Corpus::load_split_with(s, intent, realm, held.membership, workers, &mut split)
            }
            None => Corpus::load_split(s, intent, realm, held.membership, &mut split),
        }
        .unwrap();
        if let Some(unlike) = reference.unlike(&again) {
            panic!("a {which} load is not the reference's ({split:?}): {unlike}");
        }
        by_id(&again, which);
        (split, again)
    };
    let (second, kept) = again(s, "second", live.then_some(3));
    if live {
        assert!(
            second.holdings_asked <= 1 || second.workers > 1,
            "a second live load given three workers decoded on one: {second:?}"
        );
    }
    if s.path() != std::path::Path::new(":memory:") {
        again(&Store::open_read_only(s.path()).unwrap(), "reopened", None);
    }
    // and a live corpus made from the last one this process was given
    // for the store's name and the scope, whatever moved since, is the
    // reference's, and is kept in that one's place; where there was none,
    // the second load, equal to the one given, is kept
    if live {
        let scope = (held.basis.store.clone(), held.realm.as_str().to_string());
        let mut last = LAST_LIVE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(earlier) = last.get(&scope) {
            let advanced = earlier.advance(s, intent).unwrap();
            if let Some(unlike) = reference.unlike(&advanced) {
                panic!("a corpus advanced from the last one is not the reference's: {unlike}");
            }
            by_id(&advanced, "advanced");
            last.insert(scope, advanced);
        } else {
            // the second load: the reference's, and made as the one given
            last.insert(scope, kept);
        }
    }
    // a live load after one that kept is handed no item row by the
    // store, unless a location's digest is not settled: no test here
    // leaves one so but says it (`unsettled`)
    if live && !unsettled(s) {
        assert_eq!(
            (second.rows_read, second.locations_derived),
            (0, 0),
            "a second live load read rows: {second:?}"
        );
    }
    corpus
}

/// Whether a location of the store has no settled digest
/// (`acquisition-store/src/digest.rs`): what a writer older than the
/// digest leaves, and the one state under which a live load derives a
/// location every time.
pub fn unsettled(s: &Store) -> bool {
    s.read_corpus_located(RealmScope::All, |_, holdings, _| {
        Ok(holdings.iter().any(|at| at.items_digest.is_none()))
    })
    .unwrap()
}

/// `show` beside an empty intent file.
pub fn show(s: &Store, id: &str, body: bool) -> Result<Shown, SearchError> {
    acquisition_search::show(s, &intent(s), id, body)
}

pub fn as_json(answer: &Answer) -> Value {
    serde_json::to_value(answer).unwrap()
}

/// A row's sort scalar alone — its value and status — without what the
/// row shows of it, which follows the item's order.
pub fn scalar(sort: &Value) -> Value {
    let mut scalar = sort.clone();
    if let Some(fields) = scalar.as_object_mut() {
        fields.shift_remove("shows");
        fields.shift_remove("left_out");
    }
    scalar
}

/// Whether a weapon's damage adds up (`pseudo.rs`, C101), each of the
/// four a sort's scalar ([`scalar`]): where `pseudo.dps` and its parts
/// `pseudo.pdps`, `pseudo.edps` and `pseudo.cdps` are each a value or
/// lacked, the whole is the parts' sum, a lacked part adding nothing, and
/// lacked where every part is. Compared in the hundred-thousandths the
/// search adds in (`exact.rs`), each value read off the decimal it is
/// printed as, never as floats. A scalar is lacked only where its status
/// says so in the row's own words, [`LACKED`]: a scalar that is no value,
/// not undecided and not lacked — a row missing, read as null — is a
/// fault, never an absent part. `Ok(false)` where one of the four is
/// undecided, which says nothing of the sum; the four, where they
/// disagree or one is none of the three.
pub fn damage_adds_up(whole: &Value, parts: [&Value; 3]) -> Result<bool, String> {
    let fault = || {
        format!(
            "dps {whole}, and its parts pdps {}, edps {}, cdps {}",
            parts[0], parts[1], parts[2]
        )
    };
    // `Some(None)` lacked, `Some(Some(units))` a value, `None` undecided
    let read = |scalar: &Value| -> Result<Option<Option<i128>>, String> {
        match (scalar["value"].as_number(), scalar["status"].as_str()) {
            (_, Some("incomplete")) => Ok(None),
            (Some(value), _) => Ok(Some(Some(units(value)))),
            (None, Some(LACKED)) => Ok(Some(None)),
            _ => Err(fault()),
        }
    };
    let (Some(whole_read), Some(a), Some(b), Some(c)) = (
        read(whole)?,
        read(parts[0])?,
        read(parts[1])?,
        read(parts[2])?,
    ) else {
        return Ok(false);
    };
    let sum = match [a, b, c].into_iter().flatten().collect::<Vec<i128>>() {
        held if held.is_empty() => None,
        held => Some(held.into_iter().sum()),
    };
    match whole_read == sum {
        true => Ok(true),
        false => Err(fault()),
    }
}

/// What a sort's scalar says of a value the item lacks.
pub const LACKED: &str = "no satisfying occurrence";

/// A printed number in hundred-thousandths, read off its decimal: exact
/// for every number the search prints, which has at most five decimals.
fn units(number: &serde_json::Number) -> i128 {
    let text = number.to_string();
    let (sign, digits) = match text.strip_prefix('-') {
        Some(digits) => (-1, digits),
        None => (1, text.as_str()),
    };
    let (whole, decimals) = digits.split_once('.').unwrap_or((digits, ""));
    assert!(
        decimals.len() <= 5
            && !whole.is_empty()
            && (whole.to_owned() + decimals)
                .bytes()
                .all(|b| b.is_ascii_digit()),
        "{text} is no decimal of at most five places"
    );
    let whole: i128 = whole.parse().unwrap();
    let decimals: i128 = format!("{decimals:0<5}").parse().unwrap();
    sign * (whole * 100_000 + decimals)
}

/// A row's one value, where the view orders by it and the query compares
/// none other; a row carrying more than one is a test that must name
/// which.
pub fn sort_value(row: &Value) -> &Value {
    match row["values"].as_array().map(Vec::as_slice) {
        Some([one]) => one,
        other => panic!("a row carrying one value, not {other:?}: {row}"),
    }
}

/// The ids of an answer's rows, sorted.
pub fn ids(answer: &Value) -> Vec<String> {
    let mut ids: Vec<String> = answer["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap().to_string())
        .collect();
    ids.sort();
    ids
}

/// An answer's row ids in the order it lists them.
pub fn in_order(answer: &Value) -> Vec<String> {
    answer["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap().to_string())
        .collect()
}

// ---- the worked example (`answer.rs`) ------------------------------------------------------

pub fn ring(id: &str, rarity: &str, more: Value) -> Value {
    item(id, &format!("Ring {id}"), "Two-Stone Ring", rarity, more)
}

pub fn lines(life: &[i64], res: i64) -> Vec<String> {
    life.iter()
        .map(|n| format!("+{n} to maximum Life"))
        .chain([format!("+{res}% to Fire Resistance")])
        .collect()
}

/// The worked example's seven pc items (`answer.rs`, "The worked
/// example"), two fetched locations and one never fetched: rare rings r1
/// (life 95, res 65), r2 (20 implicit + 75 explicit, 60), r3 (100, 55),
/// r6 (readable 95, implicit array unread, res subtotal 65 incomplete),
/// r7 (no life line, 65); r4 a magic ring (95, 70); r5 rare, life 95, res
/// 65, its base missing from the class table.
pub fn worked() -> FactsWriter {
    worked_from(store())
}

/// [`worked`] in a facts file under `dir` ([`store_in`]).
pub fn worked_in(dir: &tempfile::TempDir) -> FactsWriter {
    worked_from(store_in(dir))
}

fn worked_from(mut s: FactsWriter) -> FactsWriter {
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([tab("t1", "Rings"), tab("t2", "Dump"), tab("t3", "Never")]),
        10,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "Rings",
        vec![
            ring("r1", "Rare", json!({ "explicitMods": lines(&[95], 65) })),
            ring(
                "r2",
                "Rare",
                json!({ "implicitMods": ["+20 to maximum Life"], "explicitMods": lines(&[75], 60) }),
            ),
            ring("r3", "Rare", json!({ "explicitMods": lines(&[100], 55) })),
            ring("r4", "Magic", json!({ "explicitMods": lines(&[95], 70) })),
        ],
        20,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t2",
        "Dump",
        vec![
            item(
                "r5",
                "Ring r5",
                "Mystery Ring",
                "Rare",
                json!({ "explicitMods": lines(&[95], 65) }),
            ),
            // its implicit array is not one: unread
            ring(
                "r6",
                "Rare",
                json!({ "implicitMods": "unreadable", "explicitMods": lines(&[95], 65) }),
            ),
            ring("r7", "Rare", json!({ "explicitMods": lines(&[], 65) })),
        ],
        30,
    );
    s
}

// ---- the order words' world (`answer.rs`, `ORDER_WORDS`) -----------------------------------

/// Pc items, read under membership `all`, for the order words.
///
/// `Rings` (t1), public, fetched at 20: `p1` doom loop and `p2` Doom
/// Loop (two names one in case apart, base Iron Ring) at 2 and 1.5 chaos,
/// `p3` Ash Bane (Coral Ring) at 3/2 chaos, a lot whose amount for one
/// ties 1.5, `p4` apex (Amethyst Ring) at 1 divine, `p8` Fable (Agate
/// Amulet) at 5 alch — the currency table has chaos, then divine, then
/// alch — `p5` Bloom (Ruby Ring) with no price, `p6` Cinder (Gold Ring)
/// at an amount of eleven whole digits, past the numbers the search
/// reads, and `p7` Dusk (Jade Amulet), its note a number: two prices not
/// read. `Maps` (t0), its pages `Page` (s0, fetched at 35, `m1` Map One)
/// and a page with no name (s1, at 36, `m2` Map Two); `maps` (t2), a
/// parent named as `Maps` but for case, its page `A` (s2, at 38, `m3` Map
/// Three), which would stand among `Maps`' pages were a parent compared
/// after its pages; every map of the base map, written small. `gone`,
/// written small (t9), its page `Lost` (g9, at 37, `g1` Lost Thing,
/// Ring): the tab left the list at 50 and came back at 60, so `g1` was
/// removed and its page has no fetch. `Wanderer`, a character of no
/// league, fetched at 40, wears `w1` Ember, whose body names no base.
pub fn orders() -> FactsWriter {
    let mut s = store();
    let tabs = |with_gone: bool| {
        let mut tabs = vec![
            json!({ "id": "t1", "name": "Rings", "type": "PremiumStash", "metadata": { "public": true } }),
            json!({ "id": "t0", "name": "Maps", "type": "MapStash" }),
            json!({ "id": "t2", "name": "maps", "type": "MapStash" }),
        ];
        if with_gone {
            tabs.push(json!({ "id": "t9", "name": "gone", "type": "MapStash" }));
        }
        Value::Array(tabs)
    };
    list_tabs(&mut s, "pc", "Standard", tabs(true), 10);
    let priced = |id: &str, name: &str, base: &str, note: Value| {
        item(id, name, base, "Rare", json!({ "note": note }))
    };
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "Rings",
        vec![
            priced("p1", "doom loop", "Iron Ring", json!("~price 2 chaos")),
            priced("p2", "Doom Loop", "Iron Ring", json!("~price 1.5 chaos")),
            priced("p3", "Ash Bane", "Coral Ring", json!("~price 3/2 chaos")),
            priced("p4", "apex", "Amethyst Ring", json!("~price 1 divine")),
            item("p5", "Bloom", "Ruby Ring", "Rare", json!({})),
            priced(
                "p6",
                "Cinder",
                "Gold Ring",
                json!("~price 12345678901 chaos"),
            ),
            priced("p7", "Dusk", "Jade Amulet", json!(5)),
            priced("p8", "Fable", "Agate Amulet", json!("~price 5 alch")),
        ],
        20,
    );
    let mut stash = |id: &str, sub: Option<&str>, body: Value, at: i64| {
        s.record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: id.into(),
                sub: sub.map(str::to_string),
            },
            &json!({}),
            200,
            &json!({ "stash": body }),
            at,
        )
        .unwrap();
    };
    let map = |id: &str, name: &str| item(id, name, "map", "Normal", json!({}));
    stash(
        "t0",
        None,
        json!({ "id": "t0", "name": "Maps", "type": "MapStash", "items": [],
            "children": [{ "id": "s0", "name": "Page", "type": "MapStash" },
                         { "id": "s1", "name": "", "type": "MapStash" }] }),
        30,
    );
    stash(
        "t0",
        Some("s0"),
        json!({ "id": "s0", "name": "Page", "type": "MapStash", "items": [map("m1", "Map One")] }),
        35,
    );
    stash(
        "t0",
        Some("s1"),
        json!({ "id": "s1", "name": "", "type": "MapStash", "items": [map("m2", "Map Two")] }),
        36,
    );
    // a parent named as another but for case, whose page would stand
    // before the other's pages were its name compared after theirs
    stash(
        "t2",
        None,
        json!({ "id": "t2", "name": "maps", "type": "MapStash", "items": [],
            "children": [{ "id": "s2", "name": "A", "type": "MapStash" }] }),
        32,
    );
    stash(
        "t2",
        Some("s2"),
        json!({ "id": "s2", "name": "A", "type": "MapStash", "items": [map("m3", "Map Three")] }),
        38,
    );
    stash(
        "t9",
        None,
        json!({ "id": "t9", "name": "gone", "type": "MapStash", "items": [],
            "children": [{ "id": "g9", "name": "Lost", "type": "MapStash" }] }),
        31,
    );
    stash(
        "t9",
        Some("g9"),
        json!({ "id": "g9", "name": "Lost", "type": "MapStash",
            "items": [item("g1", "Lost Thing", "Ring", "Rare", json!({}))] }),
        37,
    );
    let mut wanderer = item(
        "w1",
        "Ember",
        "Ring",
        "Rare",
        json!({ "inventoryId": "Ring" }),
    );
    wanderer.as_object_mut().unwrap().shift_remove("baseType");
    list_characters(
        &mut s,
        "pc",
        json!([{ "id": "c1", "name": "Wanderer" }]),
        10,
    );
    fetch_character(
        &mut s,
        "pc",
        json!({ "id": "c1", "name": "Wanderer", "equipment": [wanderer] }),
        40,
    );
    list_tabs(&mut s, "pc", "Standard", tabs(false), 50);
    list_tabs(&mut s, "pc", "Standard", tabs(true), 60);
    s
}

/// `s` under membership `all`, in pc: the live items and the removed.
pub fn all_of(s: &Store) -> Corpus {
    let intent = intent(s);
    held_to_fresh(
        Corpus::load_of(
            s,
            &intent,
            Some(&Realm::parse("pc").unwrap()),
            acquisition_search::answer::Membership::All,
        )
        .unwrap(),
        s,
        &intent,
    )
}

pub const WORKED: &str =
    r##"league=Standard class=Rings rarity=rare "+# to maximum Life">=90 pseudo.total_res>=60"##;

/// The site's stat vocabulary as the owner captured it before 3.30 and the
/// capture the shipped stat table is made from (`search/trade-query/MANIFEST.md`).
pub const STATS_BEFORE_330: &str =
    include_str!("../../../../search/trade-query/data/stats-2026-09-12.json");
pub const STATS_NOW: &str =
    include_str!("../../../../search/trade-query/data/stats-2026-11-17.json");

/// Whether a search's capture was taken before 3.30, so that its lines
/// under a stat 3.30 moved may show the wording before the patch
/// (`stats_moved_at_330`). Every capture before the first sitting after
/// the patch is; that sitting's rounds are y, z and za
/// (`search/pseudo-stats/MANIFEST.md`), no earlier search's name begins
/// with either letter, and the rounds after it go on under z. A capture
/// taken after the patch shows the current wording and is held like any
/// other.
pub fn captured_before_330(search: &str) -> bool {
    !search.starts_with('y') && !search.starts_with('z')
}

/// The stat ids, `<category>.<id>` as a capture spells them, whose site
/// text 3.30 moved: listed in the capture of 2026-09-12 and absent from
/// the stat table's capture, or listed in both with other texts. A stat
/// translates to the text of the stats capture the table is made from and
/// to no earlier text, so a sitting's capture taken before 3.30 shows
/// such a stat's line in a wording no translation gives: the tests that
/// hold those captures to the translation hold the rest.
pub fn stats_moved_at_330() -> std::collections::BTreeSet<String> {
    let texts = |capture: &str| -> BTreeMap<String, Vec<String>> {
        let doc: Value = serde_json::from_str(capture).unwrap();
        let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for group in doc["result"].as_array().unwrap() {
            for entry in group["entries"].as_array().unwrap() {
                out.entry(entry["id"].as_str().unwrap().to_string())
                    .or_default()
                    .push(entry["text"].as_str().unwrap().to_string());
            }
        }
        for t in out.values_mut() {
            t.sort();
        }
        out
    };
    let (before, now) = (texts(STATS_BEFORE_330), texts(STATS_NOW));
    before
        .into_iter()
        .filter(|(id, t)| now.get(id) != Some(t))
        .map(|(id, _)| id)
        .collect()
}

/// The request the places document (`places.rs`) gives a place of a
/// league's stash tabs, by its id, as JSON.
pub fn place_request(s: &Store, realm: &str, league: &str, id: &str) -> Value {
    let places = places(s, Listed::Tabs, realm, league, &Asking::default(), 0).unwrap();
    let place = places
        .every()
        .into_iter()
        .find(|p| p.id() == id)
        .unwrap_or_else(|| panic!("no place {id} in {realm} {league}"));
    serde_json::to_value(&place.request).unwrap()
}

/// A league's places held ([`acquisition_search::places::HeldPlaces`]),
/// its tabs and its characters, read at `now` over a holder of its own
/// and an empty intent file, and the corpus it was read beside: the
/// holder's.
pub fn held_places(
    s: &Store,
    realm: &str,
    league: &str,
    now: i64,
) -> (
    acquisition_search::places::HeldPlaces,
    std::sync::Arc<Corpus>,
) {
    use acquisition_search::places::{HeldPlaces, Reading};
    let intent = intent(s);
    let holder = acquisition_search::Holder::new();
    let at = Reading {
        store: s,
        intent: &intent,
        holder: &holder,
    };
    let held = HeldPlaces::read(at, realm, league, now).unwrap();
    let corpus = held_to_fresh(
        holder.corpus(&request_in(realm), s, &intent).unwrap(),
        s,
        &intent,
    );
    (held, corpus)
}

/// The live items of `realm`, asked nothing: what a holder holds a
/// realm's corpus for.
pub fn request_in(realm: &str) -> Request {
    Request {
        scope: acquisition_search::answer::Scope {
            realm: Some(Realm::parse(realm).unwrap()),
            ..acquisition_search::answer::Scope::default()
        },
        ..Request::default()
    }
}

/// Which places a places document lists.
#[derive(Clone, Copy)]
pub enum Listed {
    Tabs,
    Characters,
}

/// A league's places document (`places.rs`) asked `asking`, over a
/// holder of its own and an empty intent file.
pub fn places(
    s: &Store,
    listed: Listed,
    realm: &str,
    league: &str,
    asking: &Asking,
    now: i64,
) -> Result<acquisition_search::places::Places, SearchError> {
    use acquisition_search::places::{Places, Reading};
    let intent = intent(s);
    let holder = acquisition_search::Holder::new();
    let at = Reading {
        store: s,
        intent: &intent,
        holder: &holder,
    };
    match listed {
        Listed::Tabs => Places::tabs(at, realm, league, asking, now),
        Listed::Characters => Places::characters(at, realm, league, asking, now),
    }
}
