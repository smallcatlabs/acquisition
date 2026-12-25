//! The search's rows (C239): every file of `tests/cases/`, each row a
//! world, what is asked of it and what the answer says, run here and
//! nowhere else. A row is written by hand, from the rule it holds and its
//! world; nothing writes one from a run. What a row cannot say is a test
//! in Rust, and a new word here names an entry point of the crate.
//!
//! A row opens with `case <name>`, the name a ruling cites it by, and its
//! lines are read as a world's are
//! (`acquisition-client/tests/harness/world.rs`, `lines`):
//!
//! | line | what it says |
//! | --- | --- |
//! | `why <text>` | the rule it holds, with its ruling's id; the second line of every row |
//! | `@ <a world's line>` | what the world holds, or what lands in it before the next question; one account's |
//! | `ask <query>` | the query's answer over pc, every route asked |
//! | `request <json>` | the request's answer as it is asked, over the realm its scope names, or pc |
//! | `follow <path>` | the answer to the request at that path of the question before |
//! | `show <id>`, `show-body <id>`, `against <id> <query>`, `describe <word>` | the crate's own |
//!
//! Under a question, indented, stand its checks, at least one, of the
//! answer as JSON:
//!
//! | check | what it says |
//! | --- | --- |
//! | `ids <id> …` | the rows' ids, in any order, and no other |
//! | `<path> <json>` | what stands there |
//! | `<path> absent` | nothing does, where what would hold it stands |
//! | `<path> holds <json string>` | the text there holds it |
//! | `<path> as <path>` | what stands at the second in the question before |
//! | `lacks <word> …` | none stands anywhere in the answer, in any case |
//! | `refused <kind>` | it is a refusal of that kind; its other checks are of the refusal's JSON, and a refusal no check names fails the row |
//!
//! The question before is the last `ask`, `request` or `describe`.
//!
//! A path's step is a key, an element's number, `key=text` the first
//! element whose key holds that text, `#` how many there are, or `*` each
//! of them: one that lacks what follows gives a null, and a `*` under a
//! `*` gives a list of lists. `#` ends its path.
//!
//! Every check of every row is made, and each that fails is said with its
//! row, its question, its line and what stood there. A row that panics
//! stops there: that is said after what it had found, and the next is run.

use std::collections::BTreeSet;
use std::path::Path;

use acquisition_search::answer::QueryInput;
use acquisition_search::{Request, SearchError, describe, show};
use acquisition_store::{Annotations, FactsWriter};
use serde_json::{Value, json};

use crate::common::{answered, as_json, ask, ids, load_with};

#[path = "../../acquisition-client/tests/harness/world.rs"]
mod world;
use world::{World, lines};

/// A world as a row asks it: in memory, its times as they are written.
pub struct Held {
    world: World,
    pub store: FactsWriter,
    intent: Option<Annotations>,
}

impl Held {
    fn new() -> Held {
        Held {
            world: World::default(),
            store: FactsWriter::open_memory().unwrap(),
            intent: None,
        }
    }

    /// The world the file `<name>.world` says, for a test in Rust.
    pub fn of(name: &str) -> Held {
        let mut held = Held::new();
        held.world.add(&format!("use {name}"));
        held.land();
        held
    }

    /// What was added to the world since the last question, recorded.
    fn land(&mut self) {
        let accounts = self.world.take();
        assert!(
            accounts.len() < 2 && self.world.saved.is_empty(),
            "a row asks one account, and no saved search"
        );
        for a in &accounts {
            a.record(&mut self.store, 0);
            let open = || Annotations::open_memory_for(&a.uuid).unwrap();
            a.put(self.intent.get_or_insert_with(open));
        }
    }

    /// What `verb` answers; what a `follow` follows is handed as its request.
    fn asked(&self, verb: &str, rest: &str) -> Result<Value, SearchError> {
        if verb == "describe" {
            return describe(&[rest.to_string()]).map(|d| json!(d));
        }
        let store = &self.store;
        let intent = self.intent.as_ref().expect("a world before its questions");
        let over = |realm: &str| load_with(store, intent, Some(realm));
        let corpus = || over("pc");
        match verb {
            "ask" => ask(&corpus(), rest).map(|a| as_json(&a)),
            "request" | "follow" => {
                let request: Value = serde_json::from_str(rest).expect("a request's JSON");
                let realm = request["scope"]["realm"].as_str().unwrap_or("pc");
                let corpus = over(realm);
                let request: Request = serde_json::from_value(request).expect("a request");
                answered(&corpus, &request).map(|a| as_json(&a))
            }
            "show" | "show-body" => {
                acquisition_search::show(store, intent, rest, verb == "show-body", None)
                    .map(|s| json!(s))
            }
            "against" => {
                let (id, text) = rest.split_once(' ').expect("an id and a query");
                let query = QueryInput {
                    text: Some(text.to_string()),
                    tree: None,
                    trade: None,
                };
                show::show(store, intent, id, false, Some(&query)).map(|s| json!(s))
            }
            _ => panic!("no line reads `{verb} {rest}`"),
        }
    }
}

/// What stands at `path` in `doc`.
fn at(doc: &Value, path: &str) -> Result<Value, String> {
    assert!(!path.contains("/#/"), "`{path}` goes on past a count");
    if path.is_empty() {
        return Ok(doc.clone());
    }
    let steps = path.strip_prefix('/');
    let steps = steps.unwrap_or_else(|| panic!("`{path}` is no path: one begins with `/`"));
    let (step, rest) = steps.split_at(steps.find('/').unwrap_or(steps.len()));
    let next = match (step, doc.as_array()) {
        ("#", Some(list)) => return Ok(Value::from(list.len())),
        ("*", Some(list)) => {
            return Ok(list
                .iter()
                .map(|one| at(one, rest).unwrap_or_default())
                .collect());
        }
        (step, Some(list)) => match step.split_once('=') {
            Some((key, text)) => list.iter().find(|one| one[key] == text),
            None => step.parse::<usize>().ok().and_then(|n| list.get(n)),
        },
        (step, None) => doc.get(step),
    };
    at(next.ok_or(format!("nothing stands at `{step}`"))?, rest)
}

/// What the check `line` finds otherwise in `answer`: what it says, and
/// what stood there.
fn differs(line: &str, answer: &Value, last: &Value) -> Option<(String, String)> {
    let (what, says) = line.split_once(' ').unwrap_or((line, ""));
    let words = || says.split_whitespace();
    let json = |text: &str| -> Value {
        serde_json::from_str(text).unwrap_or_else(|e| panic!("`{line}` ends in no JSON: {e}"))
    };
    let (so, says, stood) = match what {
        "ids" => {
            let mut says: Vec<&str> = words().collect();
            says.sort_unstable();
            let stood = answer["rows"].is_array().then(|| ids(answer));
            let so = stood.as_ref().is_some_and(|ids| *ids == says);
            let stood = stood.map_or("no rows".to_string(), |ids| ids.join(" "));
            (so, says.join(" "), stood)
        }
        "lacks" => {
            assert!(!says.is_empty(), "`{line}` names no word");
            let stood = answer.to_string().to_lowercase();
            let held = words().find(|word| stood.contains(&word.to_lowercase()));
            (
                held.is_none(),
                format!("no `{}`", held.unwrap_or("")),
                stood,
            )
        }
        "refused" => {
            let (says, stood) = (json!(says).to_string(), answer["kind"].to_string());
            (says == stood, says, stood)
        }
        path => {
            let found = at(answer, path);
            let stood = found.as_ref().map_or_else(String::clone, Value::to_string);
            match says.split_once(' ') {
                _ if says == "absent" => {
                    let holder = at(answer, &path[..path.rfind('/').unwrap_or(0)]);
                    let so = found.is_err() && holder.is_ok();
                    (so, "nothing there".to_string(), stood)
                }
                Some(("holds", part)) => {
                    let part = json(part);
                    let part = part.as_str().filter(|part| !part.is_empty());
                    let part = part.unwrap_or_else(|| panic!("`{line}` names no text"));
                    let text = found.as_ref().ok().and_then(Value::as_str);
                    let so = text.is_some_and(|text| text.contains(part));
                    (so, format!("… {part} …"), stood)
                }
                Some(("as", before)) => {
                    let says = at(last, before);
                    let so = says.is_ok() && found == says;
                    let says = says.map_or_else(|e| format!("{e} before"), |v| v.to_string());
                    (so, says, stood)
                }
                _ => {
                    let says = json(says);
                    (found.as_ref() == Ok(&says), says.to_string(), stood)
                }
            }
        }
    };
    (!so).then_some((says, stood))
}

/// One row run, and every check of it that failed put in `faults`. A row
/// that is not written as the tables above say panics with its line.
fn faults(row: &[(usize, String)], faults: &mut Vec<String>) {
    let (mut held, mut last) = (Held::new(), Value::Null);
    let mut asked = 0;
    for lines in row.chunk_by(|_, next| next.1.starts_with(' ')) {
        let ((n, head), checks) = lines.split_first().expect("a chunk's first line");
        let (verb, rest) = head.split_once(' ').unwrap_or((head, ""));
        if matches!(verb, "case" | "why" | "@") {
            assert!(checks.is_empty(), "line {n} is no question to check");
            if verb == "@" {
                held.world.add(rest);
            }
            continue;
        }
        assert!(!checks.is_empty(), "line {n} asks, and checks nothing");
        asked += 1;
        held.land();
        // a request to follow that the answer before lacks is a fault as a
        // check's is: what the row has found and goes on to ask still stand
        let request = (verb == "follow").then(|| at(&last, rest));
        let rest = match request {
            Some(Ok(request)) => request.to_string(),
            Some(Err(e)) => {
                faults.push(format!("  {head}\n  line {n}: {e} before"));
                continue;
            }
            None => rest.to_string(),
        };
        let answer = held.asked(verb, &rest);
        let refused = answer.is_err();
        let answer = answer.unwrap_or_else(|e| e.to_json());
        let says_so = |(_, check): &(usize, String)| check.trim().starts_with("refused ");
        if refused != checks.iter().any(says_so) {
            let stood = if refused { "refused" } else { "answered" };
            faults.push(format!("  {head}\n  line {n}: {stood}\n    + {answer}"));
            continue;
        }
        for (n, check) in checks {
            if let Some((says, stood)) = differs(check.trim(), &answer, &last) {
                faults.push(format!(
                    "  {head}\n  line {n}:{check}\n    - {says}\n    + {stood}"
                ));
            }
        }
        if matches!(verb, "ask" | "request" | "describe") {
            last = answer;
        }
    }
    if asked == 0 {
        faults.push("  it asks nothing".to_string());
    }
}

/// The rows of a file's `text`, run: what fails, a row's name, the file and
/// line it opens at, the rule it holds and each of its faults. `names` is
/// every row's so far.
fn failed(file: &str, text: &str, names: &mut BTreeSet<String>) -> String {
    let mut said = String::new();
    let lines = lines(text);
    for row in lines.chunk_by(|_, next| !next.1.starts_with("case ")) {
        let (n, head) = &row[0];
        let name = head.strip_prefix("case ").unwrap_or("");
        let why = row.get(1).and_then(|(_, line)| line.strip_prefix("why "));
        let faults = match why {
            _ if name.is_empty() => vec![format!("  no row opens with `{head}`")],
            _ if !names.insert(name.to_string()) => vec!["  a second row of its name".to_string()],
            None => vec!["  its second line says no `why`".to_string()],
            // a row that panics fails as itself, and the rest are run
            Some(_) => {
                let mut found = Vec::new();
                let ran = std::thread::scope(|s| s.spawn(|| faults(row, &mut found)).join());
                if let Err(e) = ran {
                    let words = e.downcast_ref::<String>().map(String::as_str);
                    let words = words.or(e.downcast_ref::<&str>().copied());
                    found.push(format!("  it panicked: {}", words.unwrap_or("see above")));
                }
                found
            }
        };
        if !faults.is_empty() {
            let (why, faults) = (why.unwrap_or(""), faults.join("\n"));
            said.push_str(&format!(
                "FAILED ROW {name} ({file}:{n})\n  why {why}\n{faults}\n\n"
            ));
        }
    }
    said
}

#[test]
fn every_row_is_answered_as_it_says() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases");
    let (mut said, mut names) = (String::new(), BTreeSet::new());
    let files = std::fs::read_dir(&dir).unwrap();
    let mut files: Vec<_> = files.map(|entry| entry.unwrap().path()).collect();
    files.sort();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let file = format!("tests/cases/{}", file.file_name().unwrap().display());
        said.push_str(&failed(&file, &text, &mut names));
    }
    assert!(!names.is_empty(), "no row under {}", dir.display());
    assert!(said.is_empty(), "- the row, + this build\n\n{said}");
}

/// A row that would pass by saying nothing, or by a line half read, is
/// refused, and a check that is not so says what stood: each of these is
/// one line wrong in a row that holds, beside the words that name it.
#[test]
fn a_row_that_holds_nothing_or_is_half_read_fails() {
    const HOLDS: &str = "case a\nwhy the rule\n@ use shapes\n@ login A u-1\n\
        @ stash pc/L/t1 at=5 tab t1 One\n@   gear i \"\" \"Iron Ring\" Rare\n\
        ask rarity=rare\n  ids i\n";
    let run = |text: &str| failed("f", text, &mut BTreeSet::new());
    assert_eq!(run(HOLDS), "");
    for (line, wrong, says) in [
        // the row
        ("case a", "cases a", "no row opens with `cases a`"),
        ("why the rule\n", "", "no `why`"),
        ("  ids i\n", "", "line 7 asks, and checks nothing"),
        (
            "ask rarity=rare",
            "asks rarity=rare",
            "no line reads `asks rarity=rare`",
        ),
        ("ask rarity=rare", "show i", "+ no rows"),
        ("ask rarity=rare", "ask rarity=", "line 7: refused"),
        // its checks
        ("ids i", "ids i j", "line 8:  ids i j\n    - i j\n    + i"),
        ("ids i", "/total/matched 2", "- 2\n    + 1"),
        ("ids i", "/no/such absent", "nothing stands at `no`"),
        ("ids i", "/total absent", "- nothing there"),
        ("ids i", "total/matched 1", "is no path"),
        ("ids i", "/total/matched", "ends in no JSON"),
        ("ids i", "/rows/0/id holds \"\"", "names no text"),
        ("ids i", "lacks", "names no word"),
        ("ids i", "lacks IRON", "- no `IRON`"),
        ("ids i", "refused unknown_value", "line 7: answered"),
        ("ids i", "/rows/#/id 1", "goes on past a count"),
        (
            "ids i",
            "/rows/*/matched/*/#/id [[]]",
            "goes on past a count",
        ),
        ("ids i", "/rows/*/matched/*/path [\"0\"]", "+ [[]]"),
        ("ask rarity=rare\n  ids i\n", "", "it asks nothing"),
        // what the answer before lacks is one fault among the row's others
        (
            "ids i",
            "ids j\nfollow /no/such\n  ids i\nask\n  ids k",
            "+ i\n  follow /no/such\n  line 9: nothing stands at `no` before\n  ask\n  line 12:",
        ),
        // and so is a panic, after those the row had found
        (
            "ids i",
            "ids j\nfollow /total\n  ids i",
            "+ i\n  it panicked: a request",
        ),
        ("ids i", "/rows as /no", "- nothing stands at `no` before"),
        // its world
        ("login A u-1", "login A u-1 more", "nothing reads `more`"),
        (
            "login A u-1",
            "login A u-1 {\"a\":1}",
            "nothing reads `{\"a\":1}`",
        ),
        ("pc/L/t1 at=5", "pc/L/t1 at=soon", "`at=soon`"),
        (
            "pc/L/t1",
            "pc/L/t1/s1/x",
            "no line reads `stash pc/L/t1/s1/x`",
        ),
        (
            "tab t1 One",
            "tab t1 One more",
            "`tab` does not read each of its 3 words",
        ),
        ("tab t1 One", "tab t1 One [1]", "no object: [1]"),
        ("tab t1 One", "tabs t1 One", "no shape `tabs`"),
        ("tab t1 One", "tab t1 One {\"a\":", "its JSON: "),
        (
            "stash pc/L/t1 at=5 tab t1 One",
            "price item/i {\"version\":1,\"type\":\"skip\"}",
            "an element of no answer",
        ),
        (
            "tab t1 One\n",
            "tab t1 One\n@ as A\n",
            "an element of no answer",
        ),
        (
            "stash pc/L/t1",
            "shape second {\"id\":\"$2\"}\n@ stash pc/L/t2 second t1 t2\n@ stash pc/L/t1",
            "`second` does not read each of its 2 words",
        ),
        (
            "login A u-1\n",
            "login A u-1\n@ login B u-2\n",
            "a row asks one account",
        ),
        (
            "login A u-1\n",
            "login A u-1\n@ price item/i {\"version\":9}\n",
            "price item/i",
        ),
        (
            "login A u-1\n",
            "login A u-1\n@ shape tab {}\n",
            "another shape is named `tab`",
        ),
    ] {
        assert_eq!(HOLDS.matches(line).count(), 1, "{line}");
        let said = run(&HOLDS.replace(line, wrong));
        assert!(said.contains(says), "{wrong}: no `{says}` in\n{said}");
    }
    assert!(run(&format!("{HOLDS}{HOLDS}")).contains("a second row of its name"));
}
