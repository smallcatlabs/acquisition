//! The cases written as data: every file of `tests/cases/`, each row a
//! world, what is asked of it and what the answer says, run here and
//! nowhere else. A row is written from the rule it holds, by hand from
//! its world; nothing writes one from a run.
//!
//! A row opens with `case <name>`, and its lines are read as a world's
//! are (`acquisition-client/tests/harness/world.rs`, `lines`):
//!
//! | line | what it says |
//! | --- | --- |
//! | `why <text>` | the rule, and the ruling's id |
//! | `world <name>` | the world asked, a file of `tests/worlds/` |
//! | `@ <a world's line>` | what lands next, before the next question |
//! | `ask <query>` | the query's answer over pc, every route asked |
//! | `request <json>` | the request's answer, as it is asked |
//! | `follow <path>` | the answer to the request at that path of the `ask` or `request` before |
//! | `show <id>`, `show-body <id>`, `against <id> <query>`, `describe <word>` | the crate's own |
//!
//! Under a question, indented, stand its checks, of the answer as JSON or
//! of its refusal's; a path is `world.rs`'s `at`:
//!
//! | check | what it says |
//! | --- | --- |
//! | `ids <id> …` | the rows' ids, sorted, and no other |
//! | `<path> <json>` | what stands there |
//! | `<path> absent` | nothing does |
//! | `<path> holds <json string>` | the text there holds it |
//! | `<path> as <path>` | what stands at the second in the `ask` or `request` before |
//! | `lacks <word> …` | none stands anywhere in the answer, in any case |
//!
//! Every check of every row is made, and each that fails is said with its
//! row, its line and what stood there.

use std::path::{Path, PathBuf};

use acquisition_search::answer::QueryInput;
use acquisition_search::{Request, SearchError, describe, show};
use acquisition_store::{Annotations, FactsWriter};
use serde_json::{Value, json};

use crate::common::{answered, as_json, ask, ids, load_with};

#[path = "../../acquisition-client/tests/harness/world.rs"]
mod world;
use world::{World, at, lines};

fn dir(of: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(of)
}

/// A world as a case asks it: in memory, its times as they are written.
pub struct Held {
    world: World,
    pub store: FactsWriter,
    pub intent: Annotations,
}

impl Held {
    pub fn of(name: &str) -> Held {
        let world = World::read(dir("worlds"), name);
        let intent = Annotations::open_memory_for(&world.accounts[0].uuid).unwrap();
        let store = FactsWriter::open_memory().unwrap();
        let mut held = Held {
            world,
            store,
            intent,
        };
        held.land();
        held
    }

    fn step(&mut self, text: &str) {
        self.world.add(text);
        self.land();
    }

    fn land(&mut self) {
        self.world.accounts[0].record(&mut self.store, 0);
        self.world.accounts[0].put(&mut self.intent);
        self.world.written();
    }

    fn asked(&self, request: &Request) -> Result<Value, SearchError> {
        let corpus = load_with(&self.store, &self.intent, Some("pc"));
        answered(&corpus, request).map(|a| as_json(&a))
    }

    /// What `verb` answers, none where it is no question.
    fn question(&self, verb: &str, rest: &str, last: &Value) -> Option<Result<Value, SearchError>> {
        let read = |request| serde_json::from_value(request).expect("a request");
        let shown = |shown: Result<show::Shown, _>| shown.map(|s| json!(s));
        let (store, intent) = (&self.store, &self.intent);
        Some(match verb {
            "ask" => ask(&load_with(store, intent, Some("pc")), rest).map(|a| as_json(&a)),
            "request" => self.asked(&read(serde_json::from_str(rest).expect("a request's JSON"))),
            "follow" => self.asked(&read(at(last, rest).expect("a request to follow"))),
            "show" => shown(acquisition_search::show(store, intent, rest, false)),
            "show-body" => shown(acquisition_search::show(store, intent, rest, true)),
            "against" => {
                let (id, text) = rest.split_once(' ').expect("an id and a query");
                let text = Some(text.to_string());
                let query = QueryInput {
                    text,
                    tree: None,
                    trade: None,
                };
                shown(show::against(store, intent, id, false, &query))
            }
            "describe" => describe(&[rest.to_string()]).map(|d| json!(d)),
            _ => return None,
        })
    }
}

/// What the check `line` finds otherwise in `answer`: what it says, and
/// what stood there.
fn differs(line: &str, answer: &Value, last: &Value) -> Option<(String, String)> {
    let (what, says) = line.split_once(' ').unwrap_or((line, ""));
    match (what, says.strip_prefix("as ")) {
        ("ids", _) => {
            let mut says: Vec<&str> = says.split_whitespace().collect();
            says.sort_unstable();
            let found = answer["rows"].is_array().then(|| ids(answer));
            let stood = found
                .as_ref()
                .map_or(answer.to_string(), |ids| ids.join(" "));
            (found.is_none_or(|ids| ids != says)).then(|| (says.join(" "), stood))
        }
        ("lacks", _) => {
            let said = answer.to_string().to_lowercase();
            let word = says.split_whitespace().find(|word| said.contains(*word))?;
            Some((format!("no `{word}`"), said))
        }
        (path, Some(before)) => {
            let says = at(last, before).expect("what the answer before says");
            world::differs(answer, &format!("{path} {says}"))
        }
        _ => world::differs(answer, line),
    }
}

/// One row run, and every check of it that failed.
fn faults(row: &[(usize, String)]) -> Vec<String> {
    let (mut held, mut last, mut answer) = (None::<Held>, Value::Null, None);
    let (mut asked, mut faults, mut step) = ("", Vec::new(), String::new());
    for (at, line) in row {
        if let Some(world) = line.strip_prefix("@ ") {
            step.push_str(world);
            step.push('\n');
            continue;
        }
        if !step.is_empty() {
            held.as_mut().expect("a world to add to").step(&step);
            step.clear();
        }
        if line.starts_with(' ') {
            let answer = answer.as_ref().expect("a question before its checks");
            if let Some((says, found)) = differs(line.trim(), answer, &last) {
                faults.push(format!(
                    "  {asked}\n  line {at}:{line}\n    - {says}\n    + {found}"
                ));
            }
            continue;
        }
        let (verb, rest) = line.split_once(' ').unwrap_or((line, ""));
        match verb {
            "case" | "why" => {}
            "world" => held = Some(Held::of(rest)),
            _ => {
                if ["ask ", "request "]
                    .iter()
                    .any(|v| format!("{asked} ").starts_with(v))
                {
                    last = answer.take().unwrap_or_default();
                }
                let world = held.as_ref().expect("a world before its questions");
                let said = world.question(verb, rest, &last);
                let said = said.unwrap_or_else(|| panic!("line {at}: no line reads `{line}`"));
                (asked, answer) = (line, Some(said.unwrap_or_else(|e| e.to_json())));
            }
        }
    }
    faults
}

#[test]
fn every_row_is_answered_as_it_says() {
    let mut said = String::new();
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir("cases"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    files.sort();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let lines = lines(&text);
        let starts = |(_, line): &(usize, String)| line.starts_with("case ");
        assert!(
            lines.first().is_some_and(starts),
            "{}: no row",
            file.display()
        );
        for row in lines.chunk_by(|_, next| !starts(next)) {
            let (at, name) = (row[0].0, &row[0].1["case ".len()..]);
            // a row that panics fails as itself, and the rest are run
            let faults = std::thread::scope(|s| s.spawn(|| faults(row)).join())
                .unwrap_or_else(|_| vec!["  it panicked: its words are above".to_string()]);
            if !faults.is_empty() {
                let file = file.file_name().unwrap().display();
                said.push_str(&format!("FAILED ROW {name} (tests/cases/{file}:{at})\n"));
                said.push_str(&format!("{}\n\n", faults.join("\n")));
            }
        }
    }
    assert!(said.is_empty(), "- the row, + this build\n\n{said}");
}
