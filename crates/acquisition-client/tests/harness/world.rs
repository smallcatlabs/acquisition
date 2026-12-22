//! A world as data: the one reader of a world file and the one writer of
//! what it says, through the store's own ingest and the plan crate's typed
//! puts, so a world cannot hold what the store or the planner refuses. The
//! process tests' seeded world (`seeded.rs`) and the search's cases
//! (`acquisition-search/tests/cases.rs`) include this file by
//! `#[path]`; it is a tool of the tests alone.
//!
//! A world is a log: what GGG answered, in the order it landed, and the
//! little GGG never sends. A line is a verb, its words (each bare, or a
//! JSON string where it holds a space) and at most one JSON value, which
//! ends it. A line indented by four or more goes on with the one above it;
//! one indented by less is an element of the answer above it. A blank
//! line and one beginning `#` say nothing.
//!
//! | line | what it says |
//! | --- | --- |
//! | `login <name> <uuid>` | an account, its index entry and its profile; what follows is its own |
//! | `as <name>` | what follows is that account's, met already |
//! | `leagues` | the league list, an element a league |
//! | `stashes <realm>/<league>` | a listing, an element a tab |
//! | `stash <realm>/<league>/<id>[/<sub>] <tab>` | a tab or its page fetched, an element an item |
//! | `characters <realm>` | the list, an element a character |
//! | `character <realm>/<name> <character>` | one fetched, an element an item it wears |
//! | `price <scope>/<key> <json>`, `policy <json>`, `saved <id> <json>` | the owner's own |
//! | `shape <name> <json>` | a shorthand: `$1`, `$2` … are the words after its name |
//! | `use <world>` | that world file's lines, here |
//!
//! A tab, an item, a league and a character are each JSON as GGG sends it,
//! or a shape's name and its words, with a JSON object of what it adds or
//! changes. Nothing is filled in that the file does not say.
//!
//! A line of GGG's may say `at=<seconds>`, from the world's own instant,
//! which whoever writes the world names: `at=-20` landed twenty seconds
//! before it, and a line with none landed at it.
#![allow(dead_code)] // each consumer uses the part it needs

use std::path::{Path, PathBuf};

use acquisition_plan::price::Buyout;
use acquisition_plan::{PolicyWrite, put_sync_policy};
use acquisition_store::index::account_path;
use acquisition_store::{
    Annotations, Endpoint, FactsWriter, Index, Provenance, SAVED_SEARCH_SCOPE, SavedSearch, User,
};
use serde_json::{Value, json};

/// One response as GGG would have answered it: recorded `age` seconds
/// before the writer's time.
#[derive(Clone, Debug, PartialEq)]
pub struct Response {
    pub endpoint: Endpoint,
    pub body: Value,
    pub age: i64,
}

/// One account's rows: its facts in the order they are recorded, and its
/// intent.
#[derive(Clone, Debug, Default)]
pub struct Account {
    pub name: String,
    pub uuid: String,
    /// Whether a login is among the rows, and its age.
    pub login: Option<i64>,
    pub responses: Vec<Response>,
    /// Buyout rows: scope, key and the value as the plan crate types it.
    pub prices: Vec<(String, String, Value)>,
    pub policy: Option<Value>,
}

/// The table: the accounts, and the world's saved searches by id.
#[derive(Clone, Debug, Default)]
pub struct World {
    pub accounts: Vec<Account>,
    pub saved: Vec<(String, Value)>,
    /// Where the worlds it may `use` are.
    dir: PathBuf,
    /// The account the next line is of.
    current: usize,
    shapes: Vec<(String, Value)>,
}

impl World {
    /// A world that says nothing yet, its files under `dir`.
    pub fn new(dir: PathBuf) -> World {
        World {
            dir,
            ..World::default()
        }
    }

    /// The world the file `<name>.world` under `dir` says.
    pub fn read(dir: PathBuf, name: &str) -> World {
        let mut world = World::new(dir);
        world.add(&format!("use {name}"));
        world
    }

    /// What `text` says, after what the world holds.
    pub fn add(&mut self, text: &str) {
        self.lines("a step", text);
    }

    fn lines(&mut self, name: &str, text: &str) {
        for (at, line) in lines(text) {
            self.line(&line)
                .unwrap_or_else(|e| panic!("{name}, line {at}: {e}\n  {line}"));
        }
    }

    fn line(&mut self, line: &str) -> Result<(), String> {
        let (mut words, json) = split(line)?;
        if line.starts_with(' ') {
            let element = self.element(&words, json)?;
            let last = self.accounts.get_mut(self.current);
            let last = last.and_then(|a| a.responses.last_mut());
            let list = last.and_then(elements).ok_or("an element of no list")?;
            list.push(element);
            return Ok(());
        }
        let age = match words.iter().position(|w| w.starts_with("at=")) {
            Some(at) => -words.remove(at)[3..]
                .parse::<i64>()
                .map_err(|e| e.to_string())?,
            None => 0,
        };
        let word = |n: usize| words.get(n).cloned().ok_or(format!("word {n} is missing"));
        let whole = || json.clone().ok_or("its JSON is missing".to_string());
        match word(0)?.as_str() {
            "use" => {
                let path = self.dir.join(format!("{}.world", word(1)?));
                let text = std::fs::read_to_string(&path)
                    .map_err(|e| format!("{}: {e}", path.display()))?;
                self.lines(&path.display().to_string(), &text);
            }
            "shape" => self.shapes.push((word(1)?, whole()?)),
            "saved" => self.saved.push((word(1)?, whole()?)),
            "login" => {
                self.current = self.accounts.len();
                self.accounts.push(Account {
                    name: word(1)?,
                    uuid: word(2)?,
                    login: Some(age),
                    ..Account::default()
                });
            }
            "as" => {
                let name = word(1)?;
                let at = self.accounts.iter().position(|a| a.name == name);
                self.current = at.ok_or(format!("no account {name} yet"))?;
            }
            "policy" => self.account()?.policy = Some(whole()?),
            "price" => {
                let target = word(1)?;
                let (scope, key) = target.split_once('/').ok_or("a target is <scope>/<key>")?;
                let row = (scope.to_string(), key.to_string(), whole()?);
                self.account()?.prices.push(row);
            }
            verb => {
                let target = words.get(1).map_or("", String::as_str);
                let parts: Vec<String> = target.split('/').map(str::to_string).collect();
                let one = || self.element(words.get(2..).unwrap_or(&[]), json.clone());
                let (endpoint, body) = match (verb, parts.as_slice()) {
                    ("leagues", _) => (Endpoint::Leagues, json!({ "leagues": [] })),
                    ("stashes", [realm, league]) => (
                        Endpoint::Stashes {
                            realm: realm.clone(),
                            league: league.clone(),
                        },
                        json!({ "stashes": [] }),
                    ),
                    ("stash", [realm, league, id, sub @ ..]) => (
                        Endpoint::Stash {
                            realm: realm.clone(),
                            league: league.clone(),
                            id: id.clone(),
                            sub: sub.first().cloned(),
                        },
                        json!({ "stash": one()? }),
                    ),
                    ("characters", [realm]) => (
                        Endpoint::Characters {
                            realm: realm.clone(),
                        },
                        json!({ "characters": [] }),
                    ),
                    ("character", [realm, name]) => (
                        Endpoint::Character {
                            realm: realm.clone(),
                            name: name.clone(),
                        },
                        json!({ "character": one()? }),
                    ),
                    _ => return Err(format!("no line reads `{verb} {target}`")),
                };
                self.account()?.responses.push(Response {
                    endpoint,
                    body,
                    age,
                });
            }
        }
        Ok(())
    }

    fn account(&mut self) -> Result<&mut Account, String> {
        let at = self.current;
        self.accounts.get_mut(at).ok_or("no login yet".to_string())
    }

    /// A tab, an item, a league or a character: its JSON, or a shape
    /// filled with its words and what the JSON adds over it.
    fn element(&self, words: &[String], json: Option<Value>) -> Result<Value, String> {
        let Some((name, given)) = words.split_first() else {
            return json.ok_or("neither a shape nor JSON".to_string());
        };
        let shape = self.shapes.iter().rev().find(|(known, _)| known == name);
        let (_, shape) = shape.ok_or(format!("no shape `{name}`"))?;
        let mut used = 0;
        let mut filled = fill(shape, given, &mut used)?;
        if used != given.len() {
            return Err(format!("`{name}` takes {used} words, not {}", given.len()));
        }
        for (key, value) in json.iter().filter_map(Value::as_object).flatten() {
            filled[key] = value.clone();
        }
        Ok(filled)
    }

    /// Write the world under `dir`, what `ACQ_STORE_DIR` names, at `at`:
    /// the mock provider's directory, which it returns, holds the index,
    /// each account's facts and intent, and the world's saved searches.
    /// Every write goes through the store's door, the intent through the
    /// plan crate's typed puts.
    pub fn write(&self, dir: &Path, at: i64) -> PathBuf {
        let mock = dir.join("mock");
        std::fs::create_dir_all(&mock).unwrap();
        let mut index = Index::load(&mock).unwrap();
        for a in &self.accounts {
            if let Some(age) = a.login {
                index
                    .record_login(&a.name, &a.uuid, false, at - age)
                    .unwrap();
            }
            a.record(
                &mut FactsWriter::open(&account_path(&mock, &a.name)).unwrap(),
                at,
            );
            if !a.prices.is_empty() || a.policy.is_some() {
                a.put(&mut Annotations::open_for(&mock, &a.uuid).unwrap());
            }
        }
        if !self.saved.is_empty() {
            let mut user = User::open_for(&mock).unwrap();
            for (id, value) in &self.saved {
                user.put::<SavedSearch>(
                    SAVED_SEARCH_SCOPE,
                    id,
                    value,
                    None,
                    &Provenance::via("test"),
                )
                .unwrap();
            }
        }
        mock
    }

    /// Its accounts with no row: what a case's next step adds to, once
    /// what the world held is written.
    pub fn written(&mut self) {
        self.saved.clear();
        for a in &mut self.accounts {
            *a = Account {
                name: std::mem::take(&mut a.name),
                uuid: std::mem::take(&mut a.uuid),
                ..Account::default()
            };
        }
    }
}

impl Account {
    /// The account's facts, recorded into `store` with the world's instant
    /// at `at`.
    pub fn record(&self, store: &mut FactsWriter, at: i64) {
        let login = self.login.map(|age| Response {
            endpoint: Endpoint::Profile,
            body: json!({ "uuid": self.uuid, "name": self.name }),
            age,
        });
        for r in login.iter().chain(&self.responses) {
            store
                .record(&r.endpoint, &params(&r.endpoint), 200, &r.body, at - r.age)
                .unwrap();
        }
    }

    /// The account's intent, put into `intent`.
    pub fn put(&self, intent: &mut Annotations) {
        let via = Provenance::via("test");
        for (scope, key, value) in &self.prices {
            intent.put::<Buyout>(scope, key, value, None, &via).unwrap();
        }
        if let Some(policy) = &self.policy {
            put_sync_policy(intent, policy, None, PolicyWrite::Replace, &via).unwrap();
        }
    }
}

/// The request's parameters as the daemon would have sent them.
fn params(endpoint: &Endpoint) -> Value {
    match endpoint {
        Endpoint::Leagues | Endpoint::Profile => json!({}),
        Endpoint::Characters { realm } => json!({ "realm": realm }),
        Endpoint::Character { realm, name } => json!({ "realm": realm, "name": name }),
        Endpoint::Stashes { realm, league } | Endpoint::Stash { realm, league, .. } => {
            json!({ "realm": realm, "league": league })
        }
    }
}

/// The list an element line under this answer adds to.
fn elements(r: &mut Response) -> Option<&mut Vec<Value>> {
    let (key, inner) = match r.endpoint {
        Endpoint::Leagues => ("leagues", None),
        Endpoint::Stashes { .. } => ("stashes", None),
        Endpoint::Characters { .. } => ("characters", None),
        Endpoint::Stash { .. } => ("stash", Some("items")),
        Endpoint::Character { .. } => ("character", Some("equipment")),
        Endpoint::Profile => return None,
    };
    let list = match inner {
        None => &mut r.body[key],
        Some(inner) => r.body[key]
            .as_object_mut()?
            .entry(inner)
            .or_insert(json!([])),
    };
    list.as_array_mut()
}

/// `shape` with each `$n` the nth of `words`; `used` is the highest n met.
fn fill(shape: &Value, words: &[String], used: &mut usize) -> Result<Value, String> {
    Ok(match shape {
        Value::String(text) => match text.strip_prefix('$').and_then(|n| n.parse::<usize>().ok()) {
            Some(n) => {
                *used = n.max(*used);
                let word = n.checked_sub(1).and_then(|n| words.get(n));
                Value::from(word.ok_or(format!("its word {n} is missing"))?.as_str())
            }
            None => shape.clone(),
        },
        Value::Array(all) => {
            let all: Result<Vec<_>, _> = all.iter().map(|v| fill(v, words, used)).collect();
            Value::Array(all?)
        }
        Value::Object(keys) => {
            let mut filled = serde_json::Map::new();
            for (key, value) in keys {
                filled.insert(key.clone(), fill(value, words, used)?);
            }
            Value::Object(filled)
        }
        other => other.clone(),
    })
}

/// The lines of a world or a case that say something, each with its number:
/// none that is blank or a comment, and one indented by four or more joined
/// to the one it goes on with.
pub fn lines(text: &str) -> Vec<(usize, String)> {
    let mut out: Vec<(usize, String)> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        match out.last_mut() {
            _ if line.trim().is_empty() || line.trim_start().starts_with('#') => {}
            Some((_, last)) if line.starts_with("    ") => {
                last.push(' ');
                last.push_str(line.trim());
            }
            _ => out.push((n + 1, line.trim_end().to_string())),
        }
    }
    out
}

/// A line's words, and the JSON object or list that ends it.
pub fn split(line: &str) -> Result<(Vec<String>, Option<Value>), String> {
    let mut words = Vec::new();
    let mut rest = line.trim();
    while !rest.is_empty() {
        if rest.starts_with(['{', '[']) {
            let json = serde_json::from_str(rest).map_err(|e| format!("its JSON: {e}"))?;
            return Ok((words, Some(json)));
        }
        if rest.starts_with('"') {
            let mut read = serde_json::Deserializer::from_str(rest).into_iter::<String>();
            let word = read.next().ok_or("an empty word")?;
            words.push(word.map_err(|e| format!("a quoted word: {e}"))?);
            rest = rest[read.byte_offset()..].trim_start();
        } else {
            let (word, after) = rest.split_once(' ').unwrap_or((rest, ""));
            words.push(word.to_string());
            rest = after.trim_start();
        }
    }
    Ok((words, None))
}

/// What stands at `path` in `doc`. A step is a key, an element's number
/// (`-1` the last), `key=text` the element whose key holds that text, `#`
/// how many there are, or `*` each of them: one that lacks what follows is
/// left out, and a `*` under a `*` gives one list.
pub fn at(doc: &Value, path: &str) -> Result<Value, String> {
    let Some((step, rest)) = path.strip_prefix('/').map(|path| match path.find('/') {
        Some(end) => path.split_at(end),
        None => (path, ""),
    }) else {
        return Ok(doc.clone());
    };
    let list = doc.as_array();
    let next = match (step, list) {
        ("#", Some(list)) => return Ok(Value::from(list.len())),
        ("*", Some(list)) => {
            let found = list.iter().filter_map(|one| at(one, rest).ok());
            let nested = rest.split('/').any(|step| step == "*");
            return Ok(match nested {
                true => found
                    .filter_map(|v| v.as_array().cloned())
                    .flatten()
                    .collect(),
                false => found.collect(),
            });
        }
        ("-1", Some(list)) => list.last(),
        (step, Some(list)) => match step.split_once('=') {
            Some((key, text)) => list.iter().find(|one| one[key] == text),
            None => step.parse::<usize>().ok().and_then(|n| list.get(n)),
        },
        (step, None) => doc.get(step),
    };
    at(next.ok_or(format!("nothing stands at `{step}`"))?, rest)
}

/// The check `<path> <what>` of `doc`, where `<what>` is the JSON that
/// stands there, `absent`, or `holds` and a JSON string the text there
/// holds: none where it is so, else what the check says and what stood
/// there.
pub fn differs(doc: &Value, check: &str) -> Option<(String, String)> {
    let (path, says) = check.split_once(' ').unwrap_or((check, ""));
    let found = at(doc, path);
    let stood = found.as_ref().map_or_else(String::clone, Value::to_string);
    let json = |text: &str| -> Value {
        serde_json::from_str(text).unwrap_or_else(|e| panic!("`{check}` ends in no JSON: {e}"))
    };
    let (so, says) = match says.split_once(' ') {
        _ if says == "absent" => (found.is_err(), "nothing".to_string()),
        Some(("holds", part)) => {
            let part = json(part);
            let part = part.as_str().expect("a text it holds");
            let text = found.as_ref().ok().and_then(Value::as_str);
            (
                text.is_some_and(|t| t.contains(part)),
                format!("… {part} …"),
            )
        }
        _ => (found.as_ref() == Ok(&json(says)), json(says).to_string()),
    };
    (!so).then_some((says, stood))
}
