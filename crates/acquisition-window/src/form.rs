//! C209, the search form: the trade site's filters, a few lines of the
//! window's own, and the fold that makes a query of its texts.
//!
//! **The form is made, not written.** [`groups`] is made once from two
//! sources: the trade site's filters as the search ships them
//! (`trade::catalogue::FILTERS_JSON`, the owner's capture), a line a
//! filter, in the capture's groups and order, with its label and every
//! choice; and [`OWN`], the rows of the window's own lines, for what the
//! site has no filter for. No filter of the site is named in this file,
//! so a new capture changes the form and nothing here.
//!
//! **A site line means what the trade translation says** (C46, shared
//! semantics; C113, a site search is a spelling of a query). The fold
//! writes the site lines' texts as the site's own query object, each
//! filter where the site puts it, and asks the search to translate that
//! object for the realm of the league the window stands in, the call
//! `acq search --trade` makes. The translation gives
//! the query's tree, and for each filter a clause naming it, whether it
//! runs and what a reader should know of it ([`Told`]). So this file
//! reads no catalogue row's text and cannot disagree with the
//! translation: it has no second account of what a filter means. A row
//! that does not run has no input here, so [`Texts`] cannot hold a text
//! the search will not run.
//!
//! **An own line** is written in the search's language, as `acq search
//! --describe` prints it. The search's parser is the one authority on
//! what a term is, and the table's test asks it to bind each row. A
//! person's free text never enters a text that is parsed: words become a
//! value of the tree, a range's numbers are read before its term is made,
//! and the query box is parsed whole and joined as a tree. An own range
//! bounds its value as the site's ranged filters bound theirs
//! (`trade::translate::between`), so a pair that runs backwards matches
//! nothing, told in words of its own that claim nothing of the site.
//!
//! **An input's text is read as its kind, in one place, before anything
//! is translated** (`read`). A number box's text is a number the
//! search reads or it is a slip; a choice's text is one of its choices
//! or it is a slip; any other input's text is itself. A slip stops the
//! search: it is a [`Refusal`] naming its input, as a query the search
//! refuses is the query box's. So the translation is handed no text
//! that is not a value of its key's kind, and has nothing to say of a
//! slip: what it says of a line is of what was read and not run.
//!
//! **A form that does not make a query is no error of the state.** The
//! state holds every text as typed; [`fold`] says what the texts mean.
//! Only a [`Meant`] can ask the search for a count or a row, and only
//! [`fold`] makes one, of a query the search bound. So a half-typed
//! query draws nothing by the types alone: there is no value to draw it
//! with.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use acquisition_search::corpus::Realm;
use acquisition_search::sockets::SOCKET_WORDS;
use acquisition_search::trade::catalogue::{self, FILTERS_JSON};
use acquisition_search::{ErrorKind, LanguageError, NUMBER_RULE, Node, Number, Op, Value};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json};

use crate::stats::Stats;

/// One group of the form: a heading and the lines under it.
#[derive(Debug)]
pub struct Group {
    /// What the address and a click on its heading name it by: the
    /// capture's id of the group, or an own line's heading where the
    /// capture has no group of that title. Empty for the top row.
    pub id: String,
    /// Its heading. None is the top row, which has no heading and so
    /// cannot be closed.
    pub title: Option<String>,
    pub lines: Vec<Line>,
}

/// One line of the form.
#[derive(Debug)]
pub struct Line {
    /// The line's name. A site line's is where its clause stands in the
    /// translation's report (`Clause::at`): `<group>.<filter>`. An own
    /// line's is its row's.
    pub name: String,
    /// What the page writes beside the inputs.
    pub label: String,
    pub asks: Asks,
    /// Where a person types, in the order drawn: made of `asks` once.
    /// None for a site filter whose row does not run.
    pub inputs: Vec<Input>,
}

/// What a line asks a person for, and what the answer means.
#[derive(Debug, Clone)]
pub enum Asks {
    /// One text: a part of a name. It means `field:text` over each field
    /// named, any of them.
    Words(&'static [&'static str]),
    /// Any, Yes or No. Yes means the term, No the not of it, Any
    /// nothing.
    Flag(&'static str),
    /// A minimum and a maximum, each a number. It means the value named
    /// between them, as a ranged filter of the site bounds its value:
    /// `>=min`, `<=max`, `=min..max`, and no term where neither holds a
    /// text; a pair that runs backwards matches nothing.
    Range(&'static str),
    /// The search's own language, as typed.
    Query,
    /// A filter of the trade site. It means what the translation makes
    /// of the filter's value in the site's query object.
    Site {
        /// Where the filter's value stands in the site's query object.
        path: Vec<String>,
        /// Its catalogue row's sentence, where the row does not run:
        /// why the line has no input.
        says: Option<String>,
    },
}

/// One input of the form: where a person types one text.
#[derive(Debug)]
pub struct Input {
    /// Its key in the address and in an edit: an own line's name, or a
    /// site line's name, a dot and the key.
    pub name: String,
    /// The key of the site filter's value it fills: `option`, `min`,
    /// `max`, a socket word's; an own range's `min` or `max`. None for an
    /// own line's one input.
    pub key: Option<&'static str>,
    pub takes: Takes,
}

/// What an input takes: the control drawn, and how the fold reads it
/// (`read`).
#[derive(Debug)]
pub enum Takes {
    Text,
    /// A number, by [`number`].
    Number,
    /// One of a list, by its value.
    OneOf(Vec<Choice>),
    /// The query box.
    Query,
}

/// One choice of a list: the value an edit carries and the words drawn.
/// The choice of the empty value means nothing is chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub value: String,
    pub label: String,
}

/// One of the window's own lines.
#[derive(Debug)]
pub struct Own {
    pub name: &'static str,
    pub label: &'static str,
    /// Where it stands: none, the top row; a capture group's title, the
    /// end of that group; any other words, a group of that heading after
    /// the site's.
    pub heading: Option<&'static str>,
    /// Never [`Asks::Site`].
    pub asks: Asks,
}

/// The window's own lines, in the order drawn within each heading: what
/// the site has no filter for and the search's language can say.
pub static OWN: &[Own] = &[
    Own {
        name: "tab",
        label: "Tab",
        heading: None,
        asks: Asks::Words(&["tab", "character"]),
    },
    Own {
        name: "name",
        label: "Name",
        heading: None,
        asks: Asks::Words(&["name", "typeline"]),
    },
    Own {
        name: "query",
        label: "Query",
        heading: None,
        asks: Asks::Query,
    },
    Own {
        name: "cdps",
        label: "Chaos DPS",
        heading: Some("Weapon Filters"),
        asks: Asks::Range("pseudo.cdps"),
    },
    Own {
        name: "priced",
        label: "Priced",
        heading: Some("Miscellaneous"),
        asks: Asks::Flag("has:priced"),
    },
    Own {
        name: "influenced",
        label: "Influenced",
        heading: Some("Miscellaneous"),
        asks: Asks::Flag(
            "is:shaper or is:elder or is:crusader or is:redeemer or is:hunter or is:warlord",
        ),
    },
    Own {
        name: "enchanted",
        label: "Enchanted",
        heading: Some("Miscellaneous"),
        asks: Asks::Flag("line(source=enchant)"),
    },
];

/// The values a flag's choice carries, as the site's own Any, Yes, No
/// filters spell them.
pub const YES: &str = "true";
pub const NO: &str = "false";

/// The capture, as far as the form reads it.
#[derive(Deserialize)]
struct Capture {
    result: Vec<CapturedGroup>,
}

#[derive(Deserialize)]
struct CapturedGroup {
    id: String,
    title: Option<String>,
    filters: Vec<CapturedFilter>,
}

#[derive(Deserialize)]
struct CapturedFilter {
    id: String,
    text: Option<String>,
    #[serde(default, rename = "minMax")]
    min_max: bool,
    #[serde(default)]
    sockets: bool,
    option: Option<CapturedOption>,
    /// A text the site takes as typed (a seller's account).
    input: Option<Json>,
}

#[derive(Deserialize)]
struct CapturedOption {
    /// The choices; none where the site fills the option from its own
    /// item lists, a text here.
    options: Option<Vec<CapturedChoice>>,
}

#[derive(Deserialize)]
struct CapturedChoice {
    id: Option<String>,
    text: String,
}

/// The capture's one group whose filter stands at the top of the site's
/// query object, by its own id, and not among `filters` (C113).
const STATUS_GROUP: &str = "status_filters";

static FORM: LazyLock<Vec<Group>> = LazyLock::new(|| made(FILTERS_JSON, OWN));

/// The form, in the order drawn (the module doc).
pub fn groups() -> &'static [Group] {
    &FORM
}

/// The form made of a capture and the own lines.
///
/// A site line stands for each filter of each group of `capture`, in its
/// order, labelled as the site labels it. Its inputs are the keys of the
/// filter's value a person fills, by what the capture says of the
/// filter: `option` where it lists choices or takes a text, each socket
/// word's key where it counts sockets, `min` and `max` where it is a
/// range. The site's `disabled` is no input: a blank input is off. A
/// filter whose catalogue row does not run has no input and carries the
/// row's sentence.
///
/// An own line stands where its heading says ([`Own::heading`]). A group
/// no line of which has an input is not in the form: nothing in it could
/// be asked.
///
/// A capture that does not parse, or a catalogue that does not load, is
/// a defect of the build, which the form's own test fails on; the form
/// is then the own lines alone.
pub fn made(capture: &str, own: &'static [Own]) -> Vec<Group> {
    let mut groups = vec![Group {
        id: String::new(),
        title: None,
        lines: Vec::new(),
    }];
    let captured = serde_json::from_str::<Capture>(capture).ok();
    let rows = catalogue::catalogue().ok();
    if let (Some(captured), Some(rows)) = (captured, rows) {
        for group in captured.result {
            let lines = group
                .filters
                .into_iter()
                .map(|filter| {
                    let status = group.id == STATUS_GROUP;
                    let (name, row, path) = if status {
                        (
                            filter.id.clone(),
                            format!("query.{}", filter.id),
                            vec![filter.id.clone()],
                        )
                    } else {
                        let name = format!("{}.{}", group.id, filter.id);
                        let path = ["filters", &group.id, "filters", &filter.id];
                        (
                            name.clone(),
                            name,
                            path.iter().map(|step| step.to_string()).collect(),
                        )
                    };
                    let row = rows.row(&row);
                    let runs = row.is_some_and(|row| row.disposition.runs());
                    Line {
                        inputs: match runs {
                            true => keys(&filter)
                                .into_iter()
                                .map(|(key, takes)| Input {
                                    name: format!("{name}.{key}"),
                                    key: Some(key),
                                    takes,
                                })
                                .collect(),
                            false => Vec::new(),
                        },
                        asks: Asks::Site {
                            path,
                            says: row.filter(|_| !runs).and_then(|row| row.says.clone()),
                        },
                        label: filter.text.unwrap_or(filter.id),
                        name,
                    }
                })
                .collect();
            groups.push(Group {
                id: group.id,
                title: group.title,
                lines,
            });
        }
    }
    for row in own {
        let one = |takes: Takes| {
            vec![Input {
                name: row.name.to_string(),
                key: None,
                takes,
            }]
        };
        let line = Line {
            name: row.name.to_string(),
            label: row.label.to_string(),
            asks: row.asks.clone(),
            inputs: match &row.asks {
                Asks::Words(_) | Asks::Site { .. } => one(Takes::Text),
                Asks::Query => one(Takes::Query),
                Asks::Flag(_) => one(Takes::OneOf(
                    [("", "Any"), (YES, "Yes"), (NO, "No")]
                        .into_iter()
                        .map(|(value, label)| Choice {
                            value: value.to_string(),
                            label: label.to_string(),
                        })
                        .collect(),
                )),
                // a site filter's range keys, so its inputs are named and
                // drawn as a site range's are
                Asks::Range(_) => [MIN, MAX]
                    .into_iter()
                    .map(|key| Input {
                        name: format!("{}.{key}", row.name),
                        key: Some(key),
                        takes: Takes::Number,
                    })
                    .collect(),
            },
        };
        let heading = row.heading.map(str::to_string);
        match groups.iter_mut().find(|group| group.title == heading) {
            Some(group) => group.lines.push(line),
            None => groups.push(Group {
                id: heading.clone().unwrap_or_default(),
                title: heading,
                lines: vec![line],
            }),
        }
    }
    groups.retain(|group| group.lines.iter().any(|line| !line.inputs.is_empty()));
    groups
}

/// The keys of a captured filter's value a person fills, in the order
/// drawn, each with what it takes.
fn keys(filter: &CapturedFilter) -> Vec<(&'static str, Takes)> {
    let mut keys = Vec::new();
    match &filter.option {
        Some(CapturedOption {
            options: Some(choices),
        }) => keys.push((
            "option",
            Takes::OneOf(
                choices
                    .iter()
                    .map(|choice| Choice {
                        value: choice.id.clone().unwrap_or_default(),
                        label: choice.text.clone(),
                    })
                    .collect(),
            ),
        )),
        Some(_) => keys.push(("option", Takes::Text)),
        None if filter.input.is_some() => keys.push(("option", Takes::Text)),
        None => {}
    }
    if filter.sockets {
        keys.extend(SOCKET_WORDS.iter().map(|word| (word.key, Takes::Number)));
    }
    if filter.min_max {
        keys.extend([(MIN, Takes::Number), (MAX, Takes::Number)]);
    }
    keys
}

/// The keys of a range's two numbers, a site filter's and an own line's.
const MIN: &str = "min";
const MAX: &str = "max";

/// The input of that name, with its line and its group, where the form
/// has one.
pub fn input(name: &str) -> Option<(&'static Group, &'static Line, &'static Input)> {
    groups().iter().find_map(|group| {
        group.lines.iter().find_map(|line| {
            line.inputs
                .iter()
                .find(|input| input.name == name)
                .map(|input| (group, line, input))
        })
    })
}

/// The form's texts as typed, by input. It holds a text only under the
/// name of an input of the form or of a line its search holds
/// ([`crate::stats`]), and never a blank one, so two forms that read the
/// same are equal and an address names no input the form has dropped.
/// [`Texts::set`] is the door from outside and takes the form's own
/// inputs; a line's are the search's to name, which holds the lines
/// (`Search::edit`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Texts {
    texts: BTreeMap<String, String>,
}

impl Texts {
    /// The text of the input `name` as typed: none typed, the empty
    /// text.
    pub fn get(&self, name: &str) -> &str {
        self.texts.get(name).map_or("", String::as_str)
    }

    /// The input `name` holds `text` from here on, whatever it reads as:
    /// a text is never refused. Whether the form has such an input; one
    /// it has not changes nothing.
    pub fn set(&mut self, name: &str, text: &str) -> bool {
        if input(name).is_none() {
            return false;
        }
        self.put(name, text);
        true
    }

    /// [`Texts::set`], for an input the caller has found: the search's,
    /// for an input of a line it holds.
    pub(crate) fn put(&mut self, name: &str, text: &str) {
        if text.trim().is_empty() {
            self.texts.remove(name);
        } else {
            self.texts.insert(name.to_string(), text.to_string());
        }
    }

    /// The texts whose input `held` still finds, and no other.
    pub(crate) fn keep(&mut self, mut held: impl FnMut(&str) -> bool) {
        self.texts.retain(|name, _| held(name));
    }

    /// Every text held, by its input's name, in name order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.texts
            .iter()
            .map(|(name, text)| (name.as_str(), text.as_str()))
    }

    /// Whether an input of `group` holds a text.
    pub fn held_in(&self, group: &Group) -> bool {
        group
            .lines
            .iter()
            .flat_map(|line| &line.inputs)
            .any(|input| self.texts.contains_key(&input.name))
    }
}

/// What a form's texts mean.
#[derive(Debug, Clone, PartialEq)]
pub struct Folded {
    /// What each line says of the text it holds, by the line's name: a
    /// line that holds none, or has nothing to say, is not here.
    pub told: BTreeMap<String, Told>,
    /// The query the lines that run make, or why they make none.
    pub meant: Result<Meant, Refusal>,
}

impl Folded {
    /// Whether a filter is in hand: the form means a query that is not
    /// the empty one, or a text is typed that does not yet make a query.
    /// It decides which opens a toggle changes and which places stand
    /// open by default.
    pub fn filters(&self) -> bool {
        self.meant.as_ref().map_or(true, Meant::filters)
    }
}

/// What a line says of itself, in words for the person typing. For a
/// site line it is its clause's status and notes, as the translation
/// reports them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Told {
    /// Whether the line filters. Where it does not, its texts add no
    /// term, as if left blank.
    pub runs: bool,
    pub words: Vec<String>,
}

/// A query the form means, which the search has bound. Only [`fold`]
/// makes one, so whatever takes a `Meant` asks the search nothing it
/// would refuse as a query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meant {
    text: String,
}

impl Meant {
    /// The query's canonical text, as the search prints its tree: the
    /// empty text for the empty query.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether it filters: any query but the empty one.
    pub fn filters(&self) -> bool {
        !self.text.is_empty()
    }
}

/// A text is what it reads: the key of what is counted under a query.
impl crate::kept::Source for &Meant {
    type Key = String;

    fn key(&self) -> String {
        self.text.clone()
    }
}

/// Why a form makes no query: the input whose text cannot be read, and
/// why, in the shape the search's errors have. The query box's error is
/// the search's own, its words and its readings (C143, a shared text
/// speaks the request's words); a slip's is the window's (`read`),
/// saying what the input takes and what it holds.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Refusal {
    pub input: String,
    pub error: LanguageError,
}

/// What `texts` and the stat lines `stats` mean (the module doc) in
/// `realm`, the league's the window stands in: none before one is chosen.
/// The texts are the same in every league, and only what the site lines
/// mean of them is the realm's, so a league chosen under a filled form
/// changes no text.
///
/// Every text an input holds is read as its kind first (`read`),
/// trimmed. Each own line that holds a text adds a tree, in the form's
/// order: an [`Asks::Words`] line one term, any of its fields holding
/// the text; an [`Asks::Flag`] line its term's tree at [`YES`] and the
/// not of it at [`NO`]; an [`Asks::Range`] line its value between the
/// numbers it holds, as the search makes a site range's term
/// (`trade::translate::between`): a pair that runs backwards is
/// `false()`, and the line is told what the search says of such a pair
/// on a line that is no filter of the site.
///
/// The site lines and the stat lines add one tree together. Each site
/// line that holds a text is written into the site's query object at
/// its path, each key the value its text was read as. The stat lines
/// are written as the object's `stats` ([`Stats::site`], which reads
/// their texts as numbers). The object is decoded and translated by the
/// search, once (`decode_json`, `translate_in`), whose tree is the lines'
/// and whose clauses say what each line is told: a clause that does not
/// run, or has notes, by its line's name, a stat line's being its key
/// (`Site::line_at`: a group that holds no stat is not written, so a
/// clause's place among the site's `stats` is not a line's among the
/// search's). No site line holding a text and no group a stat, nothing
/// is translated.
///
/// The query box adds the tree its text parses to, last. The trees are
/// joined: none, the empty query; one, itself; more, an and of them in
/// order, the site's tree and the query box's one child each whatever
/// they hold (nothing reordered or flattened, the search's invariant
/// 1). The joined tree is bound (`acquisition_search::bind`) and
/// [`Meant`] holds the text the search prints of it.
///
/// A text an input cannot read as its kind is a slip: the form makes no
/// query, and the [`Refusal`] names the first input that slipped in the
/// form's order, its lines' and then the stat lines', each line's
/// inputs in order. A slip's input is written nowhere, so what the
/// translation tells is of the texts that read.
///
/// With no slip, a text the search refuses is a [`Refusal`] naming the
/// query box: where its own text does not parse or bind
/// (`acquisition_search::parse_query`, whose readings a person is
/// shown), where the whole does not bind though each part does (the
/// depth bound), or where the translation fails, which no text of a
/// form can cause: it is a table this build ships that does not load.
/// No row of [`OWN`] can be refused: the table's test holds every term
/// to bind.
pub fn fold(texts: &Texts, stats: &Stats, realm: Option<&Realm>) -> Folded {
    let mut told = BTreeMap::new();
    let mut trees = Vec::new();
    let mut site = Map::new();
    let mut boxed = None;
    let mut slipped: Option<Refusal> = None;
    let mut refused = None;
    let mut refuse = |error: LanguageError| {
        refused.get_or_insert(Refusal {
            input: query_box().to_string(),
            error,
        });
    };
    for line in groups().iter().flat_map(|group| &group.lines) {
        let typed = texts.get(&line.name);
        match &line.asks {
            Asks::Words(fields) => {
                let words = typed.trim();
                if words.is_empty() {
                    continue;
                }
                let mut any: Vec<Node> = fields
                    .iter()
                    .map(|field| Node::Test {
                        field: (*field).to_string(),
                        op: Op::Contains,
                        value: Value::Text(words.to_string()),
                    })
                    .collect();
                trees.push(match any.len() {
                    1 => any.remove(0),
                    _ => Node::Any(any),
                });
            }
            Asks::Flag(term) => {
                let Some(input) = line.inputs.first().filter(|_| !typed.trim().is_empty()) else {
                    continue;
                };
                let negated = match read(&input.name, &input.takes, typed.trim()) {
                    Ok(value) => value == NO,
                    Err(slip) => {
                        slipped.get_or_insert(slip);
                        continue;
                    }
                };
                match acquisition_search::parse(term) {
                    Ok(tree) if negated => trees.push(Node::Not(Box::new(tree))),
                    Ok(tree) => trees.push(tree),
                    Err(error) => refuse(error),
                }
            }
            Asks::Range(value) => {
                let (mut min, mut max) = (None, None);
                for input in &line.inputs {
                    let text = texts.get(&input.name).trim();
                    if text.is_empty() {
                        continue;
                    }
                    // an own range's inputs are number boxes (`made`)
                    let read = match read_number(&input.name, text) {
                        Ok(read) => Some(read),
                        Err(slip) => {
                            slipped.get_or_insert(slip);
                            continue;
                        }
                    };
                    // an own range's inputs are its two keys alone (`made`)
                    match input.key {
                        Some(MIN) => min = read,
                        Some(MAX) => max = read,
                        _ => {}
                    }
                }
                match acquisition_search::trade::translate::between(value, min, max) {
                    Ok(None) => {}
                    Ok(Some(between)) => {
                        if !between.notes.is_empty() {
                            told.insert(
                                line.name.clone(),
                                Told {
                                    runs: true,
                                    words: between.notes,
                                },
                            );
                        }
                        trees.push(between.node);
                    }
                    Err(error) => refuse(error),
                }
            }
            Asks::Query => {
                if typed.trim().is_empty() {
                    continue;
                }
                match acquisition_search::parse_query(typed) {
                    Ok(query) => boxed = Some(query.tree().clone()),
                    Err(error) => refuse(error),
                }
            }
            Asks::Site { path, .. } => {
                let value: Map<String, Json> = line
                    .inputs
                    .iter()
                    .filter_map(|input| {
                        let text = texts.get(&input.name).trim();
                        let key = input.key.filter(|_| !text.is_empty())?;
                        match read(&input.name, &input.takes, text) {
                            Ok(value) => Some((key.to_string(), value)),
                            Err(slip) => {
                                slipped.get_or_insert(slip);
                                None
                            }
                        }
                    })
                    .collect();
                if !value.is_empty() {
                    put(&mut site, path, Json::Object(value));
                }
            }
        }
    }
    let lines = stats.site(texts);
    if let Some(slip) = &lines.slip {
        slipped.get_or_insert_with(|| slip.clone());
    }
    if !lines.groups.is_empty() {
        site.insert(STATS.to_string(), Json::Array(lines.groups.clone()));
    }
    if !site.is_empty() {
        let envelope = Json::Object(Map::from_iter([("query".to_string(), Json::Object(site))]));
        match acquisition_search::decode_json(&envelope)
            .and_then(|decoded| acquisition_search::translate_in(&decoded, realm))
        {
            Ok(translation) => {
                for clause in translation.clauses {
                    if !clause.status.runs() || !clause.notes.is_empty() {
                        told.insert(
                            match lines.line_at(&clause.at) {
                                Some(key) => key.to_string(),
                                None => clause.at,
                            },
                            Told {
                                runs: clause.status.runs(),
                                words: clause.notes,
                            },
                        );
                    }
                }
                if !translation.text.is_empty() {
                    trees.push(translation.tree);
                }
            }
            Err(error) => refuse(error),
        }
    }
    trees.extend(boxed);
    let meant = match slipped.or(refused) {
        Some(refusal) => Err(refusal),
        None => joined(trees),
    };
    Folded { told, meant }
}

/// Where the site's query object holds its stat groups.
const STATS: &str = "stats";

/// The text of the input `name`, trimmed by the caller and not empty,
/// read as what the input `takes`: the one reading of a typed text
/// (the module doc). A number's box gives the number its text reads as
/// ([`number`]), as the site's query object holds it; a choice gives the
/// value of the choice the text is; any other input its text. A text
/// that is none of what its input takes is a slip: the [`Refusal`]
/// naming the input, whose words say what it takes and what it holds,
/// with no key of the site's query in them.
pub(crate) fn read(name: &str, takes: &Takes, text: &str) -> Result<Json, Refusal> {
    match takes {
        Takes::Text | Takes::Query => Ok(Json::String(text.to_string())),
        Takes::Number => read_number(name, text).and_then(|read| {
            json_number(read).ok_or_else(|| slip(name, text, ErrorKind::OperatorMismatch, &rule()))
        }),
        Takes::OneOf(choices) => choices
            .iter()
            .find(|choice| !choice.value.is_empty() && choice.value == text)
            .map(|choice| Json::String(choice.value.clone()))
            .ok_or_else(|| {
                slip(
                    name,
                    text,
                    ErrorKind::UnknownValue,
                    "one of its list's choices",
                )
            }),
    }
}

/// A number box's text read as [`read`] reads it, as the number itself:
/// what an own range bounds its value by, the number validated.
fn read_number(name: &str, text: &str) -> Result<Number, Refusal> {
    number(text).ok_or_else(|| slip(name, text, ErrorKind::OperatorMismatch, &rule()))
}

/// What a number box takes, in a slip's words.
fn rule() -> String {
    format!("a number written as {NUMBER_RULE}")
}

/// The slip of the input `name` holding `text`, which it cannot read as
/// what it `takes`.
fn slip(name: &str, text: &str, kind: ErrorKind, takes: &str) -> Refusal {
    Refusal {
        input: name.to_string(),
        error: LanguageError {
            kind,
            message: format!("it takes {takes}, and holds `{text}`"),
            span: None,
            readings: Vec::new(),
        },
    }
}

/// `value` put at `path` under `at`, an object made at each step that
/// has none.
fn put(at: &mut Map<String, Json>, path: &[String], value: Json) {
    match path {
        [] => {}
        [last] => {
            at.insert(last.clone(), value);
        }
        [step, rest @ ..] => {
            if let Json::Object(inner) = at
                .entry(step.clone())
                .or_insert_with(|| Json::Object(Map::new()))
            {
                put(inner, rest, value);
            }
        }
    }
}

/// The lines' trees as one query, bound: none, the empty query; one,
/// itself; more, an and of them in order. A whole the search does not
/// bind (the depth bound) is the query box's refusal.
fn joined(mut trees: Vec<Node>) -> Result<Meant, Refusal> {
    let root = match trees.len() {
        1 => trees.remove(0),
        _ => Node::All(trees),
    };
    match acquisition_search::bind(&root) {
        Ok(_) => Ok(Meant {
            text: acquisition_search::print(&root),
        }),
        Err(error) => Err(Refusal {
            input: query_box().to_string(),
            error,
        }),
    }
}

/// The query box's input, which a refusal names: the name of the form's
/// [`Asks::Query`] line.
fn query_box() -> &'static str {
    groups()
        .iter()
        .flat_map(|group| &group.lines)
        .find(|line| matches!(line.asks, Asks::Query))
        .map_or("", |line| line.name.as_str())
}

/// A number input's text read as a person types one: one number with a
/// point or a comma as its decimal separator and spaces around it
/// allowed, read by the search's reader of a form's number
/// (`acquisition_search::read_box`), which holds the text typed to the
/// rule the translation holds the site's query object to, before any
/// float is made, and reads an exponent (`1e3` is 1000) as the float it
/// denotes. A comma before exactly three digits is no number, since it
/// could mean a thousand or one.
pub fn number(text: &str) -> Option<Number> {
    let text = text.trim();
    if let Some((_, after)) = text.split_once(',')
        && (after.contains(',') || (after.len() == 3 && after.chars().all(|c| c.is_ascii_digit())))
    {
        return None;
    }
    acquisition_search::read_box(&text.replace(',', "."))
}

/// A number as the site's query object holds one.
fn json_number(number: Number) -> Option<Json> {
    match number {
        Number::Int(whole) => Some(whole.into()),
        Number::Float(real) => serde_json::Number::from_f64(real).map(Json::Number),
    }
}

#[cfg(test)]
mod tests {
    use acquisition_search::Number;

    use super::{Asks, OWN, Own, Texts, groups, input, made, number};

    #[test]
    fn a_number_input_reads_one_number_and_anything_else_stands_as_typed() {
        for (text, is) in [
            ("5", Number::Int(5)),
            ("-3", Number::Int(-3)),
            ("2.5", Number::Float(2.5)),
            ("2,5", Number::Float(2.5)),
            ("  7 ", Number::Int(7)),
            ("1e3", Number::Int(1000)),
            ("1000", Number::Int(1000)),
            ("1.0", Number::Int(1)),
            ("1,0000", Number::Int(1)),
            ("9999999999.9999", Number::Float(9_999_999_999.999_9)),
        ] {
            assert_eq!(number(text), Some(is), "{text:?}");
        }
        // and what the search does not read: digits past a float's, held
        // as typed, eleven whole digits, five decimals, an exponent that
        // leaves either
        for text in [
            "",
            "   ",
            "84.000000000000001",
            "1,000",
            "5%",
            "abc",
            "1,2,3",
            "inf",
            "nan",
            "1e999",
            "-",
            "2 5",
            "12345678901",
            "1.23456",
            "1,23456",
            "1e10",
            "1e-5",
        ] {
            assert_eq!(number(text), None, "{text:?}");
        }
    }

    #[test]
    fn every_input_of_the_form_has_one_name_and_the_texts_hold_no_other() {
        let mut names: Vec<&str> = groups()
            .iter()
            .flat_map(|group| &group.lines)
            .flat_map(|line| &line.inputs)
            .map(|input| input.name.as_str())
            .collect();
        let all = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), all, "an input's name is its own");
        // a line's name is no input's where its inputs are a value's keys
        assert!(input("misc_filters.quality.min").is_some());
        assert!(input("misc_filters.quality").is_none());

        let mut texts = Texts::default();
        assert!(texts.set("misc_filters.quality.min", " 5"));
        assert!(!texts.set("no_such_input", "5"));
        assert_eq!(
            texts.get("misc_filters.quality.min"),
            " 5",
            "a text is held as typed"
        );
        assert_eq!(texts.iter().count(), 1);
        assert!(texts.set("misc_filters.quality.min", "  "));
        assert_eq!(texts, Texts::default(), "a blank text is no text");

        // no own line is a site filter
        assert!(OWN.iter().all(|row| !matches!(row.asks, Asks::Site { .. })));

        // a group's id is its own, and only the top row has none
        let mut ids: Vec<&str> = groups().iter().map(|group| group.id.as_str()).collect();
        let all = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), all);
        for group in groups() {
            assert_eq!(group.id.is_empty(), group.title.is_none(), "{}", group.id);
        }
    }

    /// Where an own line stands is its heading's to say: none, the top
    /// row; a capture group's title, that group's end; any other, a
    /// group of its own after the site's. A group no line of which has
    /// an input is left out.
    #[test]
    fn an_own_line_stands_where_its_heading_says() {
        static ROWS: &[Own] = &[
            Own {
                name: "top",
                label: "Top",
                heading: None,
                asks: Asks::Words(&["name"]),
            },
            Own {
                name: "in",
                label: "In",
                heading: Some("Runs"),
                asks: Asks::Flag("is:replica"),
            },
            Own {
                name: "after",
                label: "After",
                heading: Some("Its Own"),
                asks: Asks::Flag("is:split"),
            },
            Own {
                name: "revived",
                label: "Revived",
                heading: Some("Runs Nothing"),
                asks: Asks::Flag("is:veiled"),
            },
        ];
        // `misc_filters.ilvl` runs; `trade_filters.fee` and `.account`
        // do not (listing only)
        let capture = r#"{"result": [
            {"id": "misc_filters", "title": "Runs", "filters": [
                {"id": "ilvl", "text": "Item Level", "minMax": true}]},
            {"id": "trade_filters", "title": "Runs Nothing", "filters": [
                {"id": "fee", "text": "Gold Fee", "minMax": true}]},
            {"id": "status_filters", "filters": [
                {"id": "status", "option": {"options": [{"id": "any", "text": "Any"}]}}]}
        ]}"#;
        let form = made(capture, ROWS);
        // each group as its id, its title, and each line with how many
        // inputs it has
        let shape: Vec<String> = form
            .iter()
            .map(|group| {
                let lines: Vec<String> = group
                    .lines
                    .iter()
                    .map(|line| format!("{} {}", line.name, line.inputs.len()))
                    .collect();
                format!("{:?} {:?}: {}", group.id, group.title, lines.join(", "))
            })
            .collect();
        assert_eq!(
            shape,
            [
                r#""" None: top 1"#,
                r#""misc_filters" Some("Runs"): misc_filters.ilvl 2, in 1"#,
                // an own line gives a group whose filters do not run an
                // input, so it is drawn; the status group has none
                r#""trade_filters" Some("Runs Nothing"): trade_filters.fee 0, revived 1"#,
                r#""Its Own" Some("Its Own"): after 1"#,
            ]
        );
        // a capture that does not parse leaves the own lines
        let own_alone: Vec<String> = made("not json", ROWS)
            .iter()
            .flat_map(|group| &group.lines)
            .map(|line| line.name.clone())
            .collect();
        assert_eq!(own_alone, ["top", "in", "after", "revived"]);
    }
}
