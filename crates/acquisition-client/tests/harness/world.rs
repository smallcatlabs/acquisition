//! A world as data (C239, a search test's question is a row): the one
//! reader of a world file, and the one writer of what it says, through the
//! store's own ingest and the plan crate's typed writes, so a world cannot
//! hold what the store or the planner refuses. The process tests' seeded
//! world (`seeded.rs`) and the search's rows
//! (`acquisition-search/tests/cases.rs`) include this file by `#[path]`,
//! and their worlds stand together in `acquisition-client/tests/worlds/`.
//! A tool of the tests alone.
//!
//! A world is a log: what GGG answered, in the order it landed, and the
//! little GGG never sends. A line is a verb, its words (each bare, or a
//! JSON string where it holds a space) and at most one JSON object or
//! list, which ends it. A line whose JSON is not closed goes on with the
//! next. An indented line is an element of the answer above it. A blank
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
//! | `price <scope>/<key> <json>`, `policy <json>`, `saved <id> <json>` | the owner's own; the policy an old sync policy, which nothing reads |
//! | `shape <name> <json>` | a shorthand: `$1`, `$2` … are the words after its name |
//! | `use <world>` | that world file's lines, here |
//!
//! A tab, an item, a league and a character are each JSON as GGG sends it,
//! or a shape's name and its words, with a JSON object of what it adds or
//! changes. Nothing is filled in that the file does not say, and a line
//! that says more than its verb reads is refused.
//!
//! `at=<seconds>`, after what a `login` or a line of GGG's names, counts
//! from the world's own instant, which whoever writes the world names:
//! `at=-20` landed twenty seconds before it, and a line with none landed
//! at it.
#![allow(dead_code)] // each consumer uses the part it needs

use std::collections::BTreeSet;
use std::path::Path;

use acquisition_plan::price::{Buyout, PriceTarget, set_buyout};
use acquisition_store::index::account_path;
use acquisition_store::{
    Annotations, Endpoint, FactsWriter, Index, IntentValue, Provenance, SAVED_SEARCH_SCOPE,
    SYNC_POLICY_KEY, SYNC_POLICY_KIND, SYNC_POLICY_SCOPE, SavedSearch, User,
};
use serde_json::{Value, json};

/// Where every world file is, from whichever crate includes this one.
const WORLDS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../acquisition-client/tests/worlds"
);

/// One response as GGG would have answered it: recorded `age` seconds
/// before the world's instant.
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
    /// The age of the login, where one is among the rows.
    pub login: Option<i64>,
    pub responses: Vec<Response>,
    pub prices: Vec<(PriceTarget, Buyout)>,
    pub policy: Option<Value>,
}

/// The accounts, and the world's saved searches by id.
#[derive(Clone, Debug, Default)]
pub struct World {
    pub accounts: Vec<Account>,
    pub saved: Vec<(String, Value)>,
    /// The account the next line is of.
    current: usize,
    /// Whether the line above is an answer, or an element of one.
    answered: bool,
    shapes: Vec<(String, Value)>,
}

impl World {
    /// The world the file `<name>.world` says.
    pub fn read(name: &str) -> World {
        let mut world = World::default();
        world.add(&format!("use {name}"));
        world
    }

    /// What `text` says, after what the world holds.
    pub fn add(&mut self, text: &str) {
        self.lines("a world's line", text);
    }

    fn lines(&mut self, of: &str, text: &str) {
        for (at, line) in lines(text) {
            self.line(&line)
                .unwrap_or_else(|e| panic!("{of}:{at}: {e}\n  {line}"));
        }
    }

    fn line(&mut self, text: &str) -> Result<(), String> {
        let mut line = Line::of(text)?;
        if text.starts_with(char::is_whitespace) {
            let element = self.element(&mut line)?;
            let above = self.answered.then_some(());
            let above = above.and(self.account()?.responses.last_mut());
            let list = above.and_then(elements).ok_or("an element of no answer")?;
            list.push(element);
            return line.read_whole();
        }
        let verb = line.word("a verb")?;
        self.answered = false;
        match verb.as_str() {
            "use" => {
                let path = Path::new(WORLDS).join(format!("{}.world", line.word("a world")?));
                let of = path.display().to_string();
                let text = std::fs::read_to_string(&path).map_err(|e| format!("{of}: {e}"))?;
                self.lines(&of, &text);
            }
            "shape" => {
                let shape = (line.word("a name")?, line.json()?);
                if self.shapes.iter().any(|s| s.0 == shape.0 && *s != shape) {
                    return Err(format!("another shape is named `{}`", shape.0));
                }
                self.shapes.push(shape);
            }
            "saved" => self.saved.push((line.word("an id")?, line.json()?)),
            "login" => {
                let account = Account {
                    name: line.word("a name")?,
                    uuid: line.word("a uuid")?,
                    login: Some(line.age()?),
                    ..Account::default()
                };
                self.current = self.accounts.len();
                self.accounts.push(account);
            }
            "as" => {
                let name = line.word("a name")?;
                let at = self.accounts.iter().position(|a| a.name == name);
                self.current = at.ok_or(format!("no login of {name} above"))?;
            }
            "policy" => {
                let policy = line.json()?;
                if self.account()?.policy.replace(policy).is_some() {
                    return Err("a second policy".to_string());
                }
            }
            "price" => {
                let target = line.word("a target")?;
                let target = target.parse::<PriceTarget>().map_err(|e| e.to_string())?;
                let price = Buyout::parse(&line.json()?)?;
                self.account()?.prices.push((target, price));
            }
            _ => {
                let place = match verb.as_str() {
                    "leagues" => String::new(),
                    _ => line.word("a place")?,
                };
                let endpoint =
                    endpoint(&verb, &place).ok_or(format!("no line reads `{verb} {place}`"))?;
                let age = line.age()?;
                let body = match verb.as_str() {
                    "stash" | "character" => self.element(&mut line)?,
                    _ => json!([]),
                };
                self.account()?.responses.push(Response {
                    endpoint,
                    body: json!({ verb: body }),
                    age,
                });
                self.answered = true;
            }
        }
        line.read_whole()
    }

    fn account(&mut self) -> Result<&mut Account, String> {
        let at = self.current;
        self.accounts
            .get_mut(at)
            .ok_or("no login above".to_string())
    }

    /// A tab, an item, a league or a character: its JSON, or a shape
    /// filled with its words and what the JSON adds over it.
    fn element(&self, line: &mut Line) -> Result<Value, String> {
        let mut more = match line.json.take() {
            Some(Value::Object(more)) => Some(more),
            Some(other) => return Err(format!("no object: {other}")),
            None => None,
        };
        let words = std::mem::take(&mut line.words);
        let mut words = words.into_iter();
        let Some(name) = words.next() else {
            return more.map(Value::Object).ok_or("no element".to_string());
        };
        let shape = self.shapes.iter().find(|(known, _)| *known == name);
        let (_, shape) = shape.ok_or(format!("no shape `{name}`"))?;
        let words: Vec<String> = words.collect();
        let mut read = BTreeSet::new();
        let mut filled = fill(shape, &words, &mut read)?;
        if !read.into_iter().eq(1..=words.len()) {
            let given = words.len();
            return Err(format!("`{name}` does not read each of its {given} words"));
        }
        for (key, value) in more.iter_mut().flatten() {
            filled[key] = value.take();
        }
        Ok(filled)
    }

    /// Write the world under `dir`, what `ACQ_STORE_DIR` names, its
    /// instant `at`: the mock provider's directory, which it returns,
    /// holds the index, each account's facts and intent, and the world's
    /// saved searches.
    pub fn write(&self, dir: &Path, at: i64) -> std::path::PathBuf {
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
            let via = Provenance::via("test");
            for (id, value) in &self.saved {
                user.put::<SavedSearch>(SAVED_SEARCH_SCOPE, id, value, None, &via)
                    .unwrap();
            }
        }
        mock
    }

    /// The accounts' rows, taken out to be recorded: what is added next is
    /// the same accounts' and holds none of them.
    pub fn take(&mut self) -> Vec<Account> {
        let left = self.accounts.iter().map(|a| Account {
            name: a.name.clone(),
            uuid: a.uuid.clone(),
            ..Account::default()
        });
        let left = left.collect();
        std::mem::replace(&mut self.accounts, left)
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
        for (target, price) in &self.prices {
            set_buyout(intent, target, price, None, &via).unwrap();
        }
        if let Some(policy) = &self.policy {
            intent
                .put::<OldPolicy>(SYNC_POLICY_SCOPE, SYNC_POLICY_KEY, policy, None, &via)
                .unwrap();
        }
    }
}

/// A sync policy as an earlier build stored one: a row no build reads now,
/// which an account's file may still hold.
#[derive(serde::Serialize)]
#[serde(transparent)]
struct OldPolicy(Value);

impl IntentValue for OldPolicy {
    const KIND: &'static str = SYNC_POLICY_KIND;
    const VERSION: i64 = 3;
    fn parse(value: &Value) -> Result<Self, String> {
        Ok(OldPolicy(value.clone()))
    }
}

/// What a line of GGG's asks for: its verb, and the place it names.
fn endpoint(verb: &str, place: &str) -> Option<Endpoint> {
    let parts: Vec<String> = place.split('/').map(str::to_string).collect();
    Some(match (verb, parts.as_slice()) {
        ("leagues", _) => Endpoint::Leagues,
        ("stashes", [realm, league]) => Endpoint::Stashes {
            realm: realm.clone(),
            league: league.clone(),
        },
        ("stash", [realm, league, id, sub @ ..]) if sub.len() < 2 => Endpoint::Stash {
            realm: realm.clone(),
            league: league.clone(),
            id: id.clone(),
            sub: sub.first().cloned(),
        },
        ("characters", [realm]) => Endpoint::Characters {
            realm: realm.clone(),
        },
        ("character", [realm, name]) => Endpoint::Character {
            realm: realm.clone(),
            name: name.clone(),
        },
        _ => return None,
    })
}

/// The request's place, as the daemon sends it: what else the endpoint
/// names (a tab's id, its page's) the store writes in as it records.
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
        Endpoint::Leagues => return r.body["leagues"].as_array_mut(),
        Endpoint::Stashes { .. } => return r.body["stashes"].as_array_mut(),
        Endpoint::Characters { .. } => return r.body["characters"].as_array_mut(),
        Endpoint::Stash { .. } => ("stash", "items"),
        Endpoint::Character { .. } => ("character", "equipment"),
        Endpoint::Profile => return None,
    };
    let body = r.body[key].as_object_mut()?;
    body.entry(inner).or_insert(json!([])).as_array_mut()
}

/// `shape` with each `$n` the nth of `words`; `read` gathers each n.
fn fill(shape: &Value, words: &[String], read: &mut BTreeSet<usize>) -> Result<Value, String> {
    Ok(match shape {
        Value::String(text) => match text.strip_prefix('$').and_then(|n| n.parse::<usize>().ok()) {
            Some(n) => {
                read.insert(n);
                let word = n.checked_sub(1).and_then(|n| words.get(n));
                Value::from(word.ok_or(format!("its word {n} is missing"))?.as_str())
            }
            None => shape.clone(),
        },
        Value::Object(keys) => {
            let mut filled = serde_json::Map::new();
            for (key, value) in keys {
                filled.insert(key.clone(), fill(value, words, read)?);
            }
            Value::Object(filled)
        }
        other => other.clone(),
    })
}

/// One line as it is read: its words from the first, then its JSON. What
/// is left once its verb has read is a fault ([`Line::read_whole`]).
struct Line {
    words: std::collections::VecDeque<String>,
    json: Option<Value>,
}

impl Line {
    fn of(text: &str) -> Result<Line, String> {
        let mut words = std::collections::VecDeque::new();
        let mut rest = text.trim();
        while !rest.is_empty() {
            if rest.starts_with(['{', '[']) {
                let json = serde_json::from_str(rest).map_err(|e| format!("its JSON: {e}"))?;
                return Ok(Line {
                    words,
                    json: Some(json),
                });
            }
            let (word, after) = if rest.starts_with('"') {
                let mut read = serde_json::Deserializer::from_str(rest).into_iter::<String>();
                let word = read.next().ok_or("an empty word")?;
                let word = word.map_err(|e| format!("a quoted word: {e}"))?;
                (word, &rest[read.byte_offset()..])
            } else {
                let (word, _) = rest.split_once(' ').unwrap_or((rest, ""));
                (word.to_string(), &rest[word.len()..])
            };
            if !after.is_empty() && !after.starts_with(' ') {
                return Err(format!("no space after `{word}`"));
            }
            words.push_back(word);
            rest = after.trim_start();
        }
        Ok(Line { words, json: None })
    }

    fn word(&mut self, what: &str) -> Result<String, String> {
        self.words.pop_front().ok_or(format!("{what} is missing"))
    }

    fn json(&mut self) -> Result<Value, String> {
        self.json.take().ok_or("its JSON is missing".to_string())
    }

    /// How long before the world's instant it landed, its `at=` read.
    fn age(&mut self) -> Result<i64, String> {
        let Some(at) = self.words.front().and_then(|w| w.strip_prefix("at=")) else {
            return Ok(0);
        };
        let at: i64 = at.parse().map_err(|e| format!("`at={at}`: {e}"))?;
        self.words.pop_front();
        Ok(-at)
    }

    fn read_whole(self) -> Result<(), String> {
        let json = self.json.map(|json| json.to_string());
        match self.words.into_iter().chain(json).next() {
            Some(left) => Err(format!("nothing reads `{left}`")),
            None => Ok(()),
        }
    }
}

/// The lines of a world or of a file of rows that say something, each with
/// its number: none that is blank or a comment, and one whose JSON is not
/// closed joined to what it goes on with.
pub fn lines(text: &str) -> Vec<(usize, String)> {
    let mut out: Vec<(usize, String)> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        match out.last_mut() {
            _ if line.trim().is_empty() || line.trim_start().starts_with('#') => {}
            Some((_, above)) if open(above) => {
                above.push(' ');
                above.push_str(line.trim());
            }
            _ => out.push((n + 1, line.trim_end().to_string())),
        }
    }
    out
}

/// Whether a `{` or a `[` of the line is not closed, those in a quoted
/// text aside.
fn open(line: &str) -> bool {
    let (mut depth, mut quoted, mut escaped) = (0, false, false);
    for c in line.chars() {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = quoted,
            '"' => quoted = !quoted,
            '{' | '[' if !quoted => depth += 1,
            '}' | ']' if !quoted => depth -= 1,
            _ => {}
        }
    }
    depth > 0
}
