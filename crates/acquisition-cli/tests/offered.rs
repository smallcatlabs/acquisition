//! C238 (a next step has one home): what each answer names as its next
//! step, over the CLI's own door. A sendable request is in the document's
//! `offers`, or a receipt's `undo` or `clear`; a person's act is its
//! `next`; a step with a value left to choose is words, listed here in
//! [`HOLES`]. The text prints no other command. What an offer is made of is
//! the verbs crate's (`onward.rs`); which rows each answer has is this
//! table's.

use crate::harness;

use std::path::Path;

use acquisition_protocol::realm::{Family, Realm};
use acquisition_search::answer::Shell;
use acquisition_store::index::{Index, account_path};
use acquisition_store::{Endpoint, FactsWriter};
use harness::seeded::{ALICE, ALICE_UUID, EARLY, Seeded};
use harness::{offline_acq, scratch, sole_json};
use serde_json::{Value, json};

/// The commands an answer prints that no document offers, each with a
/// value left open to its reader: how it opens, and how it ends.
const HOLES: [(&str, &str); 7] = [
    ("acq price show ", " <target>"),
    ("acq price show ", " item/<id>"),
    ("acq price set ", " <tag>"),
    ("acq policy set ", " --account 'Alice#1234'"),
    ("acq search --saved ", " ID"),
    ("acq saved show ", " ID"),
    ("acq shop render ", " --page N"),
];

/// One answer: its arguments, those of its `--json` twin where the text's
/// default is another document, the lines its document must offer, `undo`
/// and `clear` among them, and the command its `next` names.
struct Row {
    args: &'static [&'static str],
    twin: Option<&'static [&'static str]>,
    offers: &'static [&'static str],
    next: Option<&'static str>,
}

const fn row(args: &'static [&'static str], offers: &'static [&'static str]) -> Row {
    Row {
        args,
        twin: None,
        offers,
        next: None,
    }
}

/// The document's requests as lines: each offer's, its `undo`'s and its
/// `clear`'s, the words beside each line checked to be that line's. A
/// search is the object `acq search --request` reads, and stands as
/// `search `, its query.
fn offered(document: &Value) -> Vec<String> {
    let receipts = ["undo", "clear"].iter().filter_map(|key| document.get(key));
    document["offers"]
        .as_array()
        .into_iter()
        .flatten()
        .chain(receipts)
        .map(|offer| match offer["request"]["query"]["text"].as_str() {
            Some(query) => format!("search {query}"),
            None => harness::offered_line(offer).replace(" --json", ""),
        })
        .collect()
}

/// Every `acq …` command a text prints between backticks, and the apply a
/// plan's last line prints bare.
fn printed(text: &str) -> Vec<String> {
    let ticked = text.split('`').skip(1).step_by(2).map(str::to_string);
    let bare = text
        .lines()
        .filter_map(|line| line.strip_prefix("next: "))
        .filter(|line| line.starts_with("acq "))
        .map(str::to_string);
    ticked
        .filter(|command| command.starts_with("acq "))
        .chain(bare)
        .collect()
}

fn holds(world: &Path, rows: &[Row]) {
    for row in rows {
        held(world, world, row);
    }
}

/// One row, its text answered over `texts` and its document over `world`,
/// each offer sent back there; the document.
fn held(texts: &Path, world: &Path, row: &Row) -> Value {
    let out = offline_acq(texts, row.args);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(out.status.success(), "{:?}: {out:?}", row.args);
    let args = [row.twin.unwrap_or(row.args), &["--json"]].concat();
    let document = sole_json(&offline_acq(world, &args));
    let lines = offered(&document);
    // PowerShell reads a bare `1d` as a number, so it is quoted there
    let day = Shell::detected(cfg!(windows), false).quoted("1d");
    let spelled = |line: &&str| line.replace(" 1d ", &format!(" {day} "));
    let offers: Vec<String> = row.offers.iter().map(spelled).collect();
    assert_eq!(lines, offers, "{:?}: {document}", row.args);
    let next = document["next"].as_str();
    assert_eq!(
        next.map(|next| row.next.is_some_and(|act| next.contains(act))),
        row.next.map(|_| true),
        "{:?}: {next:?}",
        row.args
    );
    for command in printed(&text) {
        let search = command.starts_with("acq search --account")
            && lines
                .iter()
                .filter_map(|line| line.strip_prefix("search "))
                .any(|query| command.contains(query));
        let hole = HOLES
            .iter()
            .any(|(opens, ends)| command.starts_with(opens.trim_end()) && command.ends_with(ends));
        assert!(
            search
                || hole
                || lines.contains(&command)
                || row.next.is_some_and(|act| act == command),
            "{:?} prints `{command}`, which its document does not offer: {lines:?}",
            row.args
        );
    }
    for offer in document["offers"].as_array().into_iter().flatten() {
        sends(world, offer);
    }
    document
}

/// Whether the command `argv` spells needs a daemon: its verb, the
/// account and its value stepped over, and not a plan, which is compiled
/// from the store.
fn needs_a_daemon(argv: &[&str]) -> bool {
    let words = match argv {
        ["--account", _, rest @ ..] => rest,
        words => words,
    };
    match words {
        ["refresh", rest @ ..] => !rest.contains(&"--plan"),
        ["leagues", rest @ ..] => !rest.contains(&"--stored"),
        [verb, ..] => ["stashes", "characters", "submit", "status", "result"].contains(verb),
        [] => false,
    }
}

/// Every count of rows left out of `document`, at any depth.
fn left_out(document: &Value) -> u64 {
    match document {
        Value::Object(map) => map
            .iter()
            .map(|(key, value)| match key.as_str() {
                "left_out" => value.as_u64().unwrap_or(0),
                _ => left_out(value),
            })
            .sum(),
        Value::Array(rows) => rows.iter().map(left_out).sum(),
        _ => 0,
    }
}

/// Whether the command `argv` spells is one its realm refuses: a fetch of
/// stash tabs in a realm GGG serves none for. With no daemon to refuse it,
/// [`sends`] would not see it.
fn refused_by_its_realm(argv: &[&str]) -> bool {
    let fetches_tabs = match argv {
        words if words.contains(&"refresh") => words.contains(&"tabs"),
        words => words.contains(&"stashes") || words.contains(&"stash"),
    };
    let realm = argv
        .iter()
        .position(|word| *word == "--realm")
        .and_then(|at| Realm::parse(argv.get(at + 1)?));
    fetches_tabs && realm.is_some_and(|realm| !Family::Stashes.accepts(realm))
}

/// An offer sent back as it stands: answered, with no row left out where
/// it asks for every one; or, for one that needs a daemon, refused only
/// because none may start here, and one its realm takes.
fn sends(world: &Path, offer: &Value) {
    if offer["request"].is_object() {
        let file = world.join("offer.json");
        std::fs::write(&file, offer["request"].to_string()).unwrap();
        let file = file.to_str().unwrap();
        let out = offline_acq(world, &["--json", "search", "--request", file]);
        assert!(out.status.success(), "{offer}: {out:?}");
        return;
    }
    let argv: Vec<&str> = offer["argv"]
        .as_array()
        .unwrap()
        .iter()
        .map(|word| word.as_str().unwrap())
        .collect();
    assert!(!refused_by_its_realm(&argv), "{offer}");
    let out = offline_acq(world, &argv[1..]);
    if needs_a_daemon(&argv[1..]) {
        let words = String::from_utf8_lossy(&out.stderr);
        assert!(
            !out.status.success() && words.contains("ACQ_NO_SPAWN"),
            "{offer}: {out:?}"
        );
        return;
    }
    assert!(out.status.success(), "{offer}: {out:?}");
    if argv.contains(&"--expand") {
        let every = sole_json(&offline_acq(world, &[&argv[1..], &["--json"]].concat()));
        assert_eq!(left_out(&every), 0, "{offer}: {every}");
    }
}

/// The home world with, beside it, the league Wide of twelve unique tabs
/// never fetched and twelve quad tabs of an item each, eleven
/// more leagues and twelve characters, so every list is cut.
fn wide(world: &Path) {
    let mock = Seeded::home().write(world, EARLY);
    let mut store = FactsWriter::open(&account_path(&mock, ALICE)).unwrap();
    let mut listed = |league: &str, tabs: Vec<Value>| {
        store
            .record(
                &Endpoint::Stashes {
                    realm: "pc".into(),
                    league: league.into(),
                },
                &json!({ "league": league }),
                200,
                &json!({ "stashes": tabs }),
                40,
            )
            .unwrap();
    };
    let tab = |id: String, kind: &str| json!({ "id": id, "name": id, "type": kind });
    listed(
        "Wide",
        (0..12)
            .map(|n| tab(format!("u{n:02}"), "UniqueStash"))
            .chain((0..12).map(|n| tab(format!("q{n:02}"), "QuadStash")))
            .collect(),
    );
    for n in 0..11 {
        listed(&format!("L{n:02}"), vec![tab(format!("l{n}"), "QuadStash")]);
    }
    for n in 0..12 {
        let id = format!("q{n:02}");
        let item = json!({ "id": format!("i{n:02}"), "name": "", "typeLine": "Chaos Orb",
                           "baseType": "Chaos Orb", "x": 0, "y": 0, "stackSize": 1 });
        let body =
            json!({ "stash": { "id": id, "name": id, "type": "QuadStash", "items": [item] } });
        let params = json!({ "league": "Wide" });
        let endpoint = Endpoint::Stash {
            realm: "pc".into(),
            league: "Wide".into(),
            id,
            sub: None,
        };
        store.record(&endpoint, &params, 200, &body, 40).unwrap();
    }
    let leagues: Vec<Value> = std::iter::once("Standard".to_string())
        .chain((0..11).map(|n| format!("L{n:02}")))
        .map(|id| json!({ "id": id, "realm": "pc" }))
        .collect();
    let body = json!({ "leagues": leagues });
    store
        .record(&Endpoint::Leagues, &json!({}), 200, &body, 40)
        .unwrap();
    let characters: Vec<Value> = (0..12)
        .map(|n| json!({ "id": format!("w{n:02}"), "name": format!("W{n:02}"), "league": "Wide" }))
        .collect();
    store
        .record(
            &Endpoint::Characters { realm: "pc".into() },
            &json!({ "realm": "pc" }),
            200,
            &json!({ "characters": characters }),
            40,
        )
        .unwrap();
}

#[test]
fn c238_every_step_an_answer_names_is_in_its_document_and_each_offer_runs() {
    let cut = scratch("offered-wide");
    wide(&cut.0);
    holds(
        &cut.0,
        &[
            row(
                &["tabs", "--league", "Wide"],
                &[
                    "acq --account 'Alice#1234' tabs --league=Wide --expand",
                    "acq store characters --account 'Alice#1234' --realm pc --league Wide",
                    "search league=Wide",
                ],
            ),
            row(
                &[
                    "tabs",
                    "--league",
                    "Wide",
                    "--type",
                    "UniqueStash",
                    "--never-fetched",
                ],
                &[
                    "acq --account 'Alice#1234' tabs --type=UniqueStash --never-fetched --league=Wide --expand",
                    "acq store characters --account 'Alice#1234' --realm pc --league Wide",
                ],
            ),
            // the league whole's plan: applied, then the pages it leaves out,
            // which only a request of tabs takes
            row(
                &[
                    "refresh",
                    "--older-than",
                    "6h",
                    "--plan",
                    "--league",
                    "Standard",
                ],
                &[
                    "acq refresh --older-than 6h --account 'Alice#1234' --realm pc --league Standard",
                    "acq refresh tabs --pages --older-than 6h --account 'Alice#1234' --realm pc --league Standard",
                ],
            ),
            // a refresh request's plan: the same request applied, its place
            // and its budget named
            row(
                &[
                    "refresh",
                    "tabs",
                    "--type",
                    "UniqueStash",
                    "--not-name",
                    "u0",
                    "--max-requests",
                    "2",
                    "--plan",
                    "--league",
                    "Wide",
                ],
                &[
                    "acq refresh tabs --type UniqueStash --not-name u0 --max-requests 2 --account 'Alice#1234' --realm pc --league Wide",
                ],
            ),
            row(
                &["tabs", "--league", "Nowhere"],
                &[
                    "acq stashes --account 'Alice#1234' --realm pc --league Nowhere",
                    "acq refresh tabs --account 'Alice#1234' --realm pc --league Nowhere",
                    "acq --account 'Alice#1234' tabs --league=Nowhere --expand",
                ],
            ),
            row(
                &["store", "characters", "--league", "Wide"],
                &["acq --account 'Alice#1234' store characters --league=Wide --expand"],
            ),
            row(
                &["store", "characters", "--league", "Nowhere"],
                &["acq characters --account 'Alice#1234'"],
            ),
            Row {
                twin: Some(&[
                    "store",
                    "events",
                    "--hours",
                    "900000",
                    "--limit",
                    "50",
                    "--summary",
                ]),
                ..row(
                    &["store", "events", "--hours", "900000", "--limit", "50"],
                    &[
                        "acq store events --account 'Alice#1234' --hours 900000 --limit 50 --summary --expand",
                    ],
                )
            },
            row(
                &["policy"],
                &["acq --account 'Alice#1234' policy show --expand"],
            ),
            row(
                &["leagues", "--stored"],
                &["acq --account 'Alice#1234' leagues --stored --expand"],
            ),
            Row {
                next: Some("acq auth"),
                ..row(&["jobs"], &[])
            },
            row(
                &["price", "status", "--league", "Standard"],
                &[
                    "acq --account 'Alice#1234' price status --league=Standard --expand",
                    "acq price list --account 'Alice#1234' --realm pc --league Standard --relation conflict --expand",
                ],
            ),
            row(
                &["price", "status", "--league", "Settlers"],
                &[
                    "acq --account 'Alice#1234' price status --league=Settlers --expand",
                    "acq refresh --plan --account 'Alice#1234' --realm pc --league Settlers",
                ],
            ),
            row(
                &[
                    "price",
                    "list",
                    "--league",
                    "Standard",
                    "--effective",
                    "none",
                    "--limit",
                    "1",
                ],
                &[
                    "acq --account 'Alice#1234' price list --league=Standard --effective=none --limit=1 --expand",
                ],
            ),
            row(
                &["price", "list", "--league", "L01"],
                &["acq price status --account 'Alice#1234' --realm pc --league L01"],
            ),
            row(
                &["price", "show", "tab/pc/c1", "--limit", "1"],
                &[
                    "acq --account 'Alice#1234' price show --limit=1 --expand tab/pc/c1",
                    "acq price list --account 'Alice#1234' --realm pc --league Standard --in tab/pc/c1 --expand",
                ],
            ),
            row(
                &["price", "show", "item/i-plain"],
                &[
                    "acq price list --account 'Alice#1234' --realm pc --league Standard --in tab/pc/c1",
                ],
            ),
            row(
                &["shop", "render", "--league", "Standard"],
                &[
                    "acq refresh --older-than 1d --plan --account 'Alice#1234' --realm pc --league Standard",
                    "acq --account 'Alice#1234' shop render --league=Standard --expand",
                ],
            ),
            row(
                &["shop", "render", "--league", "L01"],
                &[
                    "acq price status --account 'Alice#1234' --realm pc --league L01",
                    "acq --account 'Alice#1234' shop render --league=L01 --expand",
                ],
            ),
            // a plan cut to a budget is applied under it
            row(
                &[
                    "refresh",
                    "--plan",
                    "--league",
                    "Standard",
                    "--max-requests",
                    "3",
                ],
                &[
                    "acq refresh --max-requests 3 --account 'Alice#1234' --realm pc --league Standard",
                    "acq refresh tabs --pages --max-requests 3 --account 'Alice#1234' --realm pc --league Standard",
                ],
            ),
        ],
    );

    // the whole of a list keeps both its filters
    let cut_twice = [
        "tabs",
        "--league",
        "Wide",
        "--type",
        "UniqueStash",
        "--never-fetched",
        "--json",
    ];
    let offer = &sole_json(&offline_acq(&cut.0, &cut_twice))["offers"][0];
    let whole = harness::run_argv(&cut.0, offer, &[]);
    let ids: std::collections::BTreeSet<&str> = whole["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect();
    let unique: Vec<String> = (0..12).map(|n| format!("u{n:02}")).collect();
    assert!(ids.iter().eq(unique.iter()), "{offer}: {whole}");

    // the plan's command compiles again, and says so; the plan's document,
    // its offers among it, reads back as a file, whose apply is that plan
    let says = |document: &Value| document["offers"][0]["says"].as_str().unwrap().to_string();
    let compiled = offline_acq(
        &cut.0,
        &["refresh", "--plan", "--league", "Standard", "--json"],
    );
    let document = sole_json(&compiled);
    assert!(says(&document).contains("compiled again"), "{document}");
    let file = cut.0.join("plan.json");
    std::fs::write(&file, &compiled.stdout).unwrap();
    let read = format!("--plan={}", file.display());
    let reread = sole_json(&offline_acq(&cut.0, &["refresh", &read, "--json"]));
    assert_eq!(says(&reread), "this plan, applied", "{reread}");

    // the owner's world, its league list never fetched, an item in it
    // priced where the site cannot see it
    let owned = scratch("offered-owner");
    Seeded::owner()
        .alone(ALICE)
        .without_league_list()
        .write(&owned.0, harness::now());
    holds(
        &owned.0,
        &[
            row(
                &["store", "status"],
                &["acq leagues --account 'Alice#1234'"],
            ),
            row(
                &["leagues", "--stored"],
                &["acq leagues --account 'Alice#1234'"],
            ),
            row(
                &["price", "status", "--realm", "pc", "--league", "Standard"],
                &[
                    "acq price list --account 'Alice#1234' --realm pc --league Standard --game-text residue",
                    "acq price list --account 'Alice#1234' --realm pc --league Standard --relation conflict --expand",
                ],
            ),
            row(
                &["shop", "render", "--realm", "pc", "--league", "Hardcore"],
                &[
                    "acq price list --account 'Alice#1234' --realm pc --league Hardcore --effective game",
                ],
            ),
            row(&["saved"], &[]),
            row(
                &["saved", "show", "5eed5eed5eed"],
                &[
                    "acq search --saved 5eed5eed5eed",
                    "acq saved clear 5eed5eed5eed --if-revision 1",
                ],
            ),
            row(&["daemon", "status"], &[]),
            Row {
                next: Some("acq auth"),
                ..row(&["auth", "status"], &[])
            },
            row(&["version"], &["acq daemon status"]),
        ],
    );

    // a write, its text and its document each over a world of its own
    for row in [
        row(
            &["price", "set", "item/i-plain", "exact", "4", "chaos"],
            &[
                "acq price show item/i-plain --account 'Alice#1234'",
                "acq price set --account 'Alice#1234' item/i-plain exact 3 chaos --if-revision 2",
                "acq price clear --account 'Alice#1234' item/i-plain --if-revision 2",
            ],
        ),
        // a target the facts do not hold live has nothing to show: one
        // never fetched, and one since removed
        row(
            &["price", "set", "item/i-gone", "exact", "4", "chaos"],
            &["acq price clear --account 'Alice#1234' item/i-gone --if-revision 1"],
        ),
        row(
            &["price", "set", "item/missing", "exact", "4", "chaos"],
            &["acq price clear --account 'Alice#1234' item/missing --if-revision 1"],
        ),
        row(
            &["price", "clear", "item/i-plain"],
            &["acq price set --account 'Alice#1234' item/i-plain exact 3 chaos --if-revision 0"],
        ),
        row(
            &[
                "policy",
                "set",
                "{\"version\":3,\"realms\":{\"pc\":{\"leagues\":{\"Mirage\":{\"tabs\":\"all\",\"max_age_seconds\":3600}}},\"poe2\":{\"leagues\":{\"Standrad\":{\"characters\":\"all\",\"max_age_seconds\":3600}}}}}",
            ],
            &[
                "acq leagues --account 'Alice#1234'",
                "acq characters --account 'Alice#1234' --realm poe2",
                "acq policy set --account 'Alice#1234' --replace --if-revision 2 '{\"version\":3,\"realms\":{\"pc\":{\"leagues\":{\"Standard\":{\"tabs\":\"all\",\"characters\":\"all\",\"max_age_seconds\":86400},\"Settlers\":{\"tabs\":\"all\",\"max_age_seconds\":86400}}}}}'",
            ],
        ),
        row(
            &[
                "policy",
                "keep",
                "--realm",
                "poe2",
                "--league",
                "Standard",
                "--if-revision",
                "1",
            ],
            &[
                "acq policy set --account 'Alice#1234' --replace --if-revision 2 '{\"version\":3,\"realms\":{\"pc\":{\"leagues\":{\"Standard\":{\"tabs\":\"all\",\"characters\":\"all\",\"max_age_seconds\":86400},\"Settlers\":{\"tabs\":\"all\",\"max_age_seconds\":86400}}}}}'",
            ],
        ),
        // a league named already stands, narrower than all of it
        row(
            &["policy", "keep", "--realm", "pc", "--league", "Settlers"],
            &[],
        ),
        row(
            &["saved", "set", "--id", "5eed5eed5eed", "--name", "Rings"],
            &[
                "acq search --saved 5eed5eed5eed",
                "acq saved set --id 5eed5eed5eed --if-revision 2 --name 'Life rings' --realm pc --membership live 'line(template:life arg1>=90)'",
            ],
        ),
        row(
            &["saved", "clear", "5eed5eed5eed"],
            &[
                "acq saved set --id 5eed5eed5eed --if-revision 0 --name 'Life rings' --realm pc --membership live 'line(template:life arg1>=90)'",
            ],
        ),
    ] {
        let world = |name: &str| {
            let world = scratch(name);
            Seeded::owner()
                .alone(ALICE)
                .without_league_list()
                .write(&world.0, harness::now());
            world
        };
        let (texts, json) = (world("offered-text"), world("offered-json"));
        let document = held(&texts.0, &json.0, &row);
        // an item since removed is still in the facts: only its show goes
        if row.args.contains(&"item/i-gone") {
            assert_eq!(document["in_facts"], true, "{document}");
        }
        // the receipt's two ways each take the write as it left the row
        for (key, over) in [("undo", &texts), ("clear", &json)] {
            if let Some(offer) = document.get(key) {
                sends(&over.0, offer);
            }
        }
    }

    // a policy this build cannot read is in no refresh's way
    let unread = scratch("offered-unread");
    let mock = Seeded::owner().alone(ALICE).write(&unread.0, EARLY);
    rusqlite::Connection::open(acquisition_store::annotations_path(&mock, ALICE_UUID))
        .unwrap()
        .execute(
            "UPDATE annotations SET value = '{\"version\":99}' WHERE kind = 'sync-policy'",
            [],
        )
        .unwrap();
    holds(
        &unread.0,
        &[row(
            &["price", "status", "--realm", "pc", "--league", "Settlers"],
            &["acq refresh --plan --account 'Alice#1234' --realm pc --league Settlers"],
        )],
    );

    // eleven accounts known, and none
    let many = scratch("offered-many");
    let mock = many.0.join("mock");
    std::fs::create_dir_all(&mock).unwrap();
    let mut index = Index::load(&mock).unwrap();
    for n in 0..11 {
        let (name, uuid) = (format!("Many{n:02}#1"), format!("u-{n:02}"));
        index
            .record_login(&name, &uuid, n == 0, harness::now())
            .unwrap();
    }
    // one of them kept in the keyring, and the rest to log in again
    holds(
        &many.0,
        &[
            row(&["accounts"], &["acq accounts --expand"]),
            Row {
                next: Some("acq auth"),
                ..row(&["auth", "status"], &[])
            },
        ],
    );
    let none = scratch("offered-none");
    holds(
        &none.0,
        &[Row {
            next: Some("acq auth"),
            ..row(&["accounts"], &[])
        }],
    );
}

/// A refusal over more places than its ten offers the request in each of
/// the ten, then every league on disk, and each runs as printed.
#[test]
fn every_offer_of_a_refusal_past_its_ten_places_runs() {
    let world = scratch("offered-places");
    wide(&world.0);
    let out = offline_acq(&world.0, &["price", "status", "--json"]);
    assert!(!out.status.success(), "{out:?}");
    let document = sole_json(&out);
    let offers = document["offers"].as_array().unwrap();
    assert_eq!(offers.len(), 11, "{document}");
    assert_eq!(
        harness::offered_line(&offers[10]),
        "acq leagues --stored --account 'Alice#1234' --expand"
    );
    for offer in offers {
        sends(&world.0, offer);
    }
}

/// No answer over a Path of Exile 2 league, a refusal among them, offers
/// a command that league refuses: GGG serves no stash there, and the shop
/// lists no item of it.
#[test]
fn every_offer_over_a_poe2_league_is_one_the_league_takes() {
    const CHARACTERS: &str =
        "acq store characters --account 'Alice#1234' --realm poe2 --league Standard";
    const STATUS: &str = "acq price status --account 'Alice#1234' --realm poe2 --league Standard";
    let world = scratch("offered-poe2");
    let mut poe2 = Seeded::read("poe2");
    poe2.write(&world.0, harness::now());
    let shop = row(&["shop", "render"], &[STATUS]);
    holds(
        &world.0,
        &[
            row(shop.args, shop.offers),
            // a league with nothing on record
            row(
                &["shop", "render", "--realm", "poe2", "--league", "New"],
                &["acq price status --account 'Alice#1234' --realm poe2 --league New"],
            ),
            row(
                &["price", "status"],
                &["acq price list --account 'Alice#1234' --realm poe2 --league Standard"],
            ),
            row(&["price", "list"], &[STATUS]),
            row(&["store", "characters"], &[]),
            row(
                &["store", "characters", "--realm", "poe2", "--league", "New"],
                &["acq characters --account 'Alice#1234' --realm poe2"],
            ),
        ],
    );
    let search = "search ";
    for (args, offers) in [
        (&["tabs"][..], &[CHARACTERS][..]),
        (&["tabs", "--realm", "poe2"], &[CHARACTERS]),
        (&["tabs", "--league", "Standard"], &[CHARACTERS]),
        (
            &["tabs", "--realm", "poe2", "--league", "Standard"],
            &[CHARACTERS],
        ),
        (
            &["tabs", "--realm", "poe2", "--league", "New"],
            &["acq store characters --account 'Alice#1234' --realm poe2 --league New"],
        ),
        (
            &["price", "show", "item/nope", "--league", "Standard"],
            &[search, CHARACTERS],
        ),
    ] {
        let out = offline_acq(&world.0, &[args, &["--json"]].concat());
        assert!(!out.status.success(), "{args:?}: {out:?}");
        let document = sole_json(&out);
        let lines: Vec<String> = document["offers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|offer| match offer["request"].is_object() {
                true => search.to_string(),
                false => harness::offered_line(offer),
            })
            .collect();
        assert_eq!(lines, offers, "{args:?}: {document}");
        for offer in document["offers"].as_array().unwrap() {
            sends(&world.0, offer);
        }
    }
    // priced by hand, the item is blocked, and the way on is the same
    poe2.add("as Alice#1234\nprice item/cold {\"version\":1,\"type\":\"exact\",\"amount\":\"3\",\"currency\":\"chaos\"}");
    let priced = scratch("offered-poe2-priced");
    poe2.write(&priced.0, harness::now());
    let blocked = held(&priced.0, &priced.0, &shop);
    assert_eq!(blocked["counts"]["blocked"], 1, "{blocked}");
}

/// What a command spelled by hand in a frontend's source is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Class {
    /// A person's act: a login, a stop, words `Frontend::act` spells.
    Act,
    /// A command with a value its reader chooses.
    Hole,
    /// A refusal's or a help text's words.
    Refusal,
    /// Prose that names a command and asks nobody to send it.
    Prose,
    /// The command that prints the document the text cut.
    Whole,
    /// The spelling of an offer or of a command as typed.
    Speller,
}

/// Every command the CLI and the verbs spell by hand, outside the clap
/// help (`cli.rs`) and the tests: a sendable one is an offer, spelled by
/// `Terminal::argv` alone, so a new line here is one of these or a fault.
const SPELLED: &[(&str, Class)] = &[
    ("acq auth", Class::Act),
    ("acq auth check", Class::Act),
    ("acq accounts forget", Class::Act),
    ("acq daemon stop", Class::Act),
    ("acq leagues --stored --account Alice#1234", Class::Act),
    ("acq cancel <id>", Class::Hole),
    ("acq policy set {}", Class::Hole),
    (
        "acq price set {write} item/<id> exact <amount> <tag>",
        Class::Hole,
    ),
    ("acq price show {flags} item/<id>", Class::Hole),
    ("acq price show {scope} <target>", Class::Hole),
    ("acq reference currency <word>", Class::Hole),
    ("acq refresh characters {} <ids>", Class::Hole),
    ("acq refresh --apply=FILE", Class::Hole),
    ("acq saved set --name NAME 'QUERY'", Class::Hole),
    ("acq saved show ID", Class::Hole),
    ("acq shop render {flags} --page N", Class::Hole),
    ("acq shop render {flags} {} --page N", Class::Hole),
    ("acq store refused {} <id>", Class::Hole),
    ("acq accounts --expand", Class::Refusal),
    ("acq dash --json", Class::Refusal),
    ("acq daemon status", Class::Refusal),
    ("acq jobs --watch", Class::Refusal),
    ("acq refresh --plan --json", Class::Refusal),
    ("acq accounts", Class::Prose),
    (
        "acq diagnose: read it, then paste all of it into the issue, between two lines of three backticks.",
        Class::Prose,
    ),
    ("acq profile", Class::Prose),
    ("acq refresh", Class::Prose),
    ("acq result {} --json", Class::Whole),
    ("acq {} (contract {}), provider {}, {}", Class::Prose),
    ("acq {}, provider {}", Class::Prose),
    ("acq {verb}", Class::Speller),
];

/// The files that build a command word by word: the terminal's speller,
/// a saved search's write, and a person's act.
const SPELLERS: [&str; 3] = ["terminal.rs", "saved_cmd.rs", "frontend.rs"];

/// C238: no answer spells a sendable command by hand. The source is read,
/// since the texts no seeded world reaches print one too.
#[test]
fn c238_every_command_spelled_by_hand_is_classed() {
    let mut met = std::collections::BTreeSet::new();
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut folders = vec![
        crates.join("acquisition-cli/src"),
        crates.join("acquisition-verbs/src"),
    ];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let file = path.file_name().unwrap().to_str().unwrap().to_string();
            if file == "cli.rs" {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap().replace('\r', "");
            let source = source.split("#[cfg(test)]\nmod ").next().unwrap();
            for line in source.lines().filter(|l| !l.trim_start().starts_with("//")) {
                assert!(
                    !line.contains("\"acq\"") || SPELLERS.contains(&file.as_str()),
                    "{file} builds a command of its own: {line}"
                );
                for opens in ["\"acq ", "`acq "] {
                    for (at, _) in line.match_indices(opens) {
                        let command = line[at + 1..].split(['`', '"', '\\']).next().unwrap();
                        let command = command.trim_end();
                        assert!(
                            SPELLED.iter().any(|(known, _)| *known == command),
                            "{file} spells `{command}` by hand: a request to send is an offer \
                             its text reads (`onward.rs`), and anything else is classed here"
                        );
                        met.insert(command.to_string());
                    }
                }
            }
        }
    }
    for (known, class) in SPELLED {
        assert!(met.contains(*known), "no source spells {known} ({class:?})");
    }
}
