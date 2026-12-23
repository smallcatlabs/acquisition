//! What the program serves and what it leaves: the page's files, each
//! script owning one thing (`src/page.rs`), and a world at this
//! build's format read and never written.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::json;

use crate::harness::{self, Desktop};

/// What no served file names: markup written into the page, a store of
/// the browser's, a cookie. Lowercased, a file's text lowercased.
const NO_FILE_NAMES: [&str; 6] = [
    "innerhtml",
    "outerhtml",
    "insertadjacenthtml",
    "document.write",
    "storage",
    "cookie",
];

/// What one script alone names: the sends and the URL's history, all the
/// asker's.
const ASKER: &str = "assets/ask.js";
const ASKER_ALONE: [&str; 3] = ["fetch(", "sendbeacon", "history."];

/// The words of [`NO_FILE_NAMES`] a text names.
fn named(text: &str) -> Vec<&'static str> {
    let lower = text.to_lowercase();
    NO_FILE_NAMES
        .into_iter()
        .filter(|word| lower.contains(word))
        .collect()
}

/// The files `page` names under `assets/`, by their path, each once.
fn files_of(page: &str) -> Vec<String> {
    let mut files = Vec::new();
    for attribute in ["src=\"", "href=\""] {
        for part in page.split(attribute).skip(1) {
            let path = part.split('"').next().unwrap_or_default().to_string();
            if !files.contains(&path) {
                files.push(path);
            }
        }
    }
    files
}

/// Each script owns one thing (`src/page.rs`): read over the files the
/// page names as the program serves them, no file names markup written in,
/// a store of the browser's or a cookie, the asker alone sends and writes
/// the URL's history, the page itself holds no script or style of its
/// own, and a file the page does not name is not served. The breakers:
/// each word in a made-up script is found.
#[test]
fn each_served_script_owns_one_thing() {
    for word in NO_FILE_NAMES {
        let broken = format!("(() => {{ const x = window.{word}; }})();");
        assert_eq!(named(&broken), vec![word], "the scan misses {word}");
    }
    assert_eq!(named("el.textContent = sessionStorage.x"), vec!["storage"]);

    let scratch = harness::world("served");
    let desk = harness::start(&scratch.0, &[]);
    let page = desk.get("");
    assert_eq!(page.status, 200, "{}", page.body);
    assert!(
        page.header("content-type")
            .is_some_and(|t| t.starts_with("text/html")),
        "{:?}",
        page.headers
    );
    assert_eq!(named(&page.body), Vec::<&str>::new(), "the page");
    for inline in ["<script>", "style=", "<style", " on"] {
        assert!(!page.body.contains(inline), "the page holds {inline:?}");
    }
    let files = files_of(&page.body);
    assert_eq!(
        files,
        [
            "assets/draw.js",
            "assets/ask.js",
            "assets/find.js",
            "assets/listen.js",
            "assets/update.js",
            "assets/page.css"
        ],
        "the files the page names"
    );
    for path in &files {
        let file = desk.get(path);
        assert_eq!(file.status, 200, "{path}");
        assert_eq!(named(&file.body), Vec::<&str>::new(), "{path}");
        for word in ASKER_ALONE {
            assert_eq!(
                file.body.to_lowercase().contains(word),
                path == ASKER,
                "{path} and {word:?}: the asker alone sends and writes the URL's history"
            );
        }
    }
    assert_eq!(desk.get("assets/keep.js").status, 404);
    assert_eq!(desk.get("assets/").status, 404);
}

/// Every file under `dir`, by its path, with its bytes.
fn files_under(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(at) = dirs.pop() {
        for entry in std::fs::read_dir(&at).expect("reading the world") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                let bytes = std::fs::read(&path).expect("reading a file of the world");
                files.insert(path, bytes);
            }
        }
    }
    files
}

/// Over files at this build's format the window reads and never writes:
/// after the program has answered asks of every kind of act and a body that is no ask, and has
/// been stopped, every file of the world is there as it was before it
/// ran, byte for byte. The only files beside them are SQLite's own, which
/// it makes to read a file in WAL mode and a read-only connection cannot
/// remove: a file's shared-memory index and its log, empty; and what the
/// search kept of what it derived, which is no fact (C212): one file
/// under `derived`, by a facts file's name, with SQLite's own beside it.
/// A body that is no ask answers its kind and words, its status failing.
#[test]
fn the_world_is_as_it_was_before_the_window_read_it() {
    let scratch = harness::world("unwritten");
    let world = scratch.0.join("mock");
    let before = files_under(&world);
    assert!(!before.is_empty());
    // where the search keeps what it derived (C212): `derived`, by the
    // name of each account's facts file, and what SQLite keeps beside it
    let kept: Vec<PathBuf> = acquisition_store::Index::load(&world)
        .expect("the world's accounts")
        .entries()
        .iter()
        .flat_map(|account| {
            let facts = account.facts_path(&world);
            assert!(before.contains_key(&facts), "{}", facts.display());
            let name = facts.file_name().expect("a facts file's name");
            acquisition_store::backup::sqlite_files(&world.join("derived").join(name))
        })
        .collect();

    let mut desk: Desktop = harness::start(&scratch.0, &harness::PC_STANDARD);
    let opened =
        desk.ask(&json!({ "address": address_of(&desk), "rows": { "at": "pick", "count": 40 } }));
    let mut address = opened["address"].as_str().expect("an address").to_string();
    // an act made on the search the window opens on
    let on = |act: serde_json::Value| json!({ "on": { "search": "1", "act": act } });
    for acts in [
        json!([on(json!({ "toggle": { "place": harness::BULK_TAB } }))]),
        json!([
            on(json!({ "edit": { "input": "name", "text": "bulk 1" } })),
            on(json!({ "move": "last" }))
        ]),
        json!([
            on(json!({ "order": { "column": "ilvl" } })),
            on(json!({ "by": "item" }))
        ]),
        json!([
            on(json!({ "pick": { "item": "b0007" } })),
            on(json!({ "move": { "by": 3 } }))
        ]),
        json!([on(
            json!({ "edit": { "input": "query", "text": "rarity=" } })
        )]),
        json!([{ "league": { "realm": "pc", "name": "Hardcore" } }, on(json!({ "pick": { "item": harness::seeded::HOSTILE_ITEM } }))]),
    ] {
        let answered = desk.ask(&json!({ "address": address, "acts": acts, "rows": { "at": { "row": 0 }, "count": 60 } }));
        address = answered["address"]
            .as_str()
            .expect("an address")
            .to_string();
    }
    let refused = desk.post_ask(r#"{"adress": ""}"#);
    assert_eq!(refused.status, 400, "{}", refused.body);
    let refusal: serde_json::Value = serde_json::from_str(&refused.body).expect("JSON");
    assert_eq!(refusal["kind"], "not_an_ask", "{refusal}");
    assert!(
        refusal["words"]
            .as_str()
            .is_some_and(|w| w.contains("no ask")),
        "{refusal}"
    );
    assert_eq!(desk.post_ask("not json").status, 400);

    desk.proc.0.kill().expect("stopping the program");
    desk.proc.0.wait().expect("reaping the program");
    let after = files_under(&world);
    for (path, bytes) in &before {
        assert!(
            after.get(path) == Some(bytes),
            "{} was written or removed",
            path.display()
        );
    }
    // what SQLite itself makes to read a file in WAL mode, which a
    // read-only connection cannot remove: its index and an empty log
    for (path, bytes) in after.iter().filter(|(path, _)| !before.contains_key(*path)) {
        // what was kept of the derivation, beside the facts it is of:
        // one file by an account's facts file's name, with SQLite's own
        if kept.contains(path) {
            continue;
        }
        let name = path.to_string_lossy();
        let of = |side: &str| {
            name.strip_suffix(side)
                .is_some_and(|db| before.contains_key(Path::new(db)))
        };
        assert!(
            of("-shm") || (of("-wal") && bytes.is_empty()),
            "{} is new in the world, {} bytes",
            path.display(),
            bytes.len()
        );
    }
}

/// The address the program's URL opens at, as the page reads it.
pub fn address_of(desk: &Desktop) -> String {
    let fragment = desk.url.split_once('#').map_or("", |(_, f)| f);
    percent_decoded(fragment)
}

/// `%XX` sequences as their bytes, the rest as written.
fn percent_decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' && at + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[at + 1..at + 3]).expect("hex");
            out.push(u8::from_str_radix(hex, 16).expect("a byte"));
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).expect("UTF-8")
}
